// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The services between the interface and the domain.
//!
//! The interface calls these services and never a domain crate directly; they turn domain errors
//! into messages for people. No zgui here: the services are tested without a window.
//!
//! - [`agents`]: the agents, their state and their logs, for the Agents and Logs panels.
//! - [`application`]: the application put together: the configuration in use and the agent
//!   manager that follows it, stopped on quit.
//! - [`config`]: the configuration in use — loaded, watched, edited, switched — and
//!   `config:changed`.
//! - [`conversation`]: what the conversation view calls (send, stop, the earlier messages) and
//!   the channel events it shows.
//! - [`errors`]: which known failure an error is, for the messages that say what to do.
//! - [`links`]: where a link of an answer leads, and opening a site in the system browser.
//!
//! Go reference: `internal/app`.

pub mod agents;
pub mod application;
pub mod config;
pub mod conversation;
pub mod errors;
pub mod links;

/// The event bus, for the interface: it drains an [`events::EventReceiver`] without depending on
/// a domain crate directly (ADR 0007, decision 5).
///
/// ```
/// use sidekicks_app::events::{channel, CoreEvent};
///
/// let (_emitter, receiver) = channel::<CoreEvent>();
/// assert_eq!(receiver.backlog(), 0);
/// ```
pub use sidekicks_events as events;
