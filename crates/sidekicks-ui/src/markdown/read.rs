// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The readers of [`parse`](super::parse): code blocks, lists, tables and inlines, each reading
//! the events of its element up to that element's end.

use pulldown_cmark::{CodeBlockKind, Event, Tag};

use super::parse::{Block, CodeBlock, Events, Inline, blocks};

/// A code block, read to its end; `raw` is its source, fences included.
pub(super) fn code(kind: CodeBlockKind<'_>, raw: &str, events: &mut Events<'_>) -> CodeBlock {
    let (language, closed) = match kind {
        CodeBlockKind::Indented => (None, true),
        CodeBlockKind::Fenced(info) => (
            info.split_whitespace().next().map(str::to_owned),
            fence_closed(raw),
        ),
    };
    let mut text = raw_text(events);
    if text.ends_with('\n') {
        text.pop();
    }
    CodeBlock {
        language,
        text,
        closed,
    }
}

/// Whether the fenced block `raw` ends with its closing fence.
fn fence_closed(raw: &str) -> bool {
    let trimmed = raw.trim_start();
    let fence: String = trimmed
        .chars()
        .take_while(|c| *c == '`' || *c == '~')
        .collect();
    let mut lines = raw.trim_end().lines();
    lines.next();
    lines.last().is_some_and(|last| {
        let last = last.trim();
        last.starts_with(&fence)
            && last
                .chars()
                .all(|c| c == fence.chars().next().unwrap_or('`'))
    })
}

/// The text events up to the end of the element, joined.
fn raw_text(events: &mut Events<'_>) -> String {
    let mut text = String::new();
    for (event, _) in events.by_ref() {
        match event {
            Event::End(_) => break,
            Event::Text(part) | Event::Html(part) | Event::Code(part) => text.push_str(&part),
            _ => {}
        }
    }
    text
}

/// Raw HTML up to the end of its block, as text.
pub(super) fn raw(events: &mut Events<'_>) -> String {
    raw_text(events).trim_end().to_owned()
}

/// The items of a list, each its blocks.
pub(super) fn items(events: &mut Events<'_>, source: &str) -> Vec<Vec<Block>> {
    let mut found = Vec::new();
    while let Some((event, _)) = events.next() {
        match event {
            Event::Start(Tag::Item) => found.push(blocks(events, source)),
            Event::End(_) => break,
            _ => {}
        }
    }
    found
}

/// A table, read to its end.
pub(super) fn table(events: &mut Events<'_>) -> Block {
    let mut head = Vec::new();
    let mut rows = Vec::new();
    while let Some((event, _)) = events.next() {
        match event {
            Event::Start(Tag::TableHead) => head = cells(events),
            Event::Start(Tag::TableRow) => rows.push(cells(events)),
            Event::End(_) => break,
            _ => {}
        }
    }
    Block::Table(head, rows)
}

/// The cells of a row, each its inlines.
pub(super) fn cells(events: &mut Events<'_>) -> Vec<Vec<Inline>> {
    let mut found = Vec::new();
    while let Some((event, _)) = events.next() {
        match event {
            Event::Start(Tag::TableCell) => found.push(inlines(events)),
            Event::End(_) => break,
            _ => {}
        }
    }
    found
}

/// The inlines up to the end of the enclosing element.
pub(super) fn inlines(events: &mut Events<'_>) -> Vec<Inline> {
    let mut found = Vec::new();
    while let Some((event, _)) = events.next() {
        match event {
            Event::End(_) => break,
            Event::Start(tag) => found.push(inline_of(tag.into_static(), events)),
            other => {
                if let Some(inline) = leaf(other) {
                    push_inline(&mut found, inline);
                }
            }
        }
    }
    found
}

/// The inline a start tag opens, read to its end.
pub(super) fn inline_of(tag: Tag<'static>, events: &mut Events<'_>) -> Inline {
    let children = inlines(events);
    match tag {
        Tag::Strong => Inline::Strong(children),
        Tag::Strikethrough => Inline::Strikethrough(children),
        Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
            Inline::Link(dest_url.into_string(), children)
        }
        // Emphasis, and anything else (a footnote, a definition: not enabled), keeps its text
        // emphasised.
        _ => Inline::Emphasis(children),
    }
}

/// The inline of an event that opens nothing; `None` for those that show nothing.
pub(super) fn leaf(event: Event<'_>) -> Option<Inline> {
    Some(match event {
        Event::Text(text) | Event::Html(text) | Event::InlineHtml(text) => {
            Inline::Text(text.into_string())
        }
        Event::Code(text) => Inline::Code(text.into_string()),
        Event::SoftBreak => Inline::Text(" ".to_owned()),
        Event::HardBreak => Inline::Text("\n".to_owned()),
        Event::TaskListMarker(done) => Inline::Text(if done { "☑ " } else { "☐ " }.to_owned()),
        Event::FootnoteReference(name) => Inline::Text(format!("[{name}]")),
        _ => return None,
    })
}

/// Adds `inline`, joined to the text before it when both are text.
pub(super) fn push_inline(found: &mut Vec<Inline>, inline: Inline) {
    if let (Some(Inline::Text(before)), Inline::Text(text)) = (found.last_mut(), &inline) {
        before.push_str(text);
        return;
    }
    found.push(inline);
}
