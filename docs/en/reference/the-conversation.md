# Reference: the conversation

The centre of the window when a conversation is open: its messages, the line saying who answers, the banner of an agent going in circles, and the message box. The decisions are ADR 0008; the code is `sidekicks_ui::conversation` (the view) and `sidekicks_app::conversation` (the services it calls). Go reference: `ConversationPanel.svelte`, `Composer.svelte`, `MessageView.svelte`.

## What is shown

| Element | What it shows |
| --- | --- |
| A message | Its author ("You", or the agent's name), a note next to it, its parts in order, then how it ended. |
| The note | "waiting" for a message of the person waiting in the queue; while an answer is written, what it is doing: "thinking…" (no words yet, reasoning, or between two tools), "using a tool…", "writing…". |
| Parts | Text; the agent's reasoning, folded under "Reasoning"; a tool call on one line (title and status: waiting, running, done, failed; the cards come with #60); a plan, one step a line (✓ done, ⏵ in progress, ○ to do). |
| The ending line | "Answer stopped.", "Answer cut: the agent reached its length limit.", "Answer cut: the agent reached its maximum number of steps.", "The agent refused to answer.", "The answer ended with an error: …" (the agent's own words), or, under a message of the person dropped by Stop, "Message not sent (answer stopped)." Nothing for an answer that simply ended. |
| The turn line | "alice is answering… · 2 waiting" with a spinner, while a turn runs; announced as a status. |
| The stuck banner | "alice is going in circles: 3 tools failed in a row." with a "■ Stop alice" button, while the answer being written ends with 3 or more failed tool calls in a row; announced as an alert. |
| The empty conversation | "Write your first message to alice." |

## The message box

| Key or button | Effect |
| --- | --- |
| Enter, or Send | Sends the text (spaces around it removed; an empty text is not sent) and empties the box, which goes back to its first height. |
| Shift+Enter | Starts a new line. |
| ↑ with the caret on the first line | Brings back the previous message sent in this channel (the text being written is kept). |
| ↓ with the caret on the last line | Goes forward again, down to the text that was being written; nothing when it is already shown. |
| ■ Stop | Shown while an answer is written: stops it, and drops the messages waiting. |

The box grows with its text from about two lines to a third of the window, then scrolls. A message sent while an answer is written is not refused: it waits, and is answered when the turn ends (one turn at a time per channel).

## Following the answer

The list keeps to the bottom while an answer streams. Scrolling up stops that, so what is being read stays in place; coming back to the bottom (within 64 pixels) starts it again. Content growing under a list that has not moved never stops it.

## Speed

The view listens to the channel events through the bus bridge (`drain_events`), which merges everything that arrived between two frames: 500 fragments of an answer between two frames are one change of one text on screen (`tests/conversation.rs`, `a_stream_of_500_chunks_between_two_frames_is_one_update`). Each message has a signal of its own, so a fragment wakes only the message it belongs to.

## Services and events

| Call (`Conversations`) | Effect |
| --- | --- |
| `send(channel, text)` | The agent answers now, or after the turn being written. |
| `stop(channel)` | The answer ends as cancelled; the waiting messages are marked not sent. |
| `prompts(channel)` | The person's messages of the channel, oldest first, without consecutive repeats: what ↑ brings back. |

The view then learns everything from `message:updated`, `message:delta` and `turn:changed` (see [the events](events.md)).

## What is wired today

Until the channels reach real agents (#68), the only implementation is `ScriptedConversations`: one agent per channel, the queue and Stop of ADR 0008, the answer written by a script. The tests of the view use it, and so does the demonstration agent: `SIDEKICKS_DEMO=1 cargo run` opens a conversation with an agent named `demo` that streams a fixed Markdown answer at 500 fragments a second; a message containing `loop` makes it call a tool that keeps failing, until Stop.
