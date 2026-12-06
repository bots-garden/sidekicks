// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`Markdown`]: a Markdown text turned into zgui elements, block by block.

use zgui::prelude::*;
use zgui::reactive::{Memo, UnsyncCallback};

use super::code::code_block;
use super::parse::{Block, Inline, keyed};
use super::style::MARKDOWN_CSS;

/// A Markdown text, drawn as elements and kept up to date as it grows.
///
/// The text is parsed again when it changes (once per frame at most, as the bridge merges the
/// fragments of a frame), and the blocks are keyed by their content and position: the blocks
/// already written keep their elements, and only the one being written is rebuilt. A fence not
/// closed yet is drawn as a code block. Raw HTML is shown as text, never rendered.
///
/// A click on a link (or Enter on it) gives its target to `on_link`.
///
/// Props: `source`, the Markdown; `on_link`, what a link does.
///
/// ```no_run
/// use sidekicks_ui::markdown::MarkdownProps;
/// use zgui::prelude::*;
/// use zgui::reactive::UnsyncCallback;
///
/// let text = RwSignal::new("# Hello".to_owned());
/// let view = view! {
///     Markdown(source = text, on_link = UnsyncCallback::new(|_target: String| {}))
/// };
/// ```
#[component]
#[must_use]
pub fn Markdown(
    #[prop(into)] source: Signal<String>,
    on_link: UnsyncCallback<String>,
) -> impl IntoView {
    install_stylesheet("sk-markdown", MARKDOWN_CSS);
    let blocks = Memo::new(move |_| source.with(|source| keyed(source)));
    view! {
        column(class = "sk-md") {
            for keyed in move || blocks.get(), key = |(key, _): &(u64, Block)| *key {
                {block_view(keyed.1, on_link)}
            }
        }
    }
}

/// The elements of one block.
fn block_view(block: Block, on_link: UnsyncCallback<String>) -> AnyView {
    match block {
        Block::Paragraph(content) => AnyView::new(view! {
            box(class = "sk-md-p") {{inlines(content, on_link)}}
        }),
        Block::Heading(level, content) => AnyView::new(view! {
            box(
                class = "sk-md-h",
                attr:data-level = level.to_string(),
                a11y:role = Role::Heading,
            ) {{inlines(content, on_link)}}
        }),
        Block::Code(code) => AnyView::new(code_block(code)),
        Block::List(start, items) => list(start, items, on_link),
        Block::Quote(content) => AnyView::new(view! {
            column(class = "sk-md-quote") {{blocks(content, on_link)}}
        }),
        Block::Table(head, rows) => table(head, rows, on_link),
        Block::Rule => AnyView::new(view! { box(class = "sk-md-hr") }),
    }
}

/// The elements of several blocks.
fn blocks(content: Vec<Block>, on_link: UnsyncCallback<String>) -> Vec<AnyView> {
    content
        .into_iter()
        .map(|block| block_view(block, on_link))
        .collect()
}

/// A list: each item its marker (a bullet, or its number) and its blocks.
fn list(start: Option<u64>, items: Vec<Vec<Block>>, on_link: UnsyncCallback<String>) -> AnyView {
    let rows: Vec<AnyView> = items
        .into_iter()
        .zip(0..)
        .map(|(item, offset)| {
            let marker =
                start.map_or_else(|| "•".to_owned(), |first| format!("{}.", first + offset));
            AnyView::new(view! {
                row(class = "sk-md-item") {
                    text(class = "sk-md-marker") {{marker}}
                    column(class = "sk-md-item-body") {{blocks(item, on_link)}}
                }
            })
        })
        .collect();
    AnyView::new(view! { column(class = "sk-md-list") {{rows}} })
}

/// A table, as a grid of as many columns as its widest row.
fn table(
    head: Vec<Vec<Inline>>,
    rows: Vec<Vec<Vec<Inline>>>,
    on_link: UnsyncCallback<String>,
) -> AnyView {
    let columns = rows
        .iter()
        .map(Vec::len)
        .chain([head.len()])
        .max()
        .unwrap_or(1);
    let mut cells: Vec<AnyView> = head
        .into_iter()
        .map(|cell| AnyView::new(view! { box(class = "sk-md-th") {{inlines(cell, on_link)}} }))
        .collect();
    for row in rows {
        let width = row.len();
        cells.extend(row.into_iter().map(|cell| {
            AnyView::new(view! { box(class = "sk-md-td") {{inlines(cell, on_link)}} })
        }));
        cells.extend((width..columns).map(|_| AnyView::new(view! { box(class = "sk-md-td") })));
    }
    let template = format!("grid-template-columns: repeat({columns}, auto);");
    AnyView::new(view! {
        box(class = "sk-md-table-frame") {
            box(class = "sk-md-table", style = template, a11y:role = Role::Table) {{cells}}
        }
    })
}

/// The elements of a run of inlines.
fn inlines(content: Vec<Inline>, on_link: UnsyncCallback<String>) -> Vec<AnyView> {
    content
        .into_iter()
        .map(|inline| inline_view(inline, on_link))
        .collect()
}

/// The element of one inline.
fn inline_view(inline: Inline, on_link: UnsyncCallback<String>) -> AnyView {
    match inline {
        Inline::Text(text) => AnyView::new(view! { text {{text}} }),
        Inline::Code(code) => AnyView::new(view! { text(class = "sk-md-code") {{code}} }),
        Inline::Emphasis(content) => AnyView::new(view! {
            text(class = "sk-md-em") {{inlines(content, on_link)}}
        }),
        Inline::Strong(content) => AnyView::new(view! {
            text(class = "sk-md-strong") {{inlines(content, on_link)}}
        }),
        Inline::Strikethrough(content) => AnyView::new(view! {
            text(class = "sk-md-del") {{inlines(content, on_link)}}
        }),
        Inline::Link(target, content) => link(target, content, on_link),
    }
}

/// A link: named after its target for a reader, followed with a click or Enter.
fn link(target: String, content: Vec<Inline>, on_link: UnsyncCallback<String>) -> AnyView {
    let (clicked, pressed) = (target.clone(), target.clone());
    AnyView::new(view! {
        text(
            class = "sk-md-link",
            a11y:role = Role::Link,
            a11y:description = target,
            tabindex = {Focus::Sequential},
            on:click = move |_| on_link.run(clicked.clone()),
            on:key_down = move |ev| {
                if ev.key == Key::Named(NamedKey::Enter) {
                    ev.prevent_default();
                    on_link.run(pressed.clone());
                }
            },
        ) {{inlines(content, on_link)}}
    })
}
