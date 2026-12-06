// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`tool_card`]: one tool call of an answer as a card — its kind, title and status in a header
//! that folds and unfolds what the tool was given, the changes it made and what it gave back.
//!
//! Go reference: `frontend/src/lib/chat/ToolCallCard.svelte`.

use sidekicks_app::conversation::{Diff, Part, ToolCall};
use zgui::prelude::*;
use zgui::reactive::Memo;
use zgui_ui::prelude::*;

use super::model::tool_status;
use super::tool_model::{
    DIFF_SHOWN_ROWS, DiffRow, OUTPUT_SHOWN_CHARS, OUTPUT_SHOWN_LINES, card_title, clip, diff_rows,
    starts_folded, status_mark, status_name, tool_kind,
};
use crate::i18n::{Language, Text, language};

/// The card of the tool call held by `part`, updated in place as the agent reports on the call.
///
/// The header is the disclosure's button: its accessible name says the kind, the title and the
/// status ("Command: Run the tests — done"), and its expanded state whether the details show.
/// Enter, Space or a click fold and unfold them. A card is unfolded until its output is long
/// ([`starts_folded`]); once the person folds or unfolds it, it stays as they left it.
///
/// The details are built only while they show: input, then each diff (removed and added lines
/// marked `-` and `+`, coloured from the theme), then the output.
#[must_use]
pub fn tool_card(part: Memo<Option<Part>>) -> impl IntoView {
    let call = Memo::new(move |_| match part.get() {
        Some(Part::Tool(call)) => Some(call),
        _ => None,
    });
    let chosen = RwSignal::new(None::<bool>);
    let showing = Signal::derive_local(move || {
        chosen
            .get()
            .unwrap_or_else(|| !call.with(|call| call.as_ref().is_some_and(starts_folded)))
    });
    let open = Binding::controlled(showing, move |open| chosen.set(Some(open)));
    let in_force = language();
    let status = move || call.with(|call| call.as_ref().map(|call| call.status));
    let data_status = move || status().map(|status| status_name(status).to_owned());
    let details = {
        let in_force = in_force.clone();
        move || match (showing.get(), call.get()) {
            (true, Some(call)) => AnyView::new(details(&call, in_force())),
            _ => AnyView::new(()),
        }
    };
    view! {
        Collapsible(class = "sk-tool", open = open, attr:data-status = data_status) {
            CollapsibleTrigger(class = "sk-tool-head", a11y:label = read(call, in_force.clone(), header_label)) {
                {header(call, in_force)}
            }
            CollapsibleContent {
                column(class = "sk-tool-body") {{details}}
            }
        }
    }
}

/// A text read off the call in the language in force, following both; empty without a call.
fn read<L>(
    call: Memo<Option<ToolCall>>,
    in_force: L,
    of: fn(&ToolCall, Language) -> String,
) -> impl Fn() -> String + Clone + 'static
where
    L: Fn() -> Language + Clone + 'static,
{
    move || {
        call.with(|call| {
            call.as_ref()
                .map_or_else(String::new, |call| of(call, in_force()))
        })
    }
}

/// The accessible name of the header: "Command: Run the tests — done".
fn header_label(call: &ToolCall, language: Language) -> String {
    Text::ToolCardLabel.render(
        language,
        &[
            ("kind", &tool_kind(call.kind).render(language, &[])),
            ("title", &card_title(call)),
            ("status", &tool_status(call.status).render(language, &[])),
        ],
    )
}

/// The visible header: the status mark, the kind, the title, the status word.
fn header(
    call: Memo<Option<ToolCall>>,
    in_force: impl Fn() -> Language + Clone + 'static,
) -> impl IntoView {
    let mark = read(call, in_force.clone(), |call, _| {
        status_mark(call.status).to_string()
    });
    let kind = read(call, in_force.clone(), |call, language| {
        tool_kind(call.kind).render(language, &[])
    });
    let title = read(call, in_force.clone(), |call, _| card_title(call));
    let status = read(call, in_force, |call, language| {
        tool_status(call.status).render(language, &[])
    });
    view! {
        text(class = "sk-tool-mark", a11y:hidden = true) {{mark}}
        text(class = "sk-tool-kind") {{kind}}
        text(class = "sk-tool-title") {{title}}
        text(class = "sk-tool-status") {{status}}
    }
}

/// The details of `call`, in `language`: its input, its diffs, its output.
fn details(call: &ToolCall, language: Language) -> impl IntoView {
    let mut sections = Vec::new();
    if let Some(input) = &call.input {
        sections.push(section(
            Text::ToolInput.render(language, &[]),
            AnyView::new(view! { text(class = "sk-tool-pre") {{input.clone()}} }),
        ));
    }
    for diff in &call.diffs {
        sections.push(diff_section(diff, language));
    }
    if !call.output.is_empty() {
        let (shown, left_out) = clip(&call.output, OUTPUT_SHOWN_LINES, OUTPUT_SHOWN_CHARS);
        let shown = shown.to_owned();
        sections.push(section(
            Text::ToolOutput.render(language, &[]),
            AnyView::new(view! {
                text(class = "sk-tool-pre sk-tool-output") {{shown}}
                {cut_note(left_out, language)}
            }),
        ));
    }
    sections
}

/// A titled section of the details.
fn section(title: String, body: AnyView) -> AnyView {
    AnyView::new(view! {
        column(class = "sk-tool-section") {
            text(class = "sk-tool-label") {{title}}
            {body}
        }
    })
}

/// A diff: its file, then its rows, the unchanged lines far from a change left out.
fn diff_section(diff: &Diff, language: Language) -> AnyView {
    let path = diff.path.display().to_string();
    let title = if diff.is_new_file() {
        Text::ToolNewFile
    } else {
        Text::ToolChange
    }
    .render(language, &[("path", &path)]);
    let rows = diff_rows(&diff.lines());
    let left_out = rows.len().saturating_sub(DIFF_SHOWN_ROWS);
    let shown: Vec<AnyView> = rows
        .into_iter()
        .take(DIFF_SHOWN_ROWS)
        .map(|row| diff_row(row, language))
        .collect();
    section(
        title,
        AnyView::new(view! {
            column(class = "sk-tool-diff") {
                {shown}
                {cut_note(left_out, language)}
            }
        }),
    )
}

/// One row of a diff: a line with its mark, or the count of the unchanged lines left out.
fn diff_row(row: DiffRow, language: Language) -> AnyView {
    match row {
        DiffRow::Line(line) => {
            let change = match line.change.mark() {
                '+' => "added",
                '-' => "removed",
                _ => "same",
            };
            let shown = format!("{} {}", line.change.mark(), line.text);
            AnyView::new(view! {
                text(class = "sk-tool-line", attr:data-change = change) {{shown}}
            })
        }
        DiffRow::Skipped(count) => {
            let note = Text::ToolSkippedLines.render(language, &[("count", &count.to_string())]);
            AnyView::new(view! { text(class = "sk-tool-note") {{note}} })
        }
    }
}

/// The note under an output or a diff cut short; nothing when nothing was left out.
fn cut_note(left_out: usize, language: Language) -> AnyView {
    if left_out == 0 {
        return AnyView::new(());
    }
    let note = Text::ToolCut.render(language, &[("count", &left_out.to_string())]);
    AnyView::new(view! { text(class = "sk-tool-note") {{note}} })
}
