// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`ScriptedConversations`]: the turns and the queue of ADR 0008 (decision 3), with answers
//! written by a script instead of an agent.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use sidekicks_acp::{PendingAnswer, PermissionAnswer, PermissionRequest, StopReason, Update};
use sidekicks_channels::{
    ChannelEvent, Message, Part, Permission, PermissionError, Permissions, Role, TurnChanged,
    UsageChanged,
};
use sidekicks_events::Emitter;

use super::Conversations;

/// What starts an answer: called with each [`Turn`] as it begins, outside every lock.
type Answer = dyn Fn(Turn) + Send + Sync;

/// A [`Conversations`] service with one agent per channel whose answers a script writes.
///
/// One turn at a time per channel: a message sent while an answer is written waits in the
/// queue (`queued`) and is answered when the turn ends; Stop ends the answer as cancelled and
/// marks the queued messages not sent and cancels the permission requests waiting. A turn may
/// ask a permission ([`Turn::ask`]), answered with
/// [`answer_permission`](Conversations::answer_permission). Every change is emitted as a [`ChannelEvent`], in the
/// order the interface needs: the message, its fragments, its end, the turn state.
///
/// It stands in for the channels of #68 in the tests of the interface and in the demonstration
/// agent ([`super::demo`]); it talks to no real agent.
#[derive(Clone)]
pub struct ScriptedConversations {
    shared: Arc<Shared>,
}

/// What the service and its turns share.
struct Shared {
    agent: String,
    events: Arc<dyn Emitter<ChannelEvent>>,
    answer: Box<Answer>,
    permissions: Permissions,
    state: Mutex<State>,
}

/// The channels, by id.
#[derive(Default)]
struct State {
    channels: HashMap<String, Channel>,
    next_id: u64,
}

/// One channel: its prompts, the answer being written, the messages waiting.
#[derive(Default)]
struct Channel {
    prompts: Vec<String>,
    current: Option<Message>,
    queue: VecDeque<Message>,
}

/// The answer being written in a channel, for the script that writes it.
///
/// Once the turn is over (finished, or stopped by the person), its updates are ignored.
pub struct Turn {
    shared: Arc<Shared>,
    channel: String,
    message: String,
    prompt: String,
}

impl ScriptedConversations {
    /// A service whose agent is `agent`, reporting to `events`; `answer` is called with each
    /// turn as it starts and writes the answer through it, now or later, from any thread.
    pub fn new(
        agent: impl Into<String>,
        events: Arc<dyn Emitter<ChannelEvent>>,
        answer: impl Fn(Turn) + Send + Sync + 'static,
    ) -> Self {
        Self {
            shared: Arc::new(Shared {
                agent: agent.into(),
                permissions: Permissions::new(Arc::clone(&events)),
                events,
                answer: Box::new(answer),
                state: Mutex::new(State::default()),
            }),
        }
    }
}

impl Conversations for ScriptedConversations {
    fn send(&self, channel: &str, text: &str) {
        let started = {
            let mut state = self.shared.lock();
            let mut message = state.message(channel, Role::User, "");
            message.parts.push(Part::Text(text.to_owned()));
            message.done = true;
            let room = state.channels.entry(channel.to_owned()).or_default();
            if room.prompts.last().is_none_or(|last| last != text) {
                room.prompts.push(text.to_owned());
            }
            if room.current.is_some() {
                message.queued = true;
                room.queue.push_back(message.clone());
                self.shared.emit(ChannelEvent::MessageUpdated(message));
                self.shared.emit_turn(channel, room);
                None
            } else {
                self.shared.emit(ChannelEvent::MessageUpdated(message));
                Some(self.shared.start(&mut state, channel, text))
            }
        };
        if let Some(turn) = started {
            (self.shared.answer)(turn);
        }
    }

