// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Permission requests waiting for the person ([`Permissions`]), and what the interface is told
//! about them (`permission:requested`, `permission:resolved`).
//!
//! ADR 0001 fact 4 and ADR 0008 decisions 3 and 6: the options are chosen by kind and shown
//! "never" before "reject once"; Stop answers the pending requests "cancelled"; an agent refused
//! [`PROPOSE_STOP_AFTER`] times in a turn is offered to be stopped, because a small model loops on
//! a refused call.
//!
//! Go reference: `internal/channels/turns.go` (`RequestPermission`, `AnswerPermission`,
//! `resolve`) and `internal/channels/channels.go` (`Permission`).

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use futures::channel::oneshot;
use sidekicks_acp::{
    PendingAnswer, PermissionAnswer, PermissionKind, PermissionOption, PermissionRequest,
};
use sidekicks_events::Emitter;

use crate::event::ChannelEvent;
use crate::message::{Message, Part};

/// Refusals in one turn after which the interface offers to stop the agent: the next request of
/// that agent has [`Permission::propose_stop`] set.
pub const PROPOSE_STOP_AFTER: u32 = 2;

/// A permission request waiting for the person (`permission:requested`).
///
/// Its request lists the options in the order to show them ([`PermissionRequest::ordered_options`]:
/// "never" before "reject once") and is completed with what the channel already knew of the
/// tool call when the agent only named it.
///
/// ```
/// use sidekicks_acp::{PermissionRequest, SessionId};
/// use sidekicks_channels::{Permission, PROPOSE_STOP_AFTER};
///
/// let permission = Permission {
///     id: "p-1".into(),
///     channel: "general".into(),
///     agent: "alice".into(),
///     message: None,
///     request: PermissionRequest::new(SessionId("s1".into()), "t1"),
///     rejections: PROPOSE_STOP_AFTER,
/// };
/// assert!(permission.propose_stop());
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Permission {
    /// Its id (`p-1`, `p-2`…), to answer it with [`Permissions::answer`].
    pub id: String,
    /// The channel whose turn asks.
    pub channel: String,
    /// The agent that asks.
    pub agent: String,
    /// The id of the answer being written when it asked, under which the card goes.
    pub message: Option<String>,
    /// What the agent asks, options in the order to show them.
    pub request: PermissionRequest,
    /// The refusals the person already gave this agent in this turn.
    pub rejections: u32,
}

impl Permission {
    /// Whether the interface should offer to stop the agent: it was refused
    /// [`PROPOSE_STOP_AFTER`] times or more in this turn and asks again.
    #[must_use]
    pub fn propose_stop(&self) -> bool {
        self.rejections >= PROPOSE_STOP_AFTER
    }

    /// The option a plain "Reject" chooses: "never in this session" when offered, else "reject
    /// once" ([`PermissionRequest::reject_option`]).
    #[must_use]
    pub fn reject_option(&self) -> Option<&PermissionOption> {
        self.request.reject_option()
    }
}

/// How a permission request ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The person chose an option.
    Selected {
        /// The option's id.
        option: String,
        /// What it does.
        kind: PermissionKind,
    },
    /// Nobody answered: the turn was stopped, or the agent stopped waiting.
    Cancelled,
}

/// A permission request was answered or cancelled (`permission:resolved`).
///
/// ```
/// use sidekicks_channels::{Outcome, PermissionResolved};
///
/// let resolved = PermissionResolved {
///     id: "p-1".into(),
///     channel: "general".into(),
///     agent: "alice".into(),
///     outcome: Outcome::Cancelled,
///     rejections: 0,
/// };
/// assert_eq!(resolved.outcome, Outcome::Cancelled);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PermissionResolved {
    /// The request's id.
    pub id: String,
    /// Its channel.
    pub channel: String,
    /// The agent that asked.
    pub agent: String,
    /// How it ended.
    pub outcome: Outcome,
    /// The refusals given to this agent in this turn, this one included.
    pub rejections: u32,
}

/// Why an answer was not taken. Its `Display` is a message in English for a person.
///
/// ```
/// use sidekicks_channels::PermissionError;
///
/// let error = PermissionError::NotPending { id: "p-1".into() };
/// assert_eq!(error.to_string(), "the permission request p-1 no longer waits for an answer");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PermissionError {
    /// The request was already answered or cancelled, or never existed.
    NotPending {
        /// The request's id.
        id: String,
    },
    /// The request does not offer this option.
    UnknownOption {
        /// The request's id.
        id: String,
        /// The option given.
        option: String,
    },
}

impl fmt::Display for PermissionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PermissionError::NotPending { id } => write!(
                formatter,
                "the permission request {id} no longer waits for an answer"
            ),
            PermissionError::UnknownOption { id, option } => write!(
                formatter,
                "the permission request {id} has no option {option}"
            ),
        }
    }
}

