// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The demonstration agent: a [`ScriptedConversations`] whose agent streams a fixed Markdown
//! answer at [`CHUNKS_PER_SECOND`], to check the conversation view in a window before the
//! channels reach real agents (#68). The application starts it with `SIDEKICKS_DEMO=1`.
//!
//! Each answer reports the use of the agent's context window ([`usage`]), growing from one turn
//! to the next, so the gauge of the conversation can be seen. Before its text, each answer runs
//! two tools, so their cards can be seen: an edit of `notes.md` with its diff ([`edit_call`]),
//! then the tests, whose long output ([`TEST_OUTPUT_LINES`] lines) is folded ([`test_call`]).
//!
//! Before running the tests, the agent asks the person's permission ([`test_permission`], the four
//! kinds of answer offered), so the permission card can be seen: allowed, the tests run; refused,
//! they do not and the answer says so; Stop ends the answer. "Always" and "never" are remembered
//! for the rest of the session: the agent no longer asks.
//!
//! A message containing `loop` gets tool calls that keep failing instead, until Stop: the
//! stuck-agent banner shows after three of them.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use sidekicks_acp::{
    Diff, PermissionAnswer, PermissionKind, PermissionOption, PermissionRequest, SessionId,
    StopReason, ToolCall, ToolCallUpdate, ToolKind, ToolStatus, Update, Usage,
};
use sidekicks_agents::Spawn;
use sidekicks_channels::ChannelEvent;
use sidekicks_events::Emitter;

use super::{ScriptedConversations, Turn};

/// How fast the demonstration agent writes: the rate the interface must keep up with (#58).
pub const CHUNKS_PER_SECOND: u64 = 500;

/// How many characters one chunk carries.
const CHUNK: usize = 3;

/// The name of the demonstration agent.
pub const AGENT: &str = "demo";

/// The answer, in Markdown, with what an answer can hold: headings, emphasis, lists, a task
/// list, a table, a quote, a link, inline code and code blocks in several languages.
pub const ANSWER: &str = r#"## Here is what I found

