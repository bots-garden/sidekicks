// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`UsageGauge`]: how much of the agent's context window is already used.

use sidekicks_app::conversation::Usage;
use zgui::prelude::*;
use zgui::reactive::LocalStorage;
use zgui_ui::prelude::*;

use super::state::ConversationState;
use crate::i18n::{Text, language};

/// The share of the window in use, rounded and capped at 100; `None` when the size is unknown
/// (0), when there is no gauge to show.
///
/// ```
/// use sidekicks_app::conversation::Usage;
/// use sidekicks_ui::conversation::usage_share;
///
/// assert_eq!(usage_share(Usage { used: 53_000, size: 200_000 }), Some(27));
/// assert_eq!(usage_share(Usage { used: 300, size: 200 }), Some(100));
/// assert_eq!(usage_share(Usage { used: 53_000, size: 0 }), None);
/// ```
#[must_use]
pub fn usage_share(usage: Usage) -> Option<u64> {
    (usage.size > 0).then(|| {
        let share = usage
            .used
            .saturating_mul(100)
            .saturating_add(usage.size / 2)
            / usage.size;
        share.min(100)
    })
}

/// A count of tokens, short: as is under a thousand, in thousands (`k`) above, in millions
/// (`M`) for a whole number of millions.
///
/// ```
/// use sidekicks_ui::conversation::tokens;
///
/// assert_eq!(tokens(850), "850");
/// assert_eq!(tokens(53_400), "53k");
/// assert_eq!(tokens(200_000), "200k");
/// assert_eq!(tokens(1_000_000), "1M");
/// assert_eq!(tokens(1_048_576), "1049k");
/// ```
#[must_use]
pub fn tokens(count: u64) -> String {
    const MILLION: u64 = 1_000_000;
    if count < 1_000 {
        count.to_string()
    } else if count.is_multiple_of(MILLION) {
        format!("{}M", count / MILLION)
    } else {
        format!("{}k", count.saturating_add(500) / 1_000)
    }
}

/// The agent whose gauge is shown and its use, while that use is known.
type Shown = Signal<Option<(String, Usage)>, LocalStorage>;

/// The use of the context window of the agent answering, or of `agent` between two answers:
/// "context: 27 % (53k / 200k)" and a bar. Hidden until the agent reports a use with a known
/// window size (`usage:changed`), and follows each new report.
///
/// For a screen reader, the bar is a progress indicator named "Context of alice", whose value is
/// the same text and whose description says what it measures.
///
/// Props: `state`, the conversation; `agent`, the agent of the conversation.
#[component]
#[must_use]
pub fn UsageGauge(state: ConversationState, agent: String) -> impl IntoView {
    let shown: Shown = Signal::derive_local(move || {
        let who = state.turn().answering.unwrap_or_else(|| agent.clone());
        let usage = state.usage(&who).filter(|usage| usage.size > 0)?;
        Some((who, usage))
    });
    view! {
        if move || shown.with(Option::is_some) {
            row(class = "sk-usage") {{usage_bar(shown)}}
        }
    }
}

/// The text and the bar of a gauge being shown.
fn usage_bar(shown: Shown) -> impl IntoView {
    let in_force = language();
    let line = {
        let in_force = in_force.clone();
        move || {
            shown.get().map_or_else(String::new, |(_, usage)| {
                let percent = usage_share(usage).unwrap_or_default().to_string();
                Text::Usage.render(
                    in_force(),
                    &[
                        ("percent", &percent),
                        ("used", &tokens(usage.used)),
                        ("size", &tokens(usage.size)),
                    ],
                )
            })
        }
    };
    let label = {
        let in_force = in_force.clone();
        move || {
            let agent = shown.get().map(|(agent, _)| agent).unwrap_or_default();
            Text::UsageLabel.render(in_force(), &[("agent", &agent)])
        }
    };
    let hint = move || Text::UsageHint.render(in_force(), &[]);
    let value = Signal::derive_local(move || {
        shown
            .get()
            .and_then(|(_, usage)| usage_share(usage))
            .and_then(|share| u32::try_from(share).ok())
            .map(f64::from)
    });
    view! {
        text(class = "sk-usage-text", a11y:hidden = true) {{line.clone()}}
        box(class = "sk-usage-track") {
            Progress(
                value = value,
                max = 100.0,
                a11y:label = label,
                a11y:value = line,
                a11y:description = hint,
            )
        }
    }
}