impl std::error::Error for PermissionError {}

/// The permission requests of every channel waiting for the person.
///
/// The session handler of a channel passes each request of its agent to
/// [`Permissions::request`] and gives the returned future back to the connection; the
/// interface answers with [`Permissions::answer`]; Stop calls [`Permissions::cancel`] (with
/// `session/cancel`, which answers the agent itself). Each request is answered once: a second
/// answer, or an answer after Stop, is refused. A future dropped before its answer (the
/// connection gave up on it) resolves the request "cancelled".
///
/// Cloning it is cheap: every clone holds the same requests.
///
/// ```
/// use std::sync::Arc;
/// use futures::executor::block_on;
/// use sidekicks_acp::{PermissionAnswer, PermissionKind, PermissionOption, PermissionRequest, SessionId};
/// use sidekicks_channels::{ChannelEvent, Permissions};
/// use sidekicks_events::Recorder;
///
/// let events = Arc::new(Recorder::<ChannelEvent>::new());
/// let permissions = Permissions::new(events.clone());
/// let request = PermissionRequest {
///     title: "bash: ls".into(),
///     options: vec![PermissionOption { id: "allow".into(), name: "Allow".into(), kind: PermissionKind::AllowOnce }],
///     ..PermissionRequest::new(SessionId("s1".into()), "t1")
/// };
/// let answer = permissions.request("general", "alice", None, request);
/// let id = permissions.pending("general")[0].id.clone();
/// permissions.answer(&id, "allow")?;
/// assert_eq!(block_on(answer), PermissionAnswer::Selected("allow".into()));
/// assert!(permissions.answer(&id, "allow").is_err()); // answered once
/// assert_eq!(events.len(), 2); // requested, resolved
/// # Ok::<(), sidekicks_channels::PermissionError>(())
/// ```
#[derive(Clone)]
pub struct Permissions {
    inner: Arc<Inner>,
}

struct Inner {
    state: Mutex<State>,
    emitter: Arc<dyn Emitter<ChannelEvent>>,
}

#[derive(Default)]
struct State {
    /// The last id given.
    sequence: u64,
    /// The requests waiting, oldest first.
    pending: Vec<Pending>,
    /// The refusals of the running turn, by (channel, agent).
    rejections: HashMap<(String, String), u32>,
}

struct Pending {
    permission: Permission,
    answer: oneshot::Sender<PermissionAnswer>,
}

impl Permissions {
    /// No request yet; events go to `emitter`.
    pub fn new(emitter: Arc<dyn Emitter<ChannelEvent>>) -> Self {
        Self {
            inner: Arc::new(Inner {
                state: Mutex::default(),
                emitter,
            }),
        }
    }

    /// Records the request `agent` makes in its turn of `channel`, emits
    /// `permission:requested`, and returns the future the connection waits on.
    ///
    /// `answer` is the message the agent is writing: the card goes under it, and a request that
    /// only names its tool call gets the title, kind and input the message holds for that call.
    pub fn request(
        &self,
        channel: &str,
        agent: &str,
        answer: Option<&Message>,
        mut request: PermissionRequest,
    ) -> PendingAnswer {
        if let Some(known) = answer.and_then(|message| tool_call(message, &request.tool_call)) {
            if request.title.is_empty() {
                request.title.clone_from(&known.title);
            }
            request.kind.get_or_insert(known.kind);
            if request.input.is_none() {
                request.input.clone_from(&known.input);
            }
        }
        request.options.sort_by_key(|option| option.kind.rank());
        let (sender, receiver) = oneshot::channel();
        let id = {
            let mut state = self.inner.lock();
            state.sequence += 1;
            let permission = Permission {
                id: format!("p-{}", state.sequence),
                channel: channel.to_owned(),
                agent: agent.to_owned(),
                message: answer.map(|message| message.id.clone()),
                request,
                rejections: state.rejections_of(channel, agent),
            };
            let id = permission.id.clone();
            self.inner
                .emitter
                .emit(ChannelEvent::PermissionRequested(permission.clone()));
            state.pending.push(Pending {
                permission,
                answer: sender,
            });
            id
        };
        let forget = Forget {
            inner: Arc::downgrade(&self.inner),
            id,
        };
        Box::pin(async move {
            let answer = receiver.await.unwrap_or(PermissionAnswer::Cancelled);
            drop(forget);
            answer
        })
    }

