// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Channels: routing, sessions, unseen context and the prompt queue.
//!
//! A message goes to the agent named by `/agent:cmd`, else to the agents it mentions, else to the
//! last agent that spoke.
//!
//! So far it holds the message model ([`Message`], [`Part`]), the permission requests waiting
//! for the person ([`Permissions`]) and the events that carry them ([`ChannelEvent`]:
//! `message:updated`, `message:delta`, `turn:changed`, `usage:changed`, `permission:requested`,
//! `permission:resolved`). Messages are built from what an agent streams
//! ([`sidekicks_acp::Update`]):
//!
//! ```
//! use sidekicks_acp::Update;
//! use sidekicks_channels::{ChannelEvent, Message, Role};
//! use sidekicks_events::{coalesce, EventName, Named};
//!
//! let mut answer = Message::new("m1", "general", Role::Agent, "alice");
//! let events: Vec<_> = ["Hello ", "world"]
//!     .into_iter()
//!     .filter_map(|text| answer.apply(&Update::Message(text.into())))
//!     .map(ChannelEvent::MessageDelta)
//!     .collect();
//! let merged = coalesce(events);
//! assert_eq!(merged.len(), 1);
//! assert_eq!(merged[0].name(), EventName::MessageDelta);
//! ```
//!
//! Go reference: `internal/channels`.

mod event;
mod message;
mod permission;

pub use event::{Change, ChannelEvent, MessageDelta, TurnChanged, UsageChanged};
pub use message::{Message, Part, PartKind, Role};
pub use permission::{
    Outcome, PROPOSE_STOP_AFTER, Permission, PermissionError, PermissionResolved, Permissions,
};
