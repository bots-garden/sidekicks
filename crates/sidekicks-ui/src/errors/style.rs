// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The style sheet of [`ErrorText`](super::ErrorText), installed by the first one mounted:
//! colours from the theme tokens only (ADR 0002, decision 7).

use zgui::css;

/// The name the sheet is installed under, once per window.
pub(super) const SHEET: &str = "sk-errors";

/// The rules of an error explained.
pub(super) const CSS: &str = css!(
    ".sk-error { flex-direction: column; gap: 2px; font-size: 12px; }
    .sk-error-message { color: var(--zui-color-destructive); }
    .sk-error-action { color: var(--zui-color-foreground); }
    .sk-error-details { font-size: 11px; color: var(--zui-color-muted-foreground); }
    .sk-error-detail { font-family: var(--zui-type-family-mono); white-space: pre-wrap; }"
);
