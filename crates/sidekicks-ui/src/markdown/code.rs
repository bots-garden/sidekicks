// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! A code block of an answer: its language, then its text in a fixed-width font, kept on its
//! lines (a long line scrolls sideways rather than wrapping), coloured once its grammar is ready.

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use zgui::prelude::*;
use zgui::reactive::{blocking, spawn_local};

use super::highlight::{Segment, language_name, paint};
use super::parse::CodeBlock;

/// How many coloured blocks are kept, so a block drawn again is coloured at once.
const KEPT: usize = 128;

thread_local! {
    /// The colours of the blocks already painted, by language and text.
    static PAINTED: RefCell<HashMap<u64, Vec<Segment>>> = RefCell::new(HashMap::new());
}

/// The elements of a code block.
///
/// The code is plain text first. Once the fence is closed, and when the language is one that is
/// coloured, it is highlighted off the interface thread (the grammar's query is compiled then)
/// and recoloured when that is done; a block still being written stays plain.
#[must_use]
pub fn code_block(code: CodeBlock) -> impl IntoView {
    let label = code.language.clone().unwrap_or_default();
    let painted = RwSignal::new(None::<Vec<Segment>>);
    if code.closed
        && let Some(language) = code.language.as_deref().and_then(language_name)
    {
        colour(language, code.text.clone(), painted);
    }
    let text = code.text;
    view! {
        column(class = "sk-md-codeblock") {
            text(class = "sk-md-code-language") {{label}}
            box(class = "sk-md-pre") {
                text(class = "sk-md-code-text") {{move || runs(painted, &text)}}
            }
        }
    }
}

/// Writes the colours of `text` into `painted`: from what was kept, or after highlighting it on
/// a worker thread.
fn colour(language: &'static str, text: String, painted: RwSignal<Option<Vec<Segment>>>) {
    let key = key_of(language, &text);
    if let Some(kept) = PAINTED.with_borrow(|kept| kept.get(&key).cloned()) {
        painted.set(Some(kept));
        return;
    }
    // The task belongs to the block: it ends with it.
    let _task = spawn_local(async move {
        let Some(runs) = blocking(move || paint(language, &text)).await else {
            return;
        };
        PAINTED.with_borrow_mut(|kept| {
            if kept.len() >= KEPT {
                kept.clear();
            }
            kept.insert(key, runs.clone());
        });
        painted.set(Some(runs));
    });
}

fn key_of(language: &str, text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    (language, text).hash(&mut hasher);
    hasher.finish()
}

/// The coloured runs once they are there, the plain text until then.
fn runs(painted: RwSignal<Option<Vec<Segment>>>, plain: &str) -> AnyView {
    match painted.get() {
        Some(runs) => AnyView::new(
            runs.into_iter()
                .map(|run| match run.class {
                    Some(class) => AnyView::new(view! { text(class = class) {{run.text}} }),
                    None => AnyView::new(view! { text {{run.text}} }),
                })
                .collect::<Vec<_>>(),
        ),
        None => AnyView::new(view! { text {{plain.to_owned()}} }),
    }
}
