// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`ConversationState`]: the interface's copy of a channel, kept up to date by the events.

use std::collections::HashMap;

use sidekicks_app::conversation::{
    ChannelEvent, Message, Permission, PermissionResolved, Role, TurnChanged, Usage,
};
use zgui::prelude::*;
use zgui::reactive::{LocalStorage, StoredValue};

use super::model::{STUCK_AFTER, trailing_failures};
use super::permission_model::AskedPermission;

/// The messages of one channel, its permission requests and its turn state, as signals.
///
/// Each message has a signal of its own, so a fragment of an answer wakes that message only;
/// the list of ids changes only when a message is added. [`ConversationState::apply`] takes a
/// batch of events (one per frame, from [`drain_events`](crate::bridge::drain_events)) and
/// writes each signal at most once per merged event.
#[derive(Clone, Copy)]
pub struct ConversationState {
    channel: StoredValue<String>,
    ids: RwSignal<Vec<String>>,
    messages: StoredValue<HashMap<String, RwSignal<Message>>, LocalStorage>,
    turn: RwSignal<TurnChanged>,
    usage: RwSignal<HashMap<String, Usage>>,
    permissions: RwSignal<Vec<AskedPermission>>,
    revision: RwSignal<u64>,
}

impl ConversationState {
    /// An empty conversation of `channel`, owned by the current scope.
    #[must_use]
    pub fn new(channel: &str) -> Self {
        Self {
            channel: StoredValue::new(channel.to_owned()),
            ids: RwSignal::new(Vec::new()),
            messages: StoredValue::new_local(HashMap::new()),
            turn: RwSignal::new(TurnChanged::idle(channel)),
            usage: RwSignal::new(HashMap::new()),
            permissions: RwSignal::new(Vec::new()),
            revision: RwSignal::new(0),
        }
    }

    /// Takes in a batch of events; those of other channels are ignored.
    pub fn apply(&self, batch: Vec<ChannelEvent>) {
        let channel = self.channel.get_value();
        let mut changed = false;
        for event in batch {
            changed |= match event {
                ChannelEvent::MessageUpdated(message) if message.channel == channel => {
                    self.put(message);
                    true
                }
                ChannelEvent::MessageDelta(delta) if delta.channel == channel => {
                    match self.find(&delta.message) {
                        Some(message) => {
                            message.update(|message| {
                                message.apply_delta(&delta);
                            });
                            true
                        }
                        None => false,
                    }
                }
                ChannelEvent::TurnChanged(turn) if turn.channel == channel => {
                    self.turn.set(turn);
                    true
                }
                ChannelEvent::UsageChanged(changed) if changed.channel == channel => {
                    // The gauge follows it; the list of messages does not move.
                    self.usage.update(|usage| {
                        usage.insert(changed.agent, changed.usage);
                    });
                    false
                }
                ChannelEvent::PermissionRequested(permission) if permission.channel == channel => {
                    self.add_waiting(vec![permission]);
                    true
                }
                ChannelEvent::PermissionResolved(resolved) if resolved.channel == channel => {
                    self.resolve(resolved);
                    true
                }
                // Other channels are not this one.
                _ => false,
            };
        }
        if changed {
            self.revision.update(|revision| *revision += 1);
        }
    }

    /// The ids of the messages, in order (tracked).
    #[must_use]
    pub fn ids(&self) -> Vec<String> {
        self.ids.get()
    }

    /// Whether the conversation has no message yet (tracked).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ids.with(Vec::is_empty)
    }

    /// The message `id`; an empty one when it is not known.
    #[must_use]
    pub fn message(&self, id: &str) -> RwSignal<Message> {
        self.find(id).unwrap_or_else(|| {
            RwSignal::new(Message::new(id, self.channel.get_value(), Role::System, ""))
        })
    }

    /// The turn state (tracked).
    #[must_use]
    pub fn turn(&self) -> TurnChanged {
        self.turn.get()
    }

    /// The context window use `agent` reported last in this channel, if any (tracked).
    #[must_use]
    pub fn usage(&self, agent: &str) -> Option<Usage> {
        self.usage.with(|usage| usage.get(agent).copied())
    }

    /// Adds permission requests waiting for the person: those of a view opened while they wait,
    /// or one just asked. A request already known is left as it is.
    pub fn add_waiting(&self, waiting: Vec<Permission>) {
        self.permissions.update(|asked| {
            for permission in waiting {
                if asked
                    .iter()
                    .all(|known| known.permission.id != permission.id)
                {
                    asked.push(AskedPermission {
                        permission,
                        outcome: None,
                    });
                }
            }
        });
    }

    /// The ids of the permission requests shown under the message `message`, or, for `None`,
    /// of those under no message shown (none given, or one this view does not hold), in the
    /// order they were asked (tracked).
    #[must_use]
    pub fn permission_ids(&self, message: Option<&str>) -> Vec<String> {
        let shown = |id: &str| self.ids.with(|ids| ids.iter().any(|known| known == id));
        self.permissions.with(|asked| {
            asked
                .iter()
                .filter(
                    |known| match (message, known.permission.message.as_deref()) {
                        (Some(message), under) => under == Some(message),
                        (None, under) => under.is_none_or(|under| !shown(under)),
                    },
                )
                .map(|known| known.permission.id.clone())
                .collect()
        })
    }

    /// The permission request `id` and how it ended, if it is known (tracked).
    #[must_use]
    pub fn permission(&self, id: &str) -> Option<AskedPermission> {
        self.permissions.with(|asked| {
            asked
                .iter()
                .find(|known| known.permission.id == id)
                .cloned()
        })
    }

    /// Subscribes the calling closure to every batch that changed anything: what the list
    /// follows to keep to the bottom.
    pub fn track_changes(&self) {
        self.revision.track();
    }

    /// The agent going in circles, and how many of its tool calls failed in a row, while the
    /// last answer streams with at least [`STUCK_AFTER`] failures at its end (tracked).
    #[must_use]
    pub fn stuck(&self) -> Option<(String, usize)> {
        if !self.turn.with(|turn| turn.busy) {
            return None;
        }
        let last = self.ids.with(|ids| ids.last().cloned())?;
        self.find(&last)?.with(|message| {
            let failures = trailing_failures(&message.parts);
            (message.role == Role::Agent && !message.done && failures >= STUCK_AFTER)
                .then(|| (message.agent.clone(), failures))
        })
    }

    fn resolve(&self, resolved: PermissionResolved) {
        self.permissions.update(|asked| {
            if let Some(known) = asked
                .iter_mut()
                .find(|known| known.permission.id == resolved.id)
            {
                known.outcome = Some(resolved.outcome);
            }
        });
    }

    fn find(&self, id: &str) -> Option<RwSignal<Message>> {
        self.messages
            .with_value(|messages| messages.get(id).copied())
    }

    fn put(&self, message: Message) {
        if let Some(known) = self.find(&message.id) {
            known.set(message);
            return;
        }
        let id = message.id.clone();
        let signal = RwSignal::new(message);
        self.messages.update_value(|messages| {
            messages.insert(id.clone(), signal);
        });
        self.ids.update(|ids| ids.push(id));
    }
}
