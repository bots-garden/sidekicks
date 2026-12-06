// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The zgui views of Sidekicks: shell, panels, conversation, agent view and assistants.
//!
//! With the binary, the only crate allowed to depend on zgui (ADR 0002).
//!
//! - [`theme`]: the palette, the light/dark/system choice and the contrast rules.
//! - [`agents`]: the agents' state fed by the event bus, the status line, the Logs panel.
//! - [`assets`]: the logo and the application icon.
//! - [`bridge`]: the event bus drained into signals on the UI thread.
//! - [`conversation`]: the conversation view, its messages and its message box.
//! - [`errors`]: errors in plain words, with what to do ([`errors::ErrorText`]).
//! - [`i18n`]: the texts of the interface in English and French, switched live.
//! - [`markdown`]: Markdown turned into zgui elements, for the answers.
//! - [`shell`]: the window layout, the dock of panels and its saved layout.
//! - [`settings`]: the Settings panel, the configuration file in a checked YAML editor.

pub mod agents;
pub mod assets;
pub mod bridge;
pub mod conversation;
pub mod errors;
pub mod i18n;
pub mod markdown;
pub mod settings;
pub mod shell;
pub mod theme;
