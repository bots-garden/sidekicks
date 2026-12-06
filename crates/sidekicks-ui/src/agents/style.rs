// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The style sheet of the agents' views, installed by the first of them mounted: colours from
//! the theme tokens only (ADR 0002, decision 7).

use zgui::css;

/// The name the sheet is installed under, once per window.
pub(crate) const SHEET: &str = "sk-agents";

/// The rules of the Agents and Logs panels.
pub(crate) const CSS: &str = css!(
    ".sk-logs { flex: 1; min-height: 0; flex-direction: column; gap: 6px; }
    .sk-logs-agents { flex-direction: row; flex-wrap: wrap; gap: 4px; }
    .sk-chosen { background: var(--zui-color-sidebar-accent);
        color: var(--zui-color-sidebar-accent-foreground); }
    .sk-log { flex: 1; min-height: 0; border-radius: var(--zui-radius-md);
        background: var(--zui-color-muted); }
    .sk-log-line, .sk-log-empty { padding: 0 8px; font-size: 12px;
        font-family: var(--zui-type-family-mono); }
    .sk-log-empty { color: var(--zui-color-muted-foreground); }"
);
