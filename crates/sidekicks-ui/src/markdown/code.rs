// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! A code block of an answer: its language, then its text in a fixed-width font, kept on its
//! lines (a long line scrolls sideways rather than wrapping).

use zgui::prelude::*;

use super::parse::CodeBlock;

/// The elements of a code block.
#[must_use]
pub fn code_block(code: CodeBlock) -> impl IntoView {
    let label = code.language.clone().unwrap_or_default();
    view! {
        column(class = "sk-md-codeblock") {
            text(class = "sk-md-code-language") {{label}}
            box(class = "sk-md-pre") {
                text(class = "sk-md-code-text") {{code.text}}
            }
        }
    }
}
