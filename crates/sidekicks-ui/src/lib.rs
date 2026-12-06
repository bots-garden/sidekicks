// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The zgui views of Sidekicks: shell, panels, conversation, agent view and assistants.
//!
//! With the binary, the only crate allowed to depend on zgui (ADR 0002).
//!
//! - [`theme`]: the palette, the light/dark/system choice and the contrast rules.
//! - [`assets`]: the logo and the application icon.
//! - [`bridge`]: the event bus drained into signals on the UI thread.
//! - [`shell`]: the window layout, the dock of panels and its saved layout.

pub mod assets;
pub mod bridge;
pub mod shell;
pub mod theme;
