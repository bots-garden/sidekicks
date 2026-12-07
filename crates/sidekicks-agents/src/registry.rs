// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Every agent of the manager and the rules between them: the limit, the least-recently-used
//! eviction, the idle agents. Synchronous: the manager calls it under its lock and does the
//! waiting outside.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use sidekicks_acp::SessionId;
use sidekicks_config::{Agent, Language};
use sidekicks_events::{AgentState, AgentStatus, CoreEvent};
use tokio::time::Instant;

use crate::error::{ManagerError, unsupported_runtime};
use crate::options::Options;
use crate::slot::{AgentView, Emit, Retired, Slot};

/// What a caller of [`Registry::begin`] wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wanted {
    /// Use the agent: it becomes busy.
    Lease,
    /// Only have it running.
    Start,
}

/// One start of an agent: which generation, and for what.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Attempt {
    pub(crate) generation: u64,
    pub(crate) wanted: Wanted,
}

/// What to do next to get an agent.
pub(crate) enum Begin<P> {
    /// It is starting for someone else: wait and ask again.
    Wait,
    /// It runs and nothing more was wanted.
    Running,
    /// It is yours.
    Leased { process: Arc<P>, generation: u64 },
    /// Start it; the evicted agents must be stopped first.
    Launch {
        definition: Box<Agent>,
        generation: u64,
        evicted: Vec<Retired<P>>,
    },
}

/// How a start ended.
pub(crate) enum Finish<P> {
    Failed(String),
    StoppedWhileStarting(Retired<P>),
    Ready { process: Arc<P>, generation: u64 },
}

pub(crate) struct Registry<P> {
    order: Vec<String>,
    slots: HashMap<String, Slot<P>>,
    max_running: usize,
    /// Set by the shutdown: nothing is given any more.
    pub(crate) closing: bool,
    /// Background stops and `afterStop` commands still running.
    pub(crate) background: usize,
    next_turn: u64,
}

impl<P> Registry<P> {
    pub(crate) fn new(
        agents: &[Agent],
        max_running: usize,
        language: Language,
        now: Instant,
    ) -> Self {
        let slots = agents
            .iter()
            .map(|agent| {
                let slot = Slot::new(agent.clone(), unsupported(agent, language), now);
                (agent.name.clone(), slot)
            })
            .collect();
        Self {
            order: agents.iter().map(|agent| agent.name.clone()).collect(),
            slots,
            max_running: max_running.max(1),
            closing: false,
            background: 0,
            next_turn: 0,
        }
    }

    /// Makes `agents` the agents of the registry: new ones are added stopped, removed ones are
    /// retired (and returned, to be ended) or, while starting, left to end with their start;
    /// kept ones take their new definition for their next start.
    pub(crate) fn reconfigure(
        &mut self,
        agents: &[Agent],
        options: &Options,
        now: Instant,
        emit: Emit,
    ) -> Vec<Retired<P>> {
        self.max_running = options.max_running_agents.max(1);
        let removed: Vec<String> = self
            .order
            .iter()
            .filter(|name| agents.iter().all(|agent| &agent.name != *name))
            .cloned()
            .collect();
        let retired = removed
            .iter()
            .filter_map(|name| self.remove(name, emit))
            .collect();
        for agent in agents {
            let unsupported = unsupported(agent, options.language);
            if let Some(slot) = self.slots.get_mut(&agent.name) {
                slot.redefine(agent.clone(), unsupported, emit);
            } else {
                let slot = Slot::new(agent.clone(), unsupported, now);
                emit_new(&slot, emit);
                self.slots.insert(agent.name.clone(), slot);
            }
        }
        self.order = agents.iter().map(|agent| agent.name.clone()).collect();
        retired
    }

    /// Forgets `name`, retiring its process. A starting agent is kept, hidden, until its start
    /// ends: [`Registry::finish_start`] then stops and forgets it.
    fn remove(&mut self, name: &str, emit: Emit) -> Option<Retired<P>> {
        let slot = self.slots.get_mut(name)?;
        if slot.status == AgentStatus::Starting {
            slot.stop_requested = true;
            return None;
        }
        self.slots
            .remove(name)?
            .retire(AgentStatus::Stopped, None, emit)
    }

