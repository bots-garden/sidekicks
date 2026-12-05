// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The window's shell: a dock of panels at the left (Channels, Agents, Settings, Logs), the
//! centre, a status bar; the dock resizes and folds, and its layout is saved between launches.
//!
//! Adding a panel is one [`PanelRegistry::register`] call (see [`default_panels`]).

mod active_panel;
mod dock_bar;
mod layout;
mod panels;
mod registry;
mod split;
mod style;
mod view;

pub use active_panel::{ActivePanel, ActivePanelProps};
pub use dock_bar::{DockBar, DockBarProps};
pub use layout::{DEFAULT_DOCK, DOCK_RANGE, Layout};
pub use panels::default_panels;
pub use registry::{Panel, PanelRegistry, RegistryError};
pub use split::{DockSplit, DockSplitProps};
pub use style::SHELL_CSS;
pub use view::{Shell, ShellProps};

/// The height of the macOS window buttons over a window without a title bar; 0 elsewhere,
/// where the window keeps its title bar.
#[must_use]
pub const fn title_bar_inset() -> f64 {
    if cfg!(target_os = "macos") { 28.0 } else { 0.0 }
}