Your folder holds **three** files and *one* sub-folder. The [README](https://example.com) says how to build it; run `make check` first.

- `main.rs`: the entry point
- `lib.rs`: the library
  - with its tests
- `notes.md`

1. Read the code
2. Run the tests

- [x] Build
- [ ] Publish

| File | Lines | Language |
| --- | ---: | --- |
| main.rs | 42 | Rust |
| tool.py | 17 | Python |

> A quote, for good measure.

```rust
fn main() {
    let name = "Sidekicks";
    println!("Hello, {name}!"); // a greeting
}
```

```python
def greet(name: str) -> str:
    return f"Hello, {name}!"
```

```bash
# build, then test
cargo build && cargo test --workspace
```

That is all."#;

/// A [`ScriptedConversations`] answered by the demonstration agent; its writing runs on `spawn`,
/// timed with tokio (the runtime of the application, ADR 0006).
#[must_use]
pub fn demo(events: Arc<dyn Emitter<ChannelEvent>>, spawn: Spawn) -> ScriptedConversations {
    let answers = AtomicU64::new(0);
    let remembered = Remembered::default();
    ScriptedConversations::new(AGENT, events, move |turn: Turn| {
        let looping = turn.prompt().contains("loop");
        let answer = answers.fetch_add(1, Ordering::Relaxed) + 1;
        let remembered = Arc::clone(&remembered);
        spawn(Box::pin(async move {
            if looping {
                fail_tools(turn).await;
            } else {
                stream(turn, ANSWER, usage(answer), &remembered).await;
            }
        }));
    })
}

/// The size of the demonstration agent's context window, in tokens.
pub const WINDOW: u64 = 200_000;

/// The context window use the demonstration agent reports at its answer number `answer`
/// (counted from 1): 18 000 tokens, then 12 000 more each answer, up to the whole window.
///
/// ```
/// use sidekicks_app::conversation::demo::{WINDOW, usage};
///
/// assert_eq!(usage(1).used, 18_000);
/// assert_eq!(usage(2).used, 30_000);
/// assert_eq!(usage(100).used, WINDOW);
/// assert_eq!(usage(1).size, WINDOW);
/// ```
#[must_use]
pub fn usage(answer: u64) -> Usage {
    let used = answer.saturating_mul(12_000).saturating_add(6_000);
    Usage {
        used: used.min(WINDOW),
        size: WINDOW,
    }
}

/// The pause between two chunks.
fn pace() -> Duration {
    Duration::from_micros(1_000_000 / CHUNKS_PER_SECOND)
}

/// How many lines the demonstration's test run writes: enough for its card to be folded.
pub const TEST_OUTPUT_LINES: usize = 40;

/// The edit the demonstration agent makes to `notes.md`, step by step: announced (pending),
/// running with its diff, then completed.
///
/// ```
/// use sidekicks_app::conversation::{ToolKind, ToolStatus, Update};
/// use sidekicks_app::conversation::demo::edit_call;
///
/// let steps = edit_call();
/// assert!(matches!(&steps[0], Update::ToolCall(call) if call.kind == ToolKind::Edit));
/// assert!(matches!(&steps[1], Update::ToolCallUpdate(update) if update.diffs.is_some()));
/// assert!(matches!(&steps[2], Update::ToolCallUpdate(update)
///     if update.status == Some(ToolStatus::Completed)));
/// ```
#[must_use]
pub fn edit_call() -> Vec<Update> {
    let old = "# Notes\n\n- read the code\n- write the tests\n- ship it\n";
    let new =
        "# Notes\n\n- read the code\n- write the tests first\n- run `make check`\n- ship it\n";
    vec![
        Update::ToolCall(ToolCall {
            kind: ToolKind::Edit,
            input: Some("notes.md".into()),
            locations: vec!["notes.md".into()],
            ..ToolCall::new("demo-edit", "Edit notes.md")
        }),
        Update::ToolCallUpdate(ToolCallUpdate {
            status: Some(ToolStatus::InProgress),
            diffs: Some(vec![Diff::new("notes.md", Some(old), new)]),
            ..ToolCallUpdate::new("demo-edit")
        }),
        Update::ToolCallUpdate(ToolCallUpdate {
            status: Some(ToolStatus::Completed),
            ..ToolCallUpdate::new("demo-edit")
        }),
    ]
}

/// The test run of the demonstration agent, step by step: announced, running with the first
/// lines of its output, then completed with all [`TEST_OUTPUT_LINES`] lines.
///
/// ```
/// use sidekicks_app::conversation::Update;
/// use sidekicks_app::conversation::demo::{TEST_OUTPUT_LINES, test_call};
///
/// let steps = test_call();
/// let Some(Update::ToolCallUpdate(last)) = steps.last() else { panic!() };
/// assert_eq!(last.output.as_deref().unwrap().lines().count(), TEST_OUTPUT_LINES);
/// ```
#[must_use]
pub fn test_call() -> Vec<Update> {
    let lines: Vec<String> = (1..TEST_OUTPUT_LINES)
        .map(|n| format!("test conversation::case_{n:02} ... ok"))
        .chain([format!(
            "test result: ok. {} passed; 0 failed",
            TEST_OUTPUT_LINES - 1
        )])
        .collect();
    vec![
        Update::ToolCall(ToolCall {
            kind: ToolKind::Execute,
            input: Some("cargo test --workspace".into()),
            ..ToolCall::new("demo-test", "Run the tests")
        }),
        Update::ToolCallUpdate(ToolCallUpdate {
            status: Some(ToolStatus::InProgress),
            output: Some(lines[..3].join("\n")),
            ..ToolCallUpdate::new("demo-test")
        }),
        Update::ToolCallUpdate(ToolCallUpdate {
            status: Some(ToolStatus::Completed),
            output: Some(lines.join("\n")),
            ..ToolCallUpdate::new("demo-test")
        }),
    ]
}

/// The ids of the four options of [`test_permission`]: allow once, allow always, reject once,
/// reject always ("never").
pub const OPTIONS: [&str; 4] = ["allow", "always", "reject", "never"];

/// The permission the demonstration agent asks before running the tests, offering the four
/// kinds of answer ([`OPTIONS`]), in an order of its own as real agents do.
///
/// ```
/// use sidekicks_app::conversation::PermissionKind;
/// use sidekicks_app::conversation::demo::test_permission;
///
/// let request = test_permission();
/// assert_eq!(request.options.len(), 4);
/// let reject = request.reject_option().map(|option| option.kind);
/// assert_eq!(reject, Some(PermissionKind::RejectAlways));
/// ```
#[must_use]
pub fn test_permission() -> PermissionRequest {
    let option = |id: &str, name: &str, kind| PermissionOption {
        id: id.into(),
        name: name.into(),
        kind,
    };
    PermissionRequest {
        title: "Run the tests".into(),
        kind: Some(ToolKind::Execute),
        raw_input: Some(r#"{"command":"cargo test --workspace"}"#.into()),
        input: Some("cargo test --workspace".into()),
        options: vec![
            option(OPTIONS[0], "Yes", PermissionKind::AllowOnce),
            option(OPTIONS[2], "No", PermissionKind::RejectOnce),
            option(
                OPTIONS[1],
                "Yes, don't ask again",
                PermissionKind::AllowAlways,
            ),
            option(
                OPTIONS[3],
                "No, don't ask again",
                PermissionKind::RejectAlways,
            ),
        ],
        ..PermissionRequest::new(SessionId(AGENT.into()), "demo-test")
    }
}

/// What the person answered "always" or "never" in this session: `Some(true)` the tests run
/// without asking, `Some(false)` they never run.
type Remembered = Arc<Mutex<Option<bool>>>;

/// Whether the tests may run: what was remembered, else the person's answer (`None` when the
/// turn was stopped).
async fn may_run_tests(turn: &Turn, remembered: &Remembered) -> Option<bool> {
    let known = *remembered.lock().unwrap_or_else(PoisonError::into_inner);
    if known.is_some() {
        return known;
    }
    let PermissionAnswer::Selected(chosen) = turn.ask(test_permission()).await else {
        return None;
    };
    let allowed = chosen == OPTIONS[0] || chosen == OPTIONS[1];
    if chosen == OPTIONS[1] || chosen == OPTIONS[3] {
        *remembered.lock().unwrap_or_else(PoisonError::into_inner) = Some(allowed);
    }
    Some(allowed)
}

/// Sends `steps` to the turn, a pause before each; `false` once the turn is over.
async fn play(turn: &Turn, steps: impl IntoIterator<Item = Update>) -> bool {
    for step in steps {
        tokio::time::sleep(Duration::from_millis(300)).await;
        if !turn.update(&step) {
            return false;
        }
    }
    true
}

/// The test run refused: its card fails, and the answer says why.
fn skip_tests(turn: &Turn) -> bool {
    turn.update(&Update::ToolCallUpdate(ToolCallUpdate {
        status: Some(ToolStatus::Failed),
        output: Some("Not run: the person refused.".into()),
        ..ToolCallUpdate::new("demo-test")
    })) && turn.update(&Update::Message(
        "I did not run the tests, as you asked.\n\n".into(),
    ))
}

/// Writes a short thought, reports `usage`, edits `notes.md`, runs the tests when the person
/// allows it, then writes `answer` chunk by chunk, then ends the turn.
async fn stream(turn: Turn, answer: &str, usage: Usage, remembered: &Remembered) {
    if !turn.update(&Update::Thought("Let me look at the folder.".into()))
        || !turn.update(&Update::Usage(usage))
    {
        return;
    }
    let mut tests = test_call().into_iter();
    if !play(&turn, edit_call().into_iter().chain(tests.next())).await {
        return;
    }
    let went_on = match may_run_tests(&turn, remembered).await {
        None => false,
        Some(true) => play(&turn, tests).await,
        Some(false) => skip_tests(&turn),
    };
    if !went_on {
        return;
    }
    let mut rest = answer;
    while !rest.is_empty() {
        let cut = rest
            .char_indices()
            .nth(CHUNK)
            .map_or(rest.len(), |(index, _)| index);
        let (chunk, after) = rest.split_at(cut);
        tokio::time::sleep(pace()).await;
        if !turn.update(&Update::Message(chunk.to_owned())) {
            return;
        }
        rest = after;
    }
    turn.finish(StopReason::EndTurn);
}

/// Calls a tool that fails, again and again, until the person stops the turn.
async fn fail_tools(turn: Turn) {
    for attempt in 1.. {
        let id = format!("t{attempt}");
        let call = Update::ToolCall(ToolCall::new(&id, "bash: ./build.sh"));
        let failed = Update::ToolCallUpdate(ToolCallUpdate {
            status: Some(ToolStatus::Failed),
            ..ToolCallUpdate::new(&id)
        });
        tokio::time::sleep(Duration::from_millis(400)).await;
        if !turn.update(&call) || !turn.update(&failed) {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::conversation::{Conversations, Message, Part, Role};
    use sidekicks_events::Recorder;

    fn spawn() -> Spawn {
        Arc::new(|task| {
            tokio::spawn(task);
        })
    }

    fn last_answer(events: &Recorder<ChannelEvent>) -> Option<Message> {
        events
            .all()
            .into_iter()
            .rev()
            .find_map(|event| match event {
                ChannelEvent::MessageUpdated(message) if message.role == Role::Agent => {
                    Some(message)
                }
                _ => None,
            })
    }

    /// Waits for the demo to ask, then answers `option` to every request waiting.
    async fn answer(service: &ScriptedConversations, option: &str) {
        tokio::time::sleep(Duration::from_secs(5)).await;
        for permission in service.permissions("general") {
            service.answer_permission(&permission.id, option).unwrap();
        }
        tokio::time::sleep(Duration::from_secs(10)).await;
    }

    #[tokio::test(start_paused = true)]
    async fn the_demo_agent_streams_its_answer_then_ends_its_turn() {
        let events = Arc::new(Recorder::new());
        let service = demo(events.clone(), spawn());
        service.send("general", "Hello");
        answer(&service, OPTIONS[0]).await;
        let answer = last_answer(&events).expect("an answer");
        assert!(answer.done);
        assert_eq!(answer.stop_reason, Some(StopReason::EndTurn));
        let deltas = events
            .all()
            .into_iter()
            .filter(|event| matches!(event, ChannelEvent::MessageDelta(_)))
            .count();
        assert!(deltas > ANSWER.len() / CHUNK, "{deltas} chunks");
    }

    #[tokio::test(start_paused = true)]
    async fn the_demo_answer_holds_an_edit_and_a_long_test_run() {
        let events = Arc::new(Recorder::new());
        let service = demo(events.clone(), spawn());
        service.send("general", "Hello");
        answer(&service, OPTIONS[0]).await;
        let answer = last_answer(&events).expect("an answer");
        let calls: Vec<&ToolCall> = answer
            .parts
            .iter()
            .filter_map(|part| match part {
                Part::Tool(call) => Some(call),
                _ => None,
            })
            .collect();
        assert_eq!(calls.len(), 2, "one part per call, updated in place");
        assert_eq!(calls[0].diffs.len(), 1);
        assert_eq!(calls[1].output.lines().count(), TEST_OUTPUT_LINES);
        assert!(
            calls
                .iter()
                .all(|call| call.status == ToolStatus::Completed)
        );
    }

    #[tokio::test(start_paused = true)]
    async fn each_answer_reports_a_larger_usage() {
        let events = Arc::new(Recorder::new());
        let service = demo(events.clone(), spawn());
        service.send("general", "Hello");
        service.send("general", "Again");
        answer(&service, OPTIONS[1]).await;
        tokio::time::sleep(Duration::from_secs(10)).await;
        let used: Vec<u64> = events
            .all()
            .into_iter()
            .filter_map(|event| match event {
                ChannelEvent::UsageChanged(changed) => Some(changed.usage.used),
                _ => None,
            })
            .collect();
        assert_eq!(used, [usage(1).used, usage(2).used]);
    }

    fn requests(events: &Recorder<ChannelEvent>) -> usize {
        events
            .all()
            .iter()
            .filter(|event| matches!(event, ChannelEvent::PermissionRequested(_)))
            .count()
    }

    #[tokio::test(start_paused = true)]
    async fn always_is_remembered_and_the_second_answer_does_not_ask() {
        let events = Arc::new(Recorder::new());
        let service = demo(events.clone(), spawn());
        service.send("general", "Hello");
        answer(&service, OPTIONS[1]).await;
        service.send("general", "Again");
        tokio::time::sleep(Duration::from_secs(10)).await;
        assert_eq!(requests(&events), 1);
        let answer = last_answer(&events).expect("an answer");
        assert_eq!(answer.stop_reason, Some(StopReason::EndTurn));
    }

    #[tokio::test(start_paused = true)]
    async fn a_refusal_skips_the_tests_and_says_so() {
        let events = Arc::new(Recorder::new());
        let service = demo(events.clone(), spawn());
        service.send("general", "Hello");
        answer(&service, OPTIONS[2]).await;
        let answer = last_answer(&events).expect("an answer");
        assert_eq!(answer.stop_reason, Some(StopReason::EndTurn));
        let test_run = answer.parts.iter().find_map(|part| match part {
            Part::Tool(call) if call.id == "demo-test" => Some(call),
            _ => None,
        });
        assert_eq!(test_run.map(|call| call.status), Some(ToolStatus::Failed));
        let text: String = answer
            .parts
            .iter()
            .filter_map(|part| match part {
                Part::Text(text) => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert!(text.starts_with("I did not run the tests"), "{text}");
        service.send("general", "Again");
        tokio::time::sleep(Duration::from_secs(5)).await;
        assert_eq!(requests(&events), 2, "a refusal once is not remembered");
    }

    #[tokio::test(start_paused = true)]
    async fn stop_while_asking_ends_the_answer() {
        let events = Arc::new(Recorder::new());
        let service = demo(events.clone(), spawn());
        service.send("general", "Hello");
        tokio::time::sleep(Duration::from_secs(5)).await;
        assert_eq!(service.permissions("general").len(), 1);
        service.stop("general");
        tokio::time::sleep(Duration::from_secs(5)).await;
        assert!(service.permissions("general").is_empty(), "nothing waits");
        let answer = last_answer(&events).expect("an answer");
        assert_eq!(answer.stop_reason, Some(StopReason::Cancelled));
    }

    #[tokio::test(start_paused = true)]
    async fn a_loop_fails_tools_until_stopped() {
        let events = Arc::new(Recorder::new());
        let service = demo(events.clone(), spawn());
        service.send("general", "loop please");
        tokio::time::sleep(Duration::from_secs(2)).await;
        service.stop("general");
        let answer = last_answer(&events).expect("an answer");
        assert_eq!(answer.stop_reason, Some(StopReason::Cancelled));
        let failed = events
            .all()
            .into_iter()
            .filter(|event| {
                matches!(event, ChannelEvent::MessageDelta(delta)
                    if matches!(&delta.change, crate::conversation::Change::Replace(Part::Tool(call)) if call.status == ToolStatus::Failed))
            })
            .count();
        assert!(failed >= 3, "{failed} failed calls");
    }
}