    /// Forgets `name` when the configuration no longer has it (removed while it was starting).
    fn forget_if_removed(&mut self, name: &str) {
        if !self.order.iter().any(|kept| kept == name) {
            self.slots.remove(name);
        }
    }

    pub(crate) fn views(&self) -> Vec<AgentView> {
        self.ordered().map(Slot::view).collect()
    }

    pub(crate) fn slot(&self, name: &str) -> Result<&Slot<P>, ManagerError> {
        self.slots.get(name).ok_or_else(|| unknown(name))
    }

    pub(crate) fn slot_mut(&mut self, name: &str) -> Result<&mut Slot<P>, ManagerError> {
        self.slots.get_mut(name).ok_or_else(|| unknown(name))
    }

    fn ordered(&self) -> impl Iterator<Item = &Slot<P>> {
        self.order.iter().filter_map(|name| self.slots.get(name))
    }

    /// The first step towards using (or only starting) the agent `name`.
    pub(crate) fn begin(
        &mut self,
        name: &str,
        wanted: Wanted,
        now: Instant,
        emit: Emit,
    ) -> Result<Begin<P>, ManagerError> {
        if self.closing {
            return Err(ManagerError::ShuttingDown);
        }
        let slot = self.slot_mut(name)?;
        if let Some(message) = &slot.unsupported {
            return Err(ManagerError::Unsupported {
                agent: name.to_owned(),
                message: message.clone(),
            });
        }
        match (slot.status, &slot.process, wanted) {
            (AgentStatus::Starting, _, _) => Ok(Begin::Wait),
            (_, Some(_), Wanted::Start) => Ok(Begin::Running),
            (_, Some(process), Wanted::Lease) => {
                let process = process.clone();
                slot.users += 1;
                slot.last_used = now;
                slot.set_status(AgentStatus::Busy, None, emit);
                Ok(Begin::Leased {
                    process,
                    generation: slot.generation,
                })
            }
            (_, None, _) => {
                let evicted = self.make_room(name, emit)?;
                let slot = self.slot_mut(name)?;
                Ok(Begin::Launch {
                    definition: Box::new(slot.definition.clone()),
                    generation: slot.begin_start(emit),
                    evicted,
                })
            }
        }
    }

    /// Stops the least recently used idle agents until one more fits under the limit; refuses
    /// (and stops nothing) when there are not enough idle agents.
    fn make_room(&mut self, starting: &str, emit: Emit) -> Result<Vec<Retired<P>>, ManagerError> {
        let running: Vec<&Slot<P>> = self.ordered().filter(|slot| slot.is_running()).collect();
        let needed = (running.len() + 1).saturating_sub(self.max_running);
        let mut idle: Vec<&Slot<P>> = running
            .iter()
            .copied()
            .filter(|slot| slot.is_idle() && slot.name() != starting)
            .collect();
        if idle.len() < needed {
            return Err(ManagerError::LimitReached {
                busy: running.iter().map(|slot| slot.name().to_owned()).collect(),
                limit: self.max_running,
            });
        }
        idle.sort_by_key(|slot| slot.last_used);
        let victims: Vec<String> = idle
            .iter()
            .take(needed)
            .map(|slot| slot.name().to_owned())
            .collect();
        Ok(victims
            .iter()
            .filter_map(|name| {
                let slot = self.slots.get_mut(name)?;
                slot.retire(AgentStatus::Stopped, None, emit)
            })
            .collect())
    }

    /// Records how the start `attempt` of `name` ended.
    pub(crate) fn finish_start(
        &mut self,
        name: &str,
        attempt: Attempt,
        result: Result<P, String>,
        emit: Emit,
    ) -> Result<Finish<P>, ManagerError> {
        let Attempt { generation, wanted } = attempt;
        let slot = self.slot_mut(name)?;
        let process = match result {
            Err(message) => {
                slot.stop_requested = false;
                slot.set_status(AgentStatus::Error, Some(message.clone()), emit);
                self.forget_if_removed(name);
                return Ok(Finish::Failed(message));
            }
            Ok(process) => Arc::new(process),
        };
        if slot.stop_requested || slot.generation != generation {
            slot.stop_requested = false;
            slot.generation += 1;
            slot.set_status(AgentStatus::Stopped, None, emit);
            let definition = Box::new(slot.definition.clone());
            self.forget_if_removed(name);
            return Ok(Finish::StoppedWhileStarting(Retired {
                name: name.to_owned(),
                definition,
                process,
            }));
        }
        slot.process = Some(process.clone());
        slot.last_used = Instant::now();
        let status = if wanted == Wanted::Lease {
            slot.users = 1;
            AgentStatus::Busy
        } else {
            AgentStatus::Ready
        };
        slot.set_status(status, None, emit);
        Ok(Finish::Ready {
            process,
            generation: slot.generation,
        })
    }