    fn stop(&self, channel: &str) {
        let mut state = self.shared.lock();
        self.shared.permissions.cancel(channel, None);
        let Some(room) = state.channels.get_mut(channel) else {
            return;
        };
        if let Some(mut answer) = room.current.take() {
            answer.done = true;
            answer.stop_reason = Some(StopReason::Cancelled);
            self.shared.emit(ChannelEvent::MessageUpdated(answer));
        }
        for mut dropped in room.queue.drain(..) {
            dropped.queued = false;
            dropped.stop_reason = Some(StopReason::Cancelled);
            self.shared.emit(ChannelEvent::MessageUpdated(dropped));
        }
        self.shared.emit_turn(channel, room);
    }

    fn prompts(&self, channel: &str) -> Vec<String> {
        self.shared
            .lock()
            .channels
            .get(channel)
            .map(|room| room.prompts.clone())
            .unwrap_or_default()
    }

    fn answer_permission(&self, id: &str, option: &str) -> Result<(), PermissionError> {
        self.shared.permissions.answer(id, option)
    }

    fn permissions(&self, channel: &str) -> Vec<Permission> {
        self.shared.permissions.pending(channel)
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn emit(&self, event: ChannelEvent) {
        self.events.emit(event);
    }

    fn emit_turn(&self, channel: &str, room: &Channel) {
        self.emit(ChannelEvent::TurnChanged(TurnChanged {
            channel: channel.to_owned(),
            busy: room.current.is_some(),
            answering: room.current.as_ref().map(|answer| answer.agent.clone()),
            queued: room.queue.len(),
        }));
    }

    /// Starts the answer to `prompt` in `channel` and gives the turn that writes it.
    fn start(self: &Arc<Self>, state: &mut State, channel: &str, prompt: &str) -> Turn {
        let answer = state.message(channel, Role::Agent, &self.agent);
        let id = answer.id.clone();
        self.permissions.begin_turn(channel, &self.agent);
        self.emit(ChannelEvent::MessageUpdated(answer.clone()));
        let room = state.channels.entry(channel.to_owned()).or_default();
        room.current = Some(answer);
        self.emit_turn(channel, room);
        Turn {
            shared: Arc::clone(self),
            channel: channel.to_owned(),
            message: id,
            prompt: prompt.to_owned(),
        }
    }
}

impl State {
    /// A new message of `channel`, with the next id.
    fn message(&mut self, channel: &str, role: Role, agent: &str) -> Message {
        self.next_id += 1;
        Message::new(format!("m{}", self.next_id), channel, role, agent)
    }
}

impl Turn {
    /// The message being answered.
    #[must_use]
    pub fn prompt(&self) -> &str {
        &self.prompt
    }

    /// The channel of the turn.
    #[must_use]
    pub fn channel(&self) -> &str {
        &self.channel
    }

    /// Adds what the agent reported to the answer (a usage is emitted as `usage:changed`);
    /// `false` once the turn is over, when the script should stop writing.
    #[must_use]
    pub fn update(&self, update: &Update) -> bool {
        let mut state = self.shared.lock();
        let Some(answer) = self.answer(&mut state) else {
            return false;
        };
        if let Update::Usage(usage) = update {
            self.shared.emit(ChannelEvent::UsageChanged(UsageChanged {
                channel: self.channel.clone(),
                agent: answer.agent.clone(),
                usage: *usage,
            }));
        } else if let Some(delta) = answer.apply(update) {
            self.shared.emit(ChannelEvent::MessageDelta(delta));
        }
        true
    }

    /// Asks the person whether the agent may run a tool call: emits `permission:requested`, the
    /// card going under the answer being written, and gives the future of the person's answer.
    /// Stop answers it [`PermissionAnswer::Cancelled`]; so does a turn already over, at once.
    pub fn ask(&self, request: PermissionRequest) -> PendingAnswer {
        let mut state = self.shared.lock();
        let Some(answer) = self.answer(&mut state) else {
            return Box::pin(std::future::ready(PermissionAnswer::Cancelled));
        };
        let agent = answer.agent.clone();
        self.shared
            .permissions
            .request(&self.channel, &agent, Some(answer), request)
    }

    /// Ends the answer with `reason`, then answers the next queued message, if any.
    pub fn finish(self, reason: StopReason) {
        self.end(|answer| answer.stop_reason = Some(reason));
    }

