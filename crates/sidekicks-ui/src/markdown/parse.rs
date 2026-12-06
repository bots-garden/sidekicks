// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Markdown read into [`Block`]s with `pulldown-cmark`: `CommonMark`, tables, task lists and
//! strikethrough. Raw HTML is kept as text, never rendered.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::iter::Peekable;
use std::ops::Range;

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag};

use super::read::{self, code, inline_of, items, leaf, push_inline, raw, table};

/// A block of a Markdown text.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Block {
    /// A paragraph.
    Paragraph(Vec<Inline>),
    /// A heading, of level 1 to 6.
    Heading(u8, Vec<Inline>),
    /// A code block.
    Code(CodeBlock),
    /// A list: numbered from the number given, or with bullets.
    List(Option<u64>, Vec<Vec<Block>>),
    /// A quote.
    Quote(Vec<Block>),
    /// A table: its header cells, then its rows.
    Table(Vec<Vec<Inline>>, Vec<Vec<Vec<Inline>>>),
    /// A horizontal rule.
    Rule,
}

/// A code block: its language and its text.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct CodeBlock {
    /// The first word of the fence's info string (`rust` in ```` ```rust ````), if any.
    pub language: Option<String>,
    /// The code, its last line break removed.
    pub text: String,
    /// Whether the block is complete: an indented block, or a fence that was closed. A fence
    /// still being written runs to the end of the text (`CommonMark`) and is not complete.
    pub closed: bool,
}

/// A piece of text inside a block.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Inline {
    /// Plain text (raw HTML included, shown as written).
    Text(String),
    /// `code`.
    Code(String),
    /// *emphasis*.
    Emphasis(Vec<Inline>),
    /// **strong**.
    Strong(Vec<Inline>),
    /// ~~struck through~~.
    Strikethrough(Vec<Inline>),
    /// A link: its target and its text. An image is a link to its picture, with its description.
    Link(String, Vec<Inline>),
}

/// The blocks of `source`. A fence that is not closed yet, as in an answer being written, is a
/// code block up to the end.
///
/// ```
/// use sidekicks_ui::markdown::{parse, Block, Inline};
///
/// let blocks = parse("# Hi\n\nSome **bold**.");
/// assert_eq!(blocks[0], Block::Heading(1, vec![Inline::Text("Hi".into())]));
/// assert_eq!(blocks.len(), 2);
/// ```
#[must_use]
pub fn parse(source: &str) -> Vec<Block> {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH;
    let mut events = Parser::new_ext(source, options)
        .into_offset_iter()
        .peekable();
    blocks(&mut events, source)
}

/// The blocks of `source`, each with a key that changes when the block or its position does:
/// what the view keys its rows by, so an unchanged block keeps its elements.
#[must_use]
pub fn keyed(source: &str) -> Vec<(u64, Block)> {
    parse(source)
        .into_iter()
        .enumerate()
        .map(|(index, block)| {
            let mut hasher = DefaultHasher::new();
            (index, &block).hash(&mut hasher);
            (hasher.finish(), block)
        })
        .collect()
}

pub(super) type Events<'a> = Peekable<pulldown_cmark::OffsetIter<'a>>;

/// Reads blocks up to the end of the enclosing element (or of the text).
pub(super) fn blocks(events: &mut Events<'_>, source: &str) -> Vec<Block> {
    let mut found = Vec::new();
    let mut loose = Vec::new();
    while let Some((event, range)) = events.next() {
        let block = match event {
            Event::End(_) => break,
            Event::Start(tag) => match block_of(tag, range, events, source) {
                Ok(block) => block,
                Err(tag) => {
                    loose.push(inline_of(tag, events));
                    continue;
                }
            },
            Event::Rule => Block::Rule,
            other => {
                if let Some(inline) = leaf(other) {
                    push_inline(&mut loose, inline);
                }
                continue;
            }
        };
        if !loose.is_empty() {
            found.push(Block::Paragraph(std::mem::take(&mut loose)));
        }
        found.push(block);
    }
    if !loose.is_empty() {
        found.push(Block::Paragraph(loose));
    }
    found
}