    /// Stops `name` on request: a starting agent stops once its start ends.
    pub(crate) fn stop(
        &mut self,
        name: &str,
        emit: Emit,
    ) -> Result<Option<Retired<P>>, ManagerError> {
        let slot = self.slot_mut(name)?;
        if slot.status == AgentStatus::Starting {
            slot.stop_requested = true;
            return Ok(None);
        }
        if slot.process.is_none() {
            return Ok(None);
        }
        Ok(slot.retire(AgentStatus::Stopped, None, emit))
    }

    /// The process of generation `generation` of `name` ended on its own: the error state.
    pub(crate) fn crashed(
        &mut self,
        name: &str,
        generation: u64,
        reason: String,
        emit: Emit,
    ) -> Option<Retired<P>> {
        let slot = self.slots.get_mut(name)?;
        if slot.generation != generation || slot.process.is_none() {
            return None; // stopped on purpose
        }
        slot.retire(AgentStatus::Error, Some(reason), emit)
    }

    /// The agents unused for `after` (none when `after` is zero).
    pub(crate) fn idle(&self, now: Instant, after: Duration) -> Vec<String> {
        if after.is_zero() {
            return Vec::new();
        }
        self.ordered()
            .filter(|slot| slot.is_idle() && now.duration_since(slot.last_used) >= after)
            .map(|slot| slot.name().to_owned())
            .collect()
    }

    /// Starts tracking a turn of `session`; returns its id.
    pub(crate) fn begin_turn(&mut self, name: &str, generation: u64, session: SessionId) -> u64 {
        self.next_turn += 1;
        let id = self.next_turn;
        if let Some(slot) = self.slots.get_mut(name)
            && slot.generation == generation
        {
            slot.turns.push((id, session));
        }
        id
    }

    pub(crate) fn end_turn(&mut self, name: &str, id: u64) {
        if let Some(slot) = self.slots.get_mut(name) {
            slot.turns.retain(|(turn, _)| *turn != id);
        }
    }

    /// The first step of the shutdown: refuse everything from now on, and give the turns in
    /// progress to cancel.
    pub(crate) fn close(&mut self) -> Vec<(Arc<P>, Vec<SessionId>)> {
        self.closing = true;
        self.slots
            .values()
            .filter_map(|slot| {
                let process = slot.process.clone()?;
                let sessions = slot.turns.iter().map(|(_, session)| session.clone());
                Some((process, sessions.collect()))
            })
            .collect()
    }

    /// Whether nobody uses an agent any more.
    pub(crate) fn unused(&self) -> bool {
        self.slots.values().all(|slot| slot.users == 0)
    }

    /// Whether no start and no background work is in progress.
    pub(crate) fn settled(&self) -> bool {
        self.background == 0
            && self
                .slots
                .values()
                .all(|slot| slot.status != AgentStatus::Starting)
    }

    /// Stops every agent (the starting ones once their start ends).
    pub(crate) fn stop_all(&mut self, emit: Emit) -> Vec<Retired<P>> {
        let names = self.order.clone();
        names
            .iter()
            .filter_map(|name| self.stop(name, emit).ok().flatten())
            .collect()
    }
}

/// The message of the error state of `agent` when its runtime is not supported.
fn unsupported(agent: &Agent, language: Language) -> Option<String> {
    (!agent.is_supported()).then(|| unsupported_runtime(agent.runtime.kind, language))
}

/// Announces a new agent with its first state.
fn emit_new<P>(slot: &Slot<P>, emit: Emit) {
    emit.emit(CoreEvent::AgentState(AgentState {
        agent: slot.name().to_owned(),
        status: slot.status,
        error: slot.error.clone(),
    }));
}

fn unknown(name: &str) -> ManagerError {
    ManagerError::UnknownAgent {
        agent: name.to_owned(),
    }
}
