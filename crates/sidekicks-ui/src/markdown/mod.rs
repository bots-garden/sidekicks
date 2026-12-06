// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Markdown for the answers of the agents (ADR 0002, decision 3: zgui has no Markdown
//! component). `pulldown-cmark` reads the text ([`parse`]): `CommonMark`, tables, task lists and
//! strikethrough; raw HTML is shown as text, never rendered. [`Markdown`] turns the blocks into
//! zgui elements, once per frame at most, rebuilding only the blocks that changed.
//!
//! Go reference: `frontend/src/lib/markdown.ts`, `chat/Markdown.svelte`.

mod code;
mod highlight;
mod parse;
mod read;
mod style;
mod view;

pub use code::code_block;
pub use highlight::{Segment, class_of, language_name, paint};
pub use parse::{Block, CodeBlock, Inline, keyed, parse};
pub use style::MARKDOWN_CSS;
pub use view::{Markdown, MarkdownProps};
