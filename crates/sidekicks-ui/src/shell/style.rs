// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The shell's style sheet: colours from the theme tokens only (ADR 0002, decision 7), so the
//! shell follows the light and dark schemes.

use zgui::css;

/// Installed by the application with `with_stylesheet`.
pub const SHELL_CSS: &str = css!(
    ".sk-shell { height: 100%; flex-direction: column;
        background: var(--zui-color-background); color: var(--zui-color-foreground); }
    .sk-body { flex: 1; min-height: 0; flex-direction: row; }
    .sk-dock-bar { flex-direction: column; gap: 4px; padding: 8px 4px;
        padding-top: calc(8px + var(--sk-title-bar-inset, 0px));
        background: var(--zui-color-sidebar); border-right: 1px solid var(--zui-color-sidebar-border); }
    .sk-dock-bar-spacer { flex: 1; }
    .sk-panel { height: 100%; flex-direction: column; padding: 12px;
        padding-top: calc(12px + var(--sk-title-bar-inset, 0px));
        background: var(--zui-color-sidebar); color: var(--zui-color-sidebar-foreground); }
    .sk-panel-title { font-weight: 600; margin-bottom: 8px; }
    .sk-centre { height: 100%; flex: 1; min-width: 0; flex-direction: column;
        padding-top: var(--sk-title-bar-inset, 0px);
        background: var(--zui-color-background); }
    .sk-status-bar { flex-direction: row; gap: 12px; padding: 2px 10px; font-size: 12px;
        background: var(--zui-color-sidebar); color: var(--zui-color-muted-foreground);
        border-top: 1px solid var(--zui-color-sidebar-border); }"
);
