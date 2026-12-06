// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`PartView`]: one part of a message — text, reasoning, tool call or plan.

use sidekicks_app::conversation::{Message, Part, PartKind, PlanStatus, Role};
use zgui::prelude::*;
use zgui::reactive::{Memo, UnsyncCallback};
use zgui_ui::prelude::*;

use super::model::tool_status;
use crate::i18n::{Text, language, tr};
use crate::markdown::MarkdownProps;

/// The part at `index` of `message`, drawn after its kind (which never changes at an index).
///
/// The part is read through a memo: a fragment added to another part of the message leaves this
/// one untouched. The text of an agent is Markdown ([`Markdown`](crate::markdown::Markdown)),
/// its links handled by the [`LinkHandler`] of the conversation; the person's text is shown as
/// written.
///
/// Props: `message`, the message; `index`, the position of the part in it.
#[component]
#[must_use]
pub fn PartView(message: RwSignal<Message>, index: usize) -> impl IntoView {
    let part = Memo::new(move |_| message.with(|message| message.parts.get(index).cloned()));
    let kind = part.get_untracked().as_ref().map(Part::kind);
    match kind {
        Some(PartKind::Text) if message.with_untracked(|message| message.role) == Role::Agent => {
            let on_link = LinkHandler::current();
            let source = Signal::derive(move || text_of(part));
            AnyView::new(view! { Markdown(source = source, on_link = on_link) })
        }
        Some(PartKind::Text) => AnyView::new(view! {
            text(class = "sk-part-text") {{move || text_of(part)}}
        }),
        Some(PartKind::Thought) => AnyView::new(thought(part)),
        Some(PartKind::Tool) => AnyView::new(tool_line(part)),
        Some(PartKind::Plan) => AnyView::new(view! {
            text(class = "sk-part-plan") {{move || plan_of(part)}}
        }),
        None => AnyView::new(()),
    }
}

/// What a click on a link of an answer does, provided by the conversation for the parts below it.
#[derive(Clone, Copy)]
pub struct LinkHandler(pub UnsyncCallback<String>);

impl LinkHandler {
    /// Makes `handler` what the links below the current scope do.
    pub fn provide(handler: UnsyncCallback<String>) {
        provide_local_context(LinkHandler(handler));
    }

    /// The handler in force; one that does nothing when none was provided.
    #[must_use]
    pub fn current() -> UnsyncCallback<String> {
        use_local_context::<LinkHandler>().map_or_else(
            || UnsyncCallback::new(|_target: String| {}),
            |handler| handler.0,
        )
    }
}

/// The agent's reasoning, folded under its title.
///
#[must_use]
pub fn thought(part: Memo<Option<Part>>) -> impl IntoView {
    view! {
        Collapsible(class = "sk-part-thought") {
            CollapsibleTrigger {{tr(Text::MessageThought)}}
            CollapsibleContent {
                text(class = "sk-part-thought-text") {{move || text_of(part)}}
            }
        }
    }
}

/// A tool call on one line: its status and its title (the cards come with #60).
///
#[must_use]
pub fn tool_line(part: Memo<Option<Part>>) -> impl IntoView {
    let in_force = language();
    let line = move || match part.get() {
        Some(Part::Tool(call)) => {
            let status = tool_status(call.status).render(in_force(), &[]);
            format!("⚙ {} — {status}", call.title)
        }
        _ => String::new(),
    };
    view! { text(class = "sk-part-tool") {{line}} }
}

/// The text of a text or thought part.
fn text_of(part: Memo<Option<Part>>) -> String {
    part.with(|part| {
        part.as_ref()
            .and_then(Part::text)
            .unwrap_or_default()
            .to_owned()
    })
}

/// A plan, one step a line, each with its status.
fn plan_of(part: Memo<Option<Part>>) -> String {
    part.with(|part| match part {
        Some(Part::Plan(entries)) => entries
            .iter()
            .map(|entry| {
                let mark = match entry.status {
                    PlanStatus::Completed => '✓',
                    PlanStatus::InProgress => '⏵',
                    PlanStatus::Pending => '○',
                };
                format!("{mark} {}", entry.content)
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    })
}