    /// Ends the answer with an error to show as is, then answers the next queued message.
    pub fn fail(self, error: impl Into<String>) {
        let error = error.into();
        self.end(move |answer| answer.error = Some(error));
    }

    fn answer<'state>(&self, state: &'state mut State) -> Option<&'state mut Message> {
        state
            .channels
            .get_mut(&self.channel)?
            .current
            .as_mut()
            .filter(|answer| answer.id == self.message)
    }

    fn end(self, close: impl FnOnce(&mut Message)) {
        let next = {
            let mut state = self.shared.lock();
            let Some(answer) = self.answer(&mut state) else {
                return;
            };
            answer.done = true;
            close(answer);
            let finished = answer.clone();
            self.shared.emit(ChannelEvent::MessageUpdated(finished));
            let room = state
                .channels
                .get_mut(&self.channel)
                .expect("the channel of a running turn exists");
            room.current = None;
            if let Some(mut waiting) = room.queue.pop_front() {
                waiting.queued = false;
                let prompt = waiting
                    .parts
                    .first()
                    .and_then(Part::text)
                    .unwrap_or_default()
                    .to_owned();
                self.shared.emit(ChannelEvent::MessageUpdated(waiting));
                Some(self.shared.start(&mut state, &self.channel, &prompt))
            } else {
                self.shared.emit_turn(&self.channel, room);
                None
            }
        };
        if let Some(turn) = next {
            (self.shared.answer)(turn);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sidekicks_events::Recorder;

    type Started = Arc<Mutex<Vec<Turn>>>;

    fn service() -> (ScriptedConversations, Arc<Recorder<ChannelEvent>>, Started) {
        let events = Arc::new(Recorder::new());
        let turns: Started = Arc::default();
        let started = turns.clone();
        let service = ScriptedConversations::new("alice", events.clone(), move |turn| {
            started.lock().unwrap().push(turn);
        });
        (service, events, turns)
    }

    fn turns_of(events: &[ChannelEvent]) -> Vec<(bool, usize)> {
        events
            .iter()
            .filter_map(|event| match event {
                ChannelEvent::TurnChanged(turn) => Some((turn.busy, turn.queued)),
                _ => None,
            })
            .collect()
    }

    fn finished(events: &[ChannelEvent]) -> Vec<Message> {
        events
            .iter()
            .filter_map(|event| match event {
                ChannelEvent::MessageUpdated(message) if message.done => Some(message.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_message_starts_a_turn_answered_by_the_script() {
        let (service, events, turns) = service();
        service.send("general", "Hello");
        let turn = turns.lock().unwrap().pop().unwrap();
        assert!(turn.update(&Update::Message("Hi".into())));
        turn.finish(StopReason::EndTurn);
        let all = events.all();
        assert_eq!(turns_of(&all), [(true, 0), (false, 0)]);
        let done = finished(&all);
        assert_eq!(done[0].role, Role::User);
        assert_eq!(done[1].parts, [Part::Text("Hi".into())]);
        assert_eq!(done[1].stop_reason, Some(StopReason::EndTurn));
    }

    #[test]
    fn a_message_sent_during_an_answer_waits_then_is_answered() {
        let (service, events, turns) = service();
        service.send("general", "first");
        service.send("general", "second");
        let queued = events
            .all()
            .into_iter()
            .any(|event| matches!(event, ChannelEvent::MessageUpdated(message) if message.queued));
        assert!(queued);
        assert_eq!(turns.lock().unwrap().len(), 1);

        let first = turns.lock().unwrap().remove(0);
        first.finish(StopReason::EndTurn);
        let second = turns.lock().unwrap().remove(0);
        assert_eq!(second.prompt(), "second");
        assert_eq!(turns_of(&events.all()), [(true, 0), (true, 1), (true, 0)]);
    }

    #[test]
    fn stop_cancels_the_answer_and_drops_the_queue() {
        let (service, events, turns) = service();
        service.send("general", "first");
        service.send("general", "second");
        service.stop("general");
        let turn = turns.lock().unwrap().remove(0);
        assert!(
            !turn.update(&Update::Message("late".into())),
            "a stopped turn takes nothing"
        );
        turn.finish(StopReason::EndTurn);

        let all = events.all();
        let done = finished(&all);
        let cancelled: Vec<_> = done
            .iter()
            .filter(|message| message.stop_reason == Some(StopReason::Cancelled))
            .map(|message| message.role)
            .collect();
        assert_eq!(cancelled, [Role::Agent, Role::User]);
        assert_eq!(turns_of(&all).last(), Some(&(false, 0)));
        assert_eq!(turns.lock().unwrap().len(), 0, "nothing else is answered");
    }

    #[test]
    fn a_usage_is_emitted_as_usage_changed() {
        let (service, events, turns) = service();
        service.send("general", "Hello");
        let turn = turns.lock().unwrap().remove(0);
        let usage = sidekicks_acp::Usage {
            used: 53_000,
            size: 200_000,
        };
        assert!(turn.update(&Update::Usage(usage)));
        let reported = events.all().into_iter().find_map(|event| match event {
            ChannelEvent::UsageChanged(changed) => Some(changed),
            _ => None,
        });
        assert_eq!(
            reported,
            Some(UsageChanged {
                channel: "general".into(),
                agent: "alice".into(),
                usage,
            })
        );
    }

    #[test]
    fn a_failed_answer_carries_its_error() {
        let (service, events, turns) = service();
        service.send("general", "Hello");
        turns.lock().unwrap().remove(0).fail("the agent crashed");
        let done = finished(&events.all());
        assert_eq!(done[1].error.as_deref(), Some("the agent crashed"));
    }

    fn asked(events: &[ChannelEvent]) -> Vec<Permission> {
        events
            .iter()
            .filter_map(|event| match event {
                ChannelEvent::PermissionRequested(permission) => Some(permission.clone()),
                _ => None,
            })
            .collect()
    }

    fn request() -> PermissionRequest {
        use sidekicks_acp::{PermissionKind, PermissionOption, SessionId};
        PermissionRequest {
            title: "Run the tests".into(),
            options: vec![PermissionOption {
                id: "yes".into(),
                name: "Yes".into(),
                kind: PermissionKind::AllowOnce,
            }],
            ..PermissionRequest::new(SessionId("s".into()), "t1")
        }
    }

    #[test]
    fn a_permission_goes_under_the_answer_and_is_answered_once() {
        let (service, events, turns) = service();
        service.send("general", "Hello");
        let turn = turns.lock().unwrap().remove(0);
        let answer = turn.ask(request());
        let permission = asked(&events.all()).remove(0);
        assert_eq!(permission.message.as_deref(), Some("m2"));
        assert_eq!(
            service.permissions("general"),
            std::slice::from_ref(&permission)
        );
        service.answer_permission(&permission.id, "yes").unwrap();
        assert_eq!(
            futures::executor::block_on(answer),
            PermissionAnswer::Selected("yes".into())
        );
        assert!(service.answer_permission(&permission.id, "yes").is_err());
        assert!(service.permissions("general").is_empty(), "nothing waits");
    }

    #[test]
    fn stop_cancels_the_permission_waiting() {
        let (service, events, turns) = service();
        service.send("general", "Hello");
        let turn = turns.lock().unwrap().remove(0);
        let answer = turn.ask(request());
        service.stop("general");
        assert_eq!(
            futures::executor::block_on(answer),
            PermissionAnswer::Cancelled
        );
        assert_eq!(
            futures::executor::block_on(turn.ask(request())),
            PermissionAnswer::Cancelled,
            "a stopped turn asks nothing"
        );
        assert_eq!(asked(&events.all()).len(), 1);
    }

    #[test]
    fn prompts_are_kept_per_channel_without_repeats() {
        let (service, _events, _turns) = service();
        for text in ["a", "a", "b"] {
            service.send("general", text);
        }
        service.send("other", "c");
        assert_eq!(service.prompts("general"), ["a", "b"]);
        assert_eq!(service.prompts("other"), ["c"]);
        assert_eq!(service.prompts("nowhere"), Vec::<String>::new());
    }
}
