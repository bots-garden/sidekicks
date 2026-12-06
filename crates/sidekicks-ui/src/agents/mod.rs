// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The agents in the interface: their state for every view ([`Agents`], fed by the event bus),
//! the status line, the Agents panel and the Logs panel.
//!
//! The application provides the agents once, above the shell, and drains the bus into them:
//!
//! ```no_run
//! # fn wire(service: std::sync::Arc<dyn sidekicks_app::agents::AgentService>,
//! #         receiver: sidekicks_app::events::EventReceiver<sidekicks_app::events::CoreEvent>) {
//! use sidekicks_ui::agents::Agents;
//! use sidekicks_ui::bridge::drain_events;
//!
//! let agents = Agents::new(service).provide();
//! drain_events(receiver, move |batch| agents.apply(&batch));
//! # }
//! ```
//!
//! Go reference: `frontend/src/lib/layout/StatusBar.svelte`, `lib/panels/LogsPanel.svelte`,
//! `lib/panels/AgentsPanel.svelte`, `lib/agent/AgentAvatar.svelte`, `lib/avatar.ts`, `lib/logos.ts`.

mod avatar;
mod avatar_view;
mod logos;
mod logs;
mod panel;
mod row;
mod state;
mod status;
mod style;

pub use avatar::{AVATAR_COLOURS, Avatar};
pub use logos::{LOGOS, Logo, logo};
pub use logs::{LogsPanel, LogsPanelProps};
pub use panel::{AgentsPanel, AgentsPanelProps};
pub use state::{Agents, LOG_LINES, LogLine, ShownLog, use_agents};
pub use status::status_line;