/// The block a start tag opens, read to its end; the tag back when it opens an inline.
fn block_of(
    tag: Tag<'_>,
    range: Range<usize>,
    events: &mut Events<'_>,
    source: &str,
) -> Result<Block, Tag<'static>> {
    Ok(match tag {
        Tag::Paragraph => Block::Paragraph(read::inlines(events)),
        Tag::Heading { level, .. } => Block::Heading(heading_level(level), read::inlines(events)),
        Tag::CodeBlock(kind) => Block::Code(code(kind, &source[range], events)),
        Tag::List(start) => Block::List(start, items(events, source)),
        Tag::BlockQuote(_) => Block::Quote(blocks(events, source)),
        Tag::Table(_) => table(events),
        Tag::HtmlBlock => Block::Paragraph(vec![Inline::Text(raw(events))]),
        other => return Err(other.into_static()),
    })
}

fn heading_level(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(text: &str) -> Inline {
        Inline::Text(text.into())
    }

    #[test]
    fn inline_styles_nest() {
        assert_eq!(
            parse("a **b *c*** `d` ~~e~~ [f](https://x.org)"),
            [Block::Paragraph(vec![
                text("a "),
                Inline::Strong(vec![text("b "), Inline::Emphasis(vec![text("c")])]),
                text(" "),
                Inline::Code("d".into()),
                text(" "),
                Inline::Strikethrough(vec![text("e")]),
                text(" "),
                Inline::Link("https://x.org".into(), vec![text("f")]),
            ])]
        );
    }

    #[test]
    fn raw_html_stays_text() {
        assert_eq!(
            parse("<script>alert(1)</script>\n\nhi <b>there</b>"),
            [
                Block::Paragraph(vec![text("<script>alert(1)</script>")]),
                Block::Paragraph(vec![text("hi <b>there</b>")]),
            ]
        );
    }

    #[test]
    fn an_unclosed_fence_is_a_code_block_to_the_end() {
        let blocks = parse("Look:\n\n```rust\nfn main() {\n");
        assert_eq!(
            blocks[1],
            Block::Code(CodeBlock {
                language: Some("rust".into()),
                text: "fn main() {".into(),
                closed: false,
            })
        );
        let Block::Code(done) = &parse("```rust\nfn main() {}\n```\n")[0] else {
            panic!("a code block")
        };
        assert!(done.closed);
        assert_eq!(done.text, "fn main() {}");
    }

    #[test]
    fn tight_lists_task_lists_and_quotes() {
        assert_eq!(
            parse("- [x] done\n- [ ] to do\n\n> quoted"),
            [
                Block::List(
                    None,
                    vec![
                        vec![Block::Paragraph(vec![text("☑ done")])],
                        vec![Block::Paragraph(vec![text("☐ to do")])],
                    ]
                ),
                Block::Quote(vec![Block::Paragraph(vec![text("quoted")])]),
            ]
        );
        assert!(matches!(parse("3. three")[0], Block::List(Some(3), _)));
    }

    #[test]
    fn tables_have_a_head_and_rows() {
        let blocks = parse("| a | b |\n| --- | --- |\n| 1 | **2** |");
        assert_eq!(
            blocks,
            [Block::Table(
                vec![vec![text("a")], vec![text("b")]],
                vec![vec![vec![text("1")], vec![Inline::Strong(vec![text("2")])]]],
            )]
        );
    }

    #[test]
    fn keys_change_only_for_the_blocks_that_change() {
        let before = keyed("one\n\ntwo");
        let after = keyed("one\n\ntwo and more");
        assert_eq!(before[0].0, after[0].0);
        assert_ne!(before[1].0, after[1].0);
        let twice = keyed("same\n\nsame");
        assert_ne!(twice[0].0, twice[1].0, "keys are unique");
    }
}
