// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`permission_card`]: an agent asks whether it may run a tool call — in plain words, with the
//! answers it offers, Stop, and, once answered, the outcome in words.
//!
//! Go reference: `frontend/src/lib/chat/PermissionCard.svelte`.

use sidekicks_app::conversation::{Permission, PermissionOption};
use zgui::prelude::*;
use zgui::reactive::{Memo, UnsyncCallback};
use zgui::vocab::Live;
use zgui_ui::prelude::*;

use super::permission_model::{
    AskedPermission, asks, is_irreversible, is_main_option, kind_name, main_detail, option_text,
    outcome_name, outcome_text,
};
use super::state::ConversationState;
use crate::i18n::{Language, Text, language};

/// What the buttons of the permission cards do, provided by the conversation for the cards
/// below it: answer a request (its id, the option chosen), and stop the answer being written.
#[derive(Clone, Copy)]
pub struct PermissionActions {
    /// Gives the person's choice: the request's id and the option's id.
    pub on_answer: UnsyncCallback<(String, String)>,
    /// Stops the answer being written (Stop).
    pub on_stop: UnsyncCallback<()>,
}

impl PermissionActions {
    /// Makes these the actions of the cards below the current scope.
    pub fn provide(self) {
        provide_local_context(self);
    }

    /// The actions in force; actions that do nothing when none were provided.
    #[must_use]
    pub fn current() -> Self {
        use_local_context::<PermissionActions>().unwrap_or_else(|| PermissionActions {
            on_answer: UnsyncCallback::new(|_answer: (String, String)| {}),
            on_stop: UnsyncCallback::new(|()| {}),
        })
    }
}

/// The card of the permission request `id` of the conversation.
///
/// It says what the agent wants to do ("alice wants to run a command") and the detail that
/// matters (the command, the file), warns when that may destroy data, and says when the agent
/// insists after refusals. While the request waits, it offers one button per answer of the
/// agent, under Sidekicks' own words: "Allow once" first and strongest, "Always allow in this
/// session", then the plain refusal, "Refuse for this session" when offered (else "Refuse just
/// this once"), the other refusal drawn lighter; and Stop, in the destructive colour when the
/// agent insists ([`Permission::propose_stop`]). Once answered or cancelled, the buttons are
/// gone and the outcome is said in words, announced politely. The agent's raw request is under
/// "Technical details".
///
/// For a screen reader the card is an alert named "Permission request: alice wants to run a
/// command" while it waits, a group once it ended; each button is named by its words and
/// described by the agent's own label.
#[must_use]
pub fn permission_card(state: ConversationState, id: String) -> impl IntoView {
    let asked = Memo::new(move |_| state.permission(&id));
    let actions = PermissionActions::current();
    let in_force = language();
    let label = {
        let in_force = in_force.clone();
        move || {
            asked.with(|asked| {
                asked.as_ref().map_or_else(String::new, |asked| {
                    let language = in_force();
                    Text::PermissionCardLabel.render(
                        language,
                        &[("request", &sentence(&asked.permission, language))],
                    )
                })
            })
        }
    };
    let waiting = move || asked.with(|asked| asked.as_ref().is_some_and(|a| a.outcome.is_none()));
    let role = move || if waiting() { Role::Alert } else { Role::Group };
    let data_state = move || {
        asked.with(|asked| {
            Some(outcome_name(asked.as_ref().and_then(|asked| asked.outcome.as_ref())).to_owned())
        })
    };
    let body = move || match asked.get() {
        Some(asked) => AnyView::new(card_body(&asked, in_force(), actions)),
        None => AnyView::new(()),
    };
    view! {
        column(class = "sk-permission", a11y:role = role, a11y:label = label,
            attr:data-state = data_state) {{body}}
    }
}

/// What the agent wants to do, in a sentence of `language`.
fn sentence(permission: &Permission, language: Language) -> String {
    asks(permission.request.kind).render(language, &[("agent", &permission.agent)])
}

