// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The conversation's style sheet: colours from the theme tokens only (ADR 0002, decision 7).

use zgui::css;

/// Installed by [`ConversationView`](super::ConversationView) once per window.
pub const CONVERSATION_CSS: &str = css!(
    ".sk-conversation { height: 100%; flex: 1; min-height: 0; min-width: 0;
        flex-direction: column; background: var(--zui-color-background);
        color: var(--zui-color-foreground); }
    .sk-messages { flex: 1 1 auto; min-height: 0; }
    .sk-message-list { min-height: 100%; justify-content: flex-end; gap: 14px;
        padding: 16px 18px; }
    .sk-messages-end { height: 1px; flex: none; }
    .sk-conversation-empty { margin: auto; color: var(--zui-color-muted-foreground); }
    .sk-message { gap: 4px; min-width: 0; }
    .sk-message-author { flex-direction: row; gap: 8px; align-items: baseline; }
    .sk-message-name { font-weight: 600; }
    .sk-message[data-role=agent] .sk-message-name { color: var(--zui-color-primary); }
    .sk-message-note { font-size: 12px; font-style: italic;
        color: var(--zui-color-muted-foreground); }
    .sk-part-text { white-space: pre-wrap; }
    .sk-part-thought { font-size: 13px; color: var(--zui-color-muted-foreground); }
    .sk-part-thought-text { white-space: pre-wrap; padding-left: 14px; }
    .sk-part-tool { font-size: 13px; color: var(--zui-color-muted-foreground); }
    .sk-part-plan { font-size: 13px; white-space: pre-wrap; }
    .sk-message-ending { font-size: 12px; color: var(--zui-color-muted-foreground); }
    .sk-stuck { flex-direction: row; align-items: center; gap: 10px; margin: 0 18px 8px;
        padding: 8px 12px; border: 1px solid var(--zui-color-destructive);
        border-radius: var(--zui-radius-md); color: var(--zui-color-destructive); font-size: 13px; }
    .sk-stuck-text { flex: 1; }
    .sk-turn { flex: none; flex-direction: row; align-items: center; }
    .sk-turn-main { flex: 1; min-width: 0; }
    .sk-usage { flex: none; flex-direction: row; align-items: center; gap: 8px;
        padding: 0 18px 0 8px; font-size: 12px; color: var(--zui-color-muted-foreground); }
    .sk-usage-track { width: 72px; flex: none; }
    .sk-turn-line { flex-direction: row; align-items: center; gap: 6px; min-height: 20px;
        padding: 0 18px; font-size: 12px; font-style: italic;
        color: var(--zui-color-muted-foreground); }
    .sk-composer { flex: none; gap: 6px; padding: 6px 18px 14px; }
    .sk-composer-field { min-height: 64px; max-height: 33vh; overflow-y: auto; }
    .sk-composer-actions { flex-direction: row; align-items: center; gap: 8px; }
    .sk-composer-hint { flex: 1; font-size: 11px; color: var(--zui-color-muted-foreground); }"
);
