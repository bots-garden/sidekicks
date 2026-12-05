// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The zgui views of Sidekicks: shell, panels, conversation, agent view and assistants.
//!
//! With the binary, the only crate allowed to depend on zgui (ADR 0002).
//!
//! - [`theme`]: the palette, the light/dark/system choice and the contrast rules.
//! - [`assets`]: the logo and the application icon.

pub mod assets;
pub mod theme;
