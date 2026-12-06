// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The status line: how many agents run, how many are in error, the configuration in use.

use super::state::use_agents;
use crate::i18n::{Text, tr};

/// The status line, for the shell's status bar: `● 2 active agents · 1 in error · Configuration:
/// config.yaml`. It follows `agent:state` (through the [`Agents`](super::Agents) provided above
/// the current scope; none counts as no agent), the language, and the file name `config` gives
/// (tracked when it reads a signal, such as [`Settings::file`](crate::settings::Settings::file),
/// which follows `config:changed`).
///
/// ```no_run
/// use sidekicks_ui::agents::status_line;
/// use zgui::prelude::*;
///
/// let status = Signal::derive(status_line(|| Some("config.yaml".to_owned())));
/// ```
pub fn status_line(
    config: impl Fn() -> Option<String> + Clone + Send + Sync + 'static,
) -> impl Fn() -> String + Clone + Send + Sync + 'static {
    let agents = use_agents();
    let one = tr(Text::StatusAgentsOne);
    let other = tr(Text::StatusAgentsOther);
    let errors = tr(Text::StatusAgentsInError);
    let file = tr(Text::StatusConfig);
    move || {
        let active = agents.as_ref().map_or(0, super::Agents::active_count);
        let in_error = agents.as_ref().map_or(0, super::Agents::error_count);
        let count = if active == 1 { one() } else { other() };
        let mut parts = vec![count.replace("{count}", &active.to_string())];
        if in_error > 0 {
            parts.push(errors().replace("{count}", &in_error.to_string()));
        }
        if let Some(config) = config() {
            parts.push(file().replace("{file}", &config));
        }
        parts.join(" · ")
    }
}
