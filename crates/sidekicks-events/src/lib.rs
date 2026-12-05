// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The event bus between the domain and the interface.
//!
//! Domain crates report what happened (an agent changed state, a terminal printed something, the
//! configuration was reloaded) through an [`Emitter`]; they never hold a handle on the interface
//! and never import zgui. The application plugs in a [`ChannelEmitter`], whose [`EventReceiver`]
//! the interface drains once per wake with [`EventReceiver::next_batch`]: everything queued comes
//! out at once, with adjacent events merged by [`Coalesce`], so a burst of chunks becomes one
//! signal write (ADR 0006). Tests plug in a [`Recorder`].
//!
//! The bus is generic over the event type. This crate defines the [catalogue of names](EventName)
//! and the events that carry plain data ([`CoreEvent`]); the events that carry the types of
//! another crate (messages, permissions, forms…) are defined in that crate and wrapped, next to
//! [`CoreEvent`], in the application's own event type.
//!
//! ```
//! use sidekicks_events::{channel, AgentState, AgentStatus, CoreEvent, Emitter};
//!
//! let (emitter, receiver) = channel::<CoreEvent>();
//! emitter.emit(CoreEvent::AgentState(AgentState::new("alice", AgentStatus::Starting)));
//! emitter.emit(CoreEvent::AgentState(AgentState::new("alice", AgentStatus::Ready)));
//!
//! // On the interface side, once per wake: both states of alice come out as the last one.
//! let batch = futures::executor::block_on(receiver.next_batch()).unwrap();
//! assert_eq!(batch, [CoreEvent::AgentState(AgentState::new("alice", AgentStatus::Ready))]);
//! ```
//!
//! Go reference: `internal/events`. Depends on no other crate of the workspace.

mod bus;
mod catalogue;
mod coalesce;
mod core;
mod emitter;
mod recorder;

pub use bus::{ChannelEmitter, EventReceiver, channel};
pub use catalogue::{EventName, Named};
pub use coalesce::{Coalesce, coalesce};
pub use core::{
    AgentLog, AgentProgress, AgentState, AgentStatus, ConfigChanged, CoreEvent, StartStep,
    TerminalExit, TerminalOutput, WorkspaceChanged,
};
pub use emitter::{Discard, Emitter, Mapped};
pub use recorder::Recorder;
