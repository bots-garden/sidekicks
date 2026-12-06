// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! What the conversation view asks of the domain, and what it is told back.
//!
//! The view calls a [`Conversations`] service (send, stop, the person's earlier messages) and
//! learns everything else from the [`ChannelEvent`]s of the bus: messages added and finished,
//! fragments of the answers being written, the turn state of the channel (ADR 0008, decisions
//! 3 and 5).
//!
//! Until the channels and their routing exist (#68, v0.3.0), the one implementation is
//! [`ScriptedConversations`]: one agent per channel, one turn at a time, the other messages
//! queued and dropped by Stop, exactly as ADR 0008 says, with the answer written by whoever
//! holds the [`Turn`] — a test, or the demonstration agent of [`demo`].
//!
//! A turn may ask the person a permission ([`Turn::ask`]): the request is announced as
//! `permission:requested`, answered once with [`Conversations::answer_permission`] (or cancelled
//! by Stop), and the end is announced as `permission:resolved`.
//!
//! ```
//! use std::sync::{Arc, Mutex};
//! use sidekicks_app::conversation::{ChannelEvent, Conversations, ScriptedConversations, Turn};
//! use sidekicks_app::conversation::{StopReason, Update};
//! use sidekicks_app::events::Recorder;
//!
//! let events = Arc::new(Recorder::<ChannelEvent>::new());
//! let turns = Arc::new(Mutex::new(Vec::<Turn>::new()));
//! let started = turns.clone();
//! let service = ScriptedConversations::new("alice", events.clone(), move |turn| {
//!     started.lock().unwrap().push(turn);
//! });
//!
//! service.send("general", "Hello");
//! let turn = turns.lock().unwrap().pop().unwrap();
//! assert_eq!(turn.prompt(), "Hello");
//! assert!(turn.update(&Update::Message("Hi!".into())));
//! turn.finish(StopReason::EndTurn);
//! assert_eq!(service.prompts("general"), ["Hello"]);
//! ```

pub mod demo;
mod scripted;

pub use scripted::{ScriptedConversations, Turn};
pub use sidekicks_acp::{
    Diff, DiffLine, LineChange, PendingAnswer, PermissionAnswer, PermissionKind, PermissionOption,
    PermissionRequest, PlanEntry, PlanPriority, PlanStatus, SessionId, StopReason, ToolCall,
    ToolCallUpdate, ToolKind, ToolStatus, Update, Usage,
};
pub use sidekicks_channels::{
    Change, ChannelEvent, Message, MessageDelta, Outcome, PROPOSE_STOP_AFTER, Part, PartKind,
    Permission, PermissionError, PermissionResolved, Role, TurnChanged, UsageChanged,
};

/// The conversation services the interface calls. They never wait for an agent: what happens
/// next arrives as [`ChannelEvent`]s.
pub trait Conversations {
    /// Sends `text` in `channel`: the agent answers now, or after the turn being written, the
    /// message waiting in the queue meanwhile.
    fn send(&self, channel: &str, text: &str);

    /// Stops the turn of `channel` and drops its queue; the dropped messages are marked not sent.
    fn stop(&self, channel: &str);

    /// The messages the person sent in `channel`, oldest first, without consecutive repeats:
    /// what ↑ brings back in the message box.
    fn prompts(&self, channel: &str) -> Vec<String>;

    /// Gives the person's choice, the option `option`, to the permission request `id`; what
    /// follows arrives as `permission:resolved`.
    ///
    /// # Errors
    ///
    /// [`PermissionError::NotPending`] when the request was already answered or cancelled (a
    /// request is answered once), [`PermissionError::UnknownOption`] when it does not offer
    /// `option`.
    fn answer_permission(&self, id: &str, option: &str) -> Result<(), PermissionError>;

    /// The permission requests of `channel` still waiting for an answer, oldest first: what a
    /// view opened while they wait shows.
    fn permissions(&self, channel: &str) -> Vec<Permission>;
}
