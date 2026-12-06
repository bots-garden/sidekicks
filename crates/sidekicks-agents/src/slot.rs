// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! One agent of the manager: its definition, its state, its process, its users and its log.

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::SystemTime;

use sidekicks_acp::SessionId;
use sidekicks_config::{Agent, RuntimeKind};
use sidekicks_events::{
    AgentLog, AgentProgress, AgentState, AgentStatus, CoreEvent, Emitter, StartStep,
};
use tokio::time::Instant;

use crate::options::LOG_LINES;

/// An agent as the interface lists it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentView {
    /// Its name.
    pub name: String,
    /// Its state.
    pub status: AgentStatus,
    /// Why it is in the error state; `None` otherwise.
    pub error: Option<String>,
    /// Where it runs; only `sbx` is started.
    pub runtime: RuntimeKind,
}

/// A process that left the manager (stopped, evicted, crashed): what is needed to end it and to
/// run its `afterStop`.
pub(crate) struct Retired<P> {
    pub(crate) name: String,
    pub(crate) definition: Box<Agent>,
    pub(crate) process: Arc<P>,
}

pub(crate) type Emit<'a> = &'a dyn Emitter<CoreEvent>;

pub(crate) struct Slot<P> {
    pub(crate) definition: Agent,
    pub(crate) status: AgentStatus,
    pub(crate) error: Option<String>,
    /// `Some` for an unsupported runtime: the message of its error state, forever.
    pub(crate) unsupported: Option<String>,
    pub(crate) process: Option<Arc<P>>,
    pub(crate) users: usize,
    pub(crate) last_used: Instant,
    /// Changes at each start and each end of a process, so a late release, turn or crash report
    /// of an older process does nothing.
    pub(crate) generation: u64,
    pub(crate) stop_requested: bool,
    pub(crate) since: SystemTime,
    pub(crate) turns: Vec<(u64, SessionId)>,
    log: VecDeque<String>,
    watchers: usize,
}

impl<P> Slot<P> {
    pub(crate) fn new(definition: Agent, unsupported: Option<String>, now: Instant) -> Self {
        let (status, error) = match &unsupported {
            Some(message) => (AgentStatus::Error, Some(message.clone())),
            None => (AgentStatus::Stopped, None),
        };
        Self {
            definition,
            status,
            error,
            unsupported,
            process: None,
            users: 0,
            last_used: now,
            generation: 0,
            stop_requested: false,
            since: SystemTime::now(),
            turns: Vec::new(),
            log: VecDeque::new(),
            watchers: 0,
        }
    }

    /// Takes a new definition from the configuration, used from the next start. A running
    /// agent keeps its process; a stopped one moves to (or out of) the error state of an
    /// unsupported runtime.
    pub(crate) fn redefine(&mut self, definition: Agent, unsupported: Option<String>, emit: Emit) {
        self.definition = definition;
        if self.unsupported == unsupported {
            return;
        }
        self.unsupported = unsupported;
        if self.process.is_some() || self.status == AgentStatus::Starting {
            return;
        }
        match &self.unsupported {
            Some(message) => self.set_status(AgentStatus::Error, Some(message.clone()), emit),
            None => self.set_status(AgentStatus::Stopped, None, emit),
        }
    }

    pub(crate) fn name(&self) -> &str {
        &self.definition.name
    }

    pub(crate) fn is_running(&self) -> bool {
        matches!(
            self.status,
            AgentStatus::Starting | AgentStatus::Ready | AgentStatus::Busy
        )
    }

    pub(crate) fn is_idle(&self) -> bool {
        self.status == AgentStatus::Ready && self.users == 0
    }

    pub(crate) fn view(&self) -> AgentView {
        AgentView {
            name: self.definition.name.clone(),
            status: self.status,
            error: self.error.clone(),
            runtime: self.definition.runtime.kind,
        }
    }

    /// Changes the state and emits `agent:state` when it actually changes.
    pub(crate) fn set_status(&mut self, status: AgentStatus, error: Option<String>, emit: Emit) {
        if self.status == status && self.error == error {
            return;
        }
        self.status = status;
        self.error = error;
        emit.emit(CoreEvent::AgentState(AgentState {
            agent: self.definition.name.clone(),
            status,
            error: self.error.clone(),
        }));
    }

    /// Enters `starting`: a new generation, the start step announced.
    pub(crate) fn begin_start(&mut self, emit: Emit) -> u64 {
        self.generation += 1;
        self.stop_requested = false;
        self.since = SystemTime::now();
        self.set_status(AgentStatus::Starting, None, emit);
        self.progress(String::new(), emit);
        self.generation
    }

    /// Takes the process out (stop, eviction, crash) and moves to `status`.
    pub(crate) fn retire(
        &mut self,
        status: AgentStatus,
        error: Option<String>,
        emit: Emit,
    ) -> Option<Retired<P>> {
        let process = self.process.take();
        self.users = 0;
        self.turns.clear();
        self.generation += 1;
        self.set_status(status, error, emit);
        process.map(|process| Retired {
            name: self.definition.name.clone(),
            definition: Box::new(self.definition.clone()),
            process,
        })
    }

    /// A user gave the agent back.
    pub(crate) fn release(&mut self, generation: u64, now: Instant, emit: Emit) {
        if self.generation != generation || self.process.is_none() {
            return; // stopped or restarted meanwhile
        }
        self.users = self.users.saturating_sub(1);
        self.last_used = now;
        if self.users == 0 && self.status == AgentStatus::Busy {
            self.set_status(AgentStatus::Ready, None, emit);
        }
    }

    /// Adds `line` to the log; emits `agent:log` only while someone watches it, and
    /// `agent:progress` while starting.
    pub(crate) fn log(&mut self, line: String, emit: Emit) {
        if self.log.len() == LOG_LINES {
            self.log.pop_front();
        }
        self.log.push_back(line.clone());
        if self.status == AgentStatus::Starting {
            self.progress(line.clone(), emit);
        }
        if self.watchers > 0 {
            emit.emit(CoreEvent::AgentLog(AgentLog::new(
                self.definition.name.clone(),
                line,
            )));
        }
    }

    pub(crate) fn lines(&self) -> Vec<String> {
        self.log.iter().cloned().collect()
    }

    pub(crate) fn watch(&mut self) -> Vec<String> {
        self.watchers += 1;
        self.lines()
    }

    pub(crate) fn unwatch(&mut self) {
        self.watchers = self.watchers.saturating_sub(1);
    }

    fn progress(&self, line: String, emit: Emit) {
        emit.emit(CoreEvent::AgentProgress(AgentProgress {
            agent: self.definition.name.clone(),
            step: StartStep::Connecting,
            line,
            since: self.since,
        }));
    }
}
