// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The Settings panel's style sheet: colours from the theme tokens only (ADR 0002, decision 7),
//! the editor's text, background and syntax colours included.

use zgui::css;

/// Installed by the application with `with_stylesheet`, next to the shell's.
pub const SETTINGS_CSS: &str = css!(
    ".sk-settings { flex: 1; min-height: 0; flex-direction: column; gap: 8px; }
    .sk-settings-path { font-size: 12px; color: var(--zui-color-muted-foreground); }
    .sk-settings-editor { flex: 1; min-height: 160px; font-family: monospace; font-size: 13px;
        padding: 6px; border-radius: 6px; border: 1px solid var(--zui-color-border);
        background: var(--zui-color-card); color: var(--zui-color-card-foreground);
        --editor-gutter-bg: var(--zui-color-card);
        --editor-gutter-fg: var(--zui-color-muted-foreground);
        --editor-gutter-current-fg: var(--zui-color-foreground);
        --editor-current-line: var(--zui-color-muted);
        --editor-selection: var(--zui-color-accent);
        --editor-cursor: var(--zui-color-foreground);
        --syntax-property: var(--zui-color-primary);
        --syntax-string: var(--zui-color-sidebar-primary);
        --syntax-number: var(--zui-color-ring);
        --syntax-boolean: var(--zui-color-ring);
        --syntax-comment: var(--zui-color-muted-foreground);
        --syntax-punctuation: var(--zui-color-muted-foreground);
        --sk-settings-error: var(--zui-color-destructive);
        --sk-settings-warning: var(--zui-color-ring); }
    .sk-settings-problems { flex-direction: column; gap: 2px; max-height: 30%; overflow: auto;
        font-size: 12px; }
    .sk-settings-problem { color: var(--zui-color-destructive); }
    .sk-settings-valid, .sk-settings-notice, .sk-settings-recent-title {
        color: var(--zui-color-muted-foreground); }
    .sk-settings-actions, .sk-settings-open { flex-direction: row; gap: 8px; align-items: center; }
    .sk-settings-open-path { flex: 1; min-width: 0; }
    .sk-settings-files { flex-direction: column; gap: 4px; }"
);
