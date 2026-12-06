// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Channels: routing, sessions, unseen context and the prompt queue.
//!
//! A message goes to the agent named by `/agent:cmd`, else to the agents it mentions, else to the
//! last agent that spoke.
//!
//! So far it holds the message model ([`Message`], [`Part`]) and the events that carry it
//! ([`ChannelEvent`]: `message:updated`, `message:delta`, `usage:changed`), built from what an
//! agent streams ([`sidekicks_acp::Update`]):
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

pub use event::{Change, ChannelEvent, MessageDelta, UsageChanged};
pub use message::{Message, Part, PartKind, Role};
