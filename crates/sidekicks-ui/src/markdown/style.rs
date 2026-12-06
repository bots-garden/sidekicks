// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The style sheet of Markdown: colours from the theme tokens only (ADR 0002, decision 7).

use zgui::css;

/// Installed by [`Markdown`](super::Markdown) once per window.
pub const MARKDOWN_CSS: &str = css!(
    ".sk-md { gap: 8px; min-width: 0; }
    .sk-md-p { white-space: pre-wrap; overflow-wrap: anywhere; }
    .sk-md-h { font-weight: 600; }
    .sk-md-h[data-level='1'] { font-size: 20px; }
    .sk-md-h[data-level='2'] { font-size: 17px; }
    .sk-md-h[data-level='3'] { font-size: 15px; }
    .sk-md-strong { font-weight: 600; }
    .sk-md-em { font-style: italic; }
    .sk-md-del { text-decoration: line-through; }
    .sk-md-code { font-family: var(--zui-type-family-mono); font-size: 0.92em;
        background: var(--zui-color-muted); border-radius: 4px; }
    .sk-md-link { color: var(--zui-color-primary); text-decoration: underline; cursor: pointer; }
    .sk-md-list { gap: 4px; }
    .sk-md-item { flex-direction: row; gap: 6px; }
    .sk-md-marker { flex: none; min-width: 16px; color: var(--zui-color-muted-foreground); }
    .sk-md-item-body { flex: 1; min-width: 0; gap: 4px; }
    .sk-md-quote { gap: 6px; padding-left: 12px; color: var(--zui-color-muted-foreground);
        border-left: 3px solid var(--zui-color-primary); }
    .sk-md-hr { height: 1px; background: var(--zui-color-border); }
    .sk-md-table-frame { max-width: 100%; overflow-x: auto; }
    .sk-md-table { display: grid; border-top: 1px solid var(--zui-color-border);
        border-left: 1px solid var(--zui-color-border); }
    .sk-md-th, .sk-md-td { padding: 4px 10px; border-right: 1px solid var(--zui-color-border);
        border-bottom: 1px solid var(--zui-color-border); }
    .sk-md-th { font-weight: 600; background: var(--zui-color-muted); }
    .sk-md-codeblock { gap: 2px; padding: 6px 12px 10px; border-radius: var(--zui-radius-md);
        border: 1px solid var(--zui-color-border); background: var(--zui-color-muted); }
    .sk-md-code-language { font-size: 11px; color: var(--zui-color-muted-foreground); }
    .sk-md-pre { overflow-x: auto; }
    .sk-md-code-text { white-space: pre; font-family: var(--zui-type-family-mono);
        font-size: 13px; color: var(--zui-color-foreground); }
    .sk-syn-keyword { color: var(--zui-color-info); }
    .sk-syn-string { color: var(--zui-color-success); }
    .sk-syn-comment { color: var(--zui-color-muted-foreground); font-style: italic; }
    .sk-syn-constant { color: var(--zui-color-warning); }
    .sk-syn-function { color: var(--zui-color-primary); }
    .sk-syn-type { color: color-mix(in oklab, var(--zui-color-info) 50%, var(--zui-color-success)); }
    .sk-syn-property { color: color-mix(in oklab, var(--zui-color-info) 50%, var(--zui-color-foreground)); }"
);
