// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The demonstration agent: a [`ScriptedConversations`] whose agent streams a fixed Markdown
//! answer at [`CHUNKS_PER_SECOND`], to check the conversation view in a window before the
//! channels reach real agents (#68). The application starts it with `SIDEKICKS_DEMO=1`.
//!
//! Each answer reports the use of the agent's context window ([`usage`]), growing from one turn
//! to the next, so the gauge of the conversation can be seen.
//!
//! A message containing `loop` gets tool calls that keep failing instead, until Stop: the
//! stuck-agent banner shows after three of them.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use sidekicks_acp::{StopReason, ToolCall, ToolCallUpdate, ToolStatus, Update, Usage};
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
    ScriptedConversations::new(AGENT, events, move |turn: Turn| {
        let looping = turn.prompt().contains("loop");
        let answer = answers.fetch_add(1, Ordering::Relaxed) + 1;
        spawn(Box::pin(async move {
            if looping {
                fail_tools(turn).await;
            } else {
                stream(turn, ANSWER, usage(answer)).await;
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

/// Writes a short thought, reports `usage`, then writes `answer` chunk by chunk, then ends the
/// turn.
async fn stream(turn: Turn, answer: &str, usage: Usage) {
    if !turn.update(&Update::Thought("Let me look at the folder.".into()))
        || !turn.update(&Update::Usage(usage))
    {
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

    #[tokio::test(start_paused = true)]
    async fn the_demo_agent_streams_its_answer_then_ends_its_turn() {
        let events = Arc::new(Recorder::new());
        let service = demo(events.clone(), spawn());
        service.send("general", "Hello");
        tokio::time::sleep(Duration::from_secs(10)).await;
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
    async fn each_answer_reports_a_larger_usage() {
        let events = Arc::new(Recorder::new());
        let service = demo(events.clone(), spawn());
        service.send("general", "Hello");
        service.send("general", "Again");
        tokio::time::sleep(Duration::from_secs(20)).await;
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
