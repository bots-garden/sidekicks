// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! What the manager hands out: a [`Lease`] on a running agent, a [`Turn`] in progress on it, and
//! a [`LogWatch`] on its log. Each gives its part back when dropped.

use std::ops::Deref;
use std::sync::Arc;

use sidekicks_acp::{AgentError, SessionId};

use crate::shared::Shared;

/// What a lease calls with (agent, generation, reason) when its user learns that the agent's
/// process is gone: the manager's crash handling.
pub(crate) type OnExit = Arc<dyn Fn(&str, u64, String) + Send + Sync>;

/// A running agent, borrowed by a conversation: the agent is `busy` while at least one lease
/// is held, and `ready` again once the last one is dropped.
///
/// It dereferences to the process (with [`AcpLauncher`](crate::AcpLauncher): the
/// [`Connection`](sidekicks_acp::Connection)) to create sessions and send prompts.
pub struct Lease<P> {
    shared: Arc<Shared<P>>,
    name: String,
    generation: u64,
    process: Arc<P>,
    on_exit: OnExit,
}

impl<P> Lease<P> {
    pub(crate) fn new(
        shared: Arc<Shared<P>>,
        name: &str,
        generation: u64,
        process: Arc<P>,
        on_exit: OnExit,
    ) -> Self {
        Self {
            shared,
            name: name.to_owned(),
            generation,
            process,
            on_exit,
        }
    }

    /// The agent's name.
    #[must_use]
    pub fn agent(&self) -> &str {
        &self.name
    }

    /// Tells the manager what a request to the agent ended with. When `error` says the agent
    /// stopped ([`AgentError::Exited`]), the agent goes to the `error` state with that reason,
    /// its `afterStop` runs and `agent:state` is emitted at once, rather than the agent showing
    /// `ready` until someone talks to it. Any other error is the agent's own answer and changes
    /// nothing. Reporting a process the manager already stopped, or already saw crash, does
    /// nothing more.
    ///
    /// ```no_run
    /// # async fn turn(lease: sidekicks_agents::Lease<sidekicks_acp::Connection>, session: sidekicks_acp::SessionId) {
    /// if let Err(error) = lease.prompt(&session, "Hello").await {
    ///     lease.report(&error); // `error` state at once when the agent stopped
    /// }
    /// # }
    /// ```
    pub fn report(&self, error: &AgentError) {
        if matches!(error, AgentError::Exited { .. }) {
            (self.on_exit)(&self.name, self.generation, error.to_string());
        }
    }

    /// Declares a turn in progress in `session` until the returned guard is dropped, so the
    /// shutdown can cancel it (`session/cancel`) before it stops the agent (ADR 0006).
    #[must_use = "the turn is tracked only while the guard lives"]
    pub fn turn(&self, session: SessionId) -> Turn<P> {
        let id = self
            .shared
            .lock()
            .begin_turn(&self.name, self.generation, session);
        Turn {
            shared: self.shared.clone(),
            name: self.name.clone(),
            id,
        }
    }
}

impl<P> Deref for Lease<P> {
    type Target = P;

    fn deref(&self) -> &P {
        &self.process
    }
}

impl<P> Drop for Lease<P> {
    fn drop(&mut self) {
        self.shared.release(&self.name, self.generation);
    }
}

/// A turn in progress, tracked until dropped. See [`Lease::turn`].
pub struct Turn<P> {
    shared: Arc<Shared<P>>,
    name: String,
    id: u64,
}

impl<P> Drop for Turn<P> {
    fn drop(&mut self) {
        self.shared.lock().end_turn(&self.name, self.id);
    }
}

/// Someone (a log panel) watches an agent's log: while at least one watch of the agent is held,
/// each new line is emitted as `agent:log`; nobody watching, lines are only kept (the last 200).
pub struct LogWatch<P> {
    shared: Arc<Shared<P>>,
    name: String,
    lines: Vec<String>,
}

impl<P> LogWatch<P> {
    pub(crate) fn new(shared: Arc<Shared<P>>, name: &str, lines: Vec<String>) -> Self {
        Self {
            shared,
            name: name.to_owned(),
            lines,
        }
    }

    /// The lines kept when the watch began, oldest first; the next ones arrive as `agent:log`.
    #[must_use]
    pub fn backlog(&self) -> &[String] {
        &self.lines
    }
}

impl<P> Drop for LogWatch<P> {
    fn drop(&mut self) {
        if let Ok(slot) = self.shared.lock().slot_mut(&self.name) {
            slot.unwatch();
        }
    }
}