    /// The person chose `option` for the request `id`. A refusal counts towards
    /// [`PROPOSE_STOP_AFTER`] for that agent in that turn.
    ///
    /// # Errors
    ///
    /// [`PermissionError::NotPending`] when the request was already answered or cancelled,
    /// [`PermissionError::UnknownOption`] when it does not offer `option`.
    pub fn answer(&self, id: &str, option: &str) -> Result<(), PermissionError> {
        let mut state = self.inner.lock();
        let pending = state
            .find(id)
            .ok_or_else(|| PermissionError::NotPending { id: id.to_owned() })?;
        let kind = pending
            .permission
            .request
            .options
            .iter()
            .find(|offered| offered.id == option)
            .map(|offered| offered.kind)
            .ok_or_else(|| PermissionError::UnknownOption {
                id: id.to_owned(),
                option: option.to_owned(),
            })?;
        let outcome = Outcome::Selected {
            option: option.to_owned(),
            kind,
        };
        self.inner.resolve(&mut state, id, outcome);
        Ok(())
    }

    /// Stop: answers "cancelled" every request of `channel` (only those of `agent`, when given).
    pub fn cancel(&self, channel: &str, agent: Option<&str>) {
        let mut state = self.inner.lock();
        let ids: Vec<String> = state
            .pending
            .iter()
            .map(|pending| &pending.permission)
            .filter(|permission| {
                permission.channel == channel && agent.is_none_or(|agent| permission.agent == agent)
            })
            .map(|permission| permission.id.clone())
            .collect();
        for id in &ids {
            self.inner.resolve(&mut state, id, Outcome::Cancelled);
        }
    }

    /// A new turn of `agent` in `channel` begins: its refusals count from zero again.
    pub fn begin_turn(&self, channel: &str, agent: &str) {
        self.inner
            .lock()
            .rejections
            .remove(&(channel.to_owned(), agent.to_owned()));
    }

    /// The requests of `channel` waiting for an answer, oldest first, for a view opened while
    /// they wait.
    #[must_use]
    pub fn pending(&self, channel: &str) -> Vec<Permission> {
        self.inner
            .lock()
            .pending
            .iter()
            .filter(|pending| pending.permission.channel == channel)
            .map(|pending| pending.permission.clone())
            .collect()
    }

    /// The refusals given to `agent` in its running turn of `channel`.
    #[must_use]
    pub fn rejections(&self, channel: &str, agent: &str) -> u32 {
        self.inner.lock().rejections_of(channel, agent)
    }
}

impl Inner {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Answers the pending request `id` with `outcome` and emits `permission:resolved`. The
    /// event is emitted under the lock, so the events of a request keep their order.
    fn resolve(&self, state: &mut State, id: &str, outcome: Outcome) {
        let Some(index) = state
            .pending
            .iter()
            .position(|pending| pending.permission.id == id)
        else {
            return;
        };
        let Pending { permission, answer } = state.pending.remove(index);
        let rejections = state.count(&permission, &outcome);
        // The connection may have stopped waiting: nobody to tell then.
        let _ = answer.send(match &outcome {
            Outcome::Selected { option, .. } => PermissionAnswer::Selected(option.clone()),
            Outcome::Cancelled => PermissionAnswer::Cancelled,
        });
        self.emitter
            .emit(ChannelEvent::PermissionResolved(PermissionResolved {
                id: permission.id,
                channel: permission.channel,
                agent: permission.agent,
                outcome,
                rejections,
            }));
    }
}

impl State {
    fn find(&self, id: &str) -> Option<&Pending> {
        self.pending
            .iter()
            .find(|pending| pending.permission.id == id)
    }

    fn rejections_of(&self, channel: &str, agent: &str) -> u32 {
        self.rejections
            .get(&(channel.to_owned(), agent.to_owned()))
            .copied()
            .unwrap_or_default()
    }

    /// Counts `outcome` when it is a refusal; returns the refusals of the turn.
    fn count(&mut self, permission: &Permission, outcome: &Outcome) -> u32 {
        let key = (permission.channel.clone(), permission.agent.clone());
        let refused = matches!(outcome, Outcome::Selected { kind, .. } if kind.is_reject());
        let count = self.rejections.entry(key).or_default();
        if refused {
            *count += 1;
        }
        *count
    }
}

/// Resolves its request "cancelled" when the future waiting for it is dropped unanswered.
struct Forget {
    inner: Weak<Inner>,
    id: String,
}

impl Drop for Forget {
    fn drop(&mut self) {
        if let Some(inner) = self.inner.upgrade() {
            let mut state = inner.lock();
            inner.resolve(&mut state, &self.id, Outcome::Cancelled);
        }
    }
}

/// The tool call `id` as `message` holds it.
fn tool_call<'a>(message: &'a Message, id: &str) -> Option<&'a sidekicks_acp::ToolCall> {
    message.parts.iter().find_map(|part| match part {
        Part::Tool(call) if call.id == id => Some(call),
        _ => None,
    })
}
