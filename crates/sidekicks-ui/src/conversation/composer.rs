// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`Composer`]: the message box, its Send and Stop buttons.

use zgui::prelude::*;
use zgui::reactive::{LocalStorage, StoredValue, UnsyncCallback};
use zgui_ui::prelude::*;

use super::history::PromptHistory;
use crate::i18n::{Text, tr};

/// The message box of a conversation, several lines high, growing with its text up to a third
/// of the window and back to its first height once the text is sent (its style sheet: a minimum
/// and a maximum height, the text deciding in between).
///
/// <kbd>Enter</kbd> sends, <kbd>Shift</kbd>+<kbd>Enter</kbd> starts a new line; <kbd>↑</kbd> on
/// the first line brings back the earlier messages, <kbd>↓</kbd> on the last line comes back
/// towards the text being written. Send is also a button; Stop shows while an answer is
/// written. A message sent while an answer is written is not refused: the service queues it.
///
/// Props: `placeholder`, what the empty box says; `prompts`, the messages already sent in the
/// channel, oldest first; `busy`, whether an answer is being written; `actions`, what Send and
/// Stop do.
#[component]
#[must_use]
pub fn Composer(
    placeholder: String,
    prompts: Vec<String>,
    #[prop(into)] busy: Signal<bool>,
    actions: ComposerActions,
) -> impl IntoView {
    let ComposerActions { on_send, on_stop } = actions;
    let draft = RwSignal::new_local(String::new());
    let field = NodeRef::new();
    let history = StoredValue::new_local(PromptHistory::new(prompts));
    let empty = Signal::derive_local(move || draft.with(|text| text.trim().is_empty()));
    let send = move || {
        let text = draft.get_untracked().trim().to_owned();
        if text.is_empty() {
            return;
        }
        history.update_value(|history| history.add(&text));
        on_send.run(text);
        draft.set(String::new());
    };
    view! {
        column(class = "sk-composer") {
            Textarea(
                value = draft,
                node_ref = field,
                placeholder = placeholder,
                class = "sk-composer-field",
                a11y:label = tr(Text::ComposerLabel),
                on:key_down = move |ev| {
                    if ev.key == Key::Named(NamedKey::Enter) && !ev.modifiers.shift() {
                        ev.prevent_default();
                        send();
                    } else if let Some(recalled) = recall(&ev.key, draft, field, history) {
                        ev.prevent_default();
                        draft.set(recalled);
                    }
                },
            )
            row(class = "sk-composer-actions") {
                text(class = "sk-composer-hint") {{tr(Text::ComposerHint)}}
                if move || busy.get() {
                    Button(
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Sm,
                        on:click = move |_| on_stop.run(()),
                    ) {{tr(Text::ComposerStop)}}
                }
                Button(
                    size = ButtonSize::Sm,
                    disabled = empty,
                    a11y:label = tr(Text::ComposerSend),
                    on:click = move |_| send(),
                ) {
                    {tr(Text::ComposerSend)}
                }
            }
        }
    }
}

/// What the buttons of the message box do.
#[derive(Clone, Copy)]
pub struct ComposerActions {
    /// Sends the text given.
    pub on_send: UnsyncCallback<String>,
    /// Stops the answer being written.
    pub on_stop: UnsyncCallback<()>,
}

/// The text ↑ or ↓ brings back, when the caret is on the first line (↑) or the last (↓);
/// `None` for any other key, or when the caret has a line to move to.
fn recall(
    key: &Key,
    draft: RwSignal<String, LocalStorage>,
    field: NodeRef,
    history: StoredValue<PromptHistory, LocalStorage>,
) -> Option<String> {
    let text = draft.get_untracked();
    let caret = field.selection().unwrap_or(text.len()..text.len());
    let before = text.get(..caret.start).unwrap_or(&text);
    let after = text.get(caret.end..).unwrap_or_default();
    match key {
        Key::Named(NamedKey::ArrowUp) if !before.contains('\n') => {
            history.try_update_value(|history| history.back(&text))
        }
        Key::Named(NamedKey::ArrowDown) if !after.contains('\n') => {
            history.try_update_value(PromptHistory::forward).flatten()
        }
        _ => None,
    }
}
