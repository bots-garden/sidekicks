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
    .sk-log-empty { color: var(--zui-color-muted-foreground); }
    .sk-agents { flex-direction: column; gap: 2px; }
    .sk-agents-fold { align-self: flex-start; }
    .sk-agents-list { flex-direction: column; gap: 2px; }
    .sk-agent { flex-direction: column; padding: 4px 6px; border-radius: var(--zui-radius-md); }
    .sk-agent.sk-selected { background: var(--zui-color-sidebar-accent); }
    .sk-agent-line { flex-direction: row; align-items: center; gap: 6px; }
    .sk-agent-open { flex: 1; min-width: 0; justify-content: flex-start; gap: 6px; }
    .sk-agent-actions { flex-direction: row; gap: 2px; }
    .sk-agent-state { padding-left: 14px; font-size: 12px; color: var(--zui-color-muted-foreground); }
    .sk-agent-error { padding-left: 14px; font-size: 12px; color: var(--zui-color-danger); }
    .sk-dot { width: 8px; height: 8px; border-radius: 4px; background: var(--zui-color-muted-foreground); }
    .sk-dot[data-state=ready] { background: var(--zui-color-success); }
    .sk-dot[data-state=starting], .sk-dot[data-state=busy] { background: var(--zui-color-warning); }
    .sk-dot[data-state=error] { background: var(--zui-color-danger); }
    .sk-avatar { width: 18px; height: 18px; border-radius: 9px; align-items: center; justify-content: center; }
    .sk-avatar-logo { background: var(--zui-color-card); border: 1px solid var(--zui-color-border); }
    .sk-avatar-mark { width: 12px; height: 12px; color: var(--zui-color-foreground); }
    .sk-avatar-letter { font-size: 10px; font-weight: 700; color: var(--zui-color-primary-foreground); }
    .sk-avatar-1 { background: var(--zui-color-chart-1); }
    .sk-avatar-2 { background: var(--zui-color-chart-2); }
    .sk-avatar-3 { background: var(--zui-color-chart-3); }
    .sk-avatar-4 { background: var(--zui-color-chart-4); }
    .sk-avatar-5 { background: var(--zui-color-chart-5); }"
);