/// The inside of the card, in `language`.
fn card_body(
    asked: &AskedPermission,
    language: Language,
    actions: PermissionActions,
) -> Vec<AnyView> {
    let permission = &asked.permission;
    let mut parts = vec![line("sk-permission-title", sentence(permission, language))];
    let detail = main_detail(&permission.request);
    if !detail.is_empty() {
        parts.push(line("sk-permission-detail", detail));
    }
    if is_irreversible(&permission.request) {
        parts.push(line(
            "sk-permission-danger",
            Text::PermissionIrreversible.render(language, &[]),
        ));
    }
    if permission.propose_stop() {
        let count = permission.rejections.to_string();
        let insists = Text::PermissionInsists
            .render(language, &[("agent", &permission.agent), ("count", &count)]);
        parts.push(line("sk-permission-insists", insists));
    }
    match &asked.outcome {
        None => parts.push(buttons(permission, language, actions)),
        Some(outcome) => {
            let said = outcome_text(outcome).render(language, &[]);
            parts.push(AnyView::new(view! {
                text(class = "sk-permission-outcome", a11y:live = Live::Polite) {{said}}
            }));
        }
    }
    parts.push(technical_details(permission, language));
    parts
}

/// A line of text with its class.
fn line(class: &'static str, said: String) -> AnyView {
    AnyView::new(view! { text(class = class) {{said}} })
}

/// The answers offered, in the order to show them, then Stop.
fn buttons(permission: &Permission, language: Language, actions: PermissionActions) -> AnyView {
    let mut row: Vec<AnyView> = permission
        .request
        .ordered_options()
        .into_iter()
        .map(|option| answer_button(permission, option, language, actions.on_answer))
        .collect();
    row.push(stop_button(permission, language, actions.on_stop));
    AnyView::new(view! { row(class = "sk-permission-buttons") {{row}} })
}

/// The button of one answer: Sidekicks' words for its kind, the agent's own as its description.
fn answer_button(
    permission: &Permission,
    option: &PermissionOption,
    language: Language,
    on_answer: UnsyncCallback<(String, String)>,
) -> AnyView {
    let words = option_text(option.kind).render(language, &[]);
    let hint = Text::PermissionAgentWords.render(language, &[("name", &option.name)]);
    let variant = match (
        is_main_option(&permission.request, option),
        option.kind.is_reject(),
    ) {
        (true, false) => ButtonVariant::Default,
        (false, false) => ButtonVariant::Secondary,
        (true, true) => ButtonVariant::Outline,
        (false, true) => ButtonVariant::Ghost,
    };
    let chosen = (permission.id.clone(), option.id.clone());
    AnyView::new(view! {
        Button(
            variant = variant,
            size = ButtonSize::Sm,
            a11y:label = words.clone(),
            a11y:description = hint,
            attr:data-kind = kind_name(option.kind),
            on:click = move |_| on_answer.run(chosen.clone()),
        ) {{words}}
    })
}

/// Stop: drawn in the destructive colour when the agent insists, quietly otherwise.
fn stop_button(
    permission: &Permission,
    language: Language,
    on_stop: UnsyncCallback<()>,
) -> AnyView {
    let agent = [("agent", permission.agent.as_str())];
    let words = Text::StopAgent.render(language, &agent);
    let name = Text::PermissionStop.render(language, &agent);
    let variant = if permission.propose_stop() {
        ButtonVariant::Destructive
    } else {
        ButtonVariant::Ghost
    };
    AnyView::new(view! {
        Button(
            class = "sk-permission-stop",
            variant = variant,
            size = ButtonSize::Sm,
            a11y:label = name,
            on:click = move |_| on_stop.run(()),
        ) {{words}}
    })
}

/// The request as the agent sent it, folded: its title and its raw input.
fn technical_details(permission: &Permission, language: Language) -> AnyView {
    let request = &permission.request;
    let raw = [Some(request.title.as_str()), request.raw_input.as_deref()]
        .into_iter()
        .flatten()
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    let title = Text::PermissionDetails.render(language, &[]);
    AnyView::new(view! {
        Collapsible(class = "sk-permission-details") {
            CollapsibleTrigger {{title}}
            CollapsibleContent {
                text(class = "sk-tool-pre") {{raw}}
            }
        }
    })
}
