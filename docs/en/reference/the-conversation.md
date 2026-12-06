# Reference: the conversation

The centre of the window when a conversation is open: its messages, the permission cards, the line saying who answers, the context gauge, the banner of an agent going in circles, and the message box. The decisions are ADR 0008; the code is `sidekicks_ui::conversation` (the view) and `sidekicks_app::conversation` (the services it calls). Go reference: `ConversationPanel.svelte`, `Composer.svelte`, `MessageView.svelte`, `PermissionCard.svelte`.

## What is shown

| Element | What it shows |
| --- | --- |
| A message | Its author ("You", or the agent's name), a note next to it, its parts in order, the cards of the permissions its agent asked while writing it ([below](#permission-cards)), then how it ended. |
| The note | "waiting" for a message of the person waiting in the queue; while an answer is written, what it is doing: "thinking…" (no words yet, reasoning, or between two tools), "using a tool…", "writing…". |
| Parts | Text; the agent's reasoning, folded under "Reasoning"; a tool call as a card ([below](#tool-call-cards)); a plan, one step a line (✓ done, ⏵ in progress, ○ to do). |
| The ending line | "Answer stopped.", "Answer cut: the agent reached its length limit.", "Answer cut: the agent reached its maximum number of steps.", "The agent refused to answer.", "The answer ended with an error." followed by the error in plain words, what to do and the technical text folded ([error messages](error-messages.md)), or, under a message of the person dropped by Stop, "Message not sent (answer stopped)." Nothing for an answer that simply ended. |
| The turn line | "alice is answering… · 2 waiting" with a spinner, while a turn runs; announced as a status. |
| The context gauge | At the right of the turn line: "context: 27 % (53k / 200k)" and a bar, the share of the agent's context window (its conversation memory) already used, then the tokens used and the size of the window (`k` thousands, `M` millions). It is the gauge of the agent answering, or of the conversation's agent between two answers, and follows each `usage:changed` of that agent in this channel. Hidden until the agent reports a use, and whenever the size it reports is 0 (unknown). For a screen reader it is a progress indicator named "Context of alice", whose value is the same text and whose description is "Share of the agent's conversation memory already used". |
| The stuck banner | "alice is going in circles: 3 tools failed in a row." with a "■ Stop alice" button, while the answer being written ends with 3 or more failed tool calls in a row; announced as an alert. |
| The empty conversation | "Write your first message to alice." |

## Tool call cards

Each tool call of an answer is one card, created when the agent announces the call and changed in place by each of its updates (the same card, never a new row). Go reference: `ToolCallCard.svelte`, `tools.ts`.

| Part of the card | What it shows |
| --- | --- |
| The header | A mark and the status (○ waiting, ⏵ running, ✓ done, ✕ failed), the kind (Read, Edit, Delete, Move, Search, Command, Reasoning, Web, Mode, Tool), and the title the agent gave; without a title, the input, else the first file. Waiting and running are in the warning colour, done in the success colour; a failed call has its status and its border in the destructive colour. |
| Input | What the tool was given, as a person reads it: the command, the file, the address or the query found in the tool's input (`command`, `cmd`, `path`, `file_path`, `file`, `url`, `query`, `pattern`, `prompt`; a command given as a list of words is joined with spaces), else the whole input as indented JSON. |
| Change — *file* / New file — *file* | One per diff the call carries: the lines of the file, removed lines marked `-` on a destructive tint, added lines marked `+` on a success tint, unchanged lines marked with a space. Three unchanged lines are kept around each change; a longer run is replaced by "⋯ 12 unchanged lines". The fewest lines are marked changed (longest common subsequence) up to 4 000 000 cells (lines before × lines after, the lines shared at the start and the end set aside); past that, the middle is shown removed then added. At most 300 rows of a diff are shown, then "… N more lines not shown". |
| Output | What the tool gave back: the text of its content, else its raw output (a string as is, anything else as indented JSON). At most 200 lines and 20 000 characters are shown, then "… N more lines not shown". |

The header is the button of a disclosure: a click, Enter or Space folds and unfolds the details. **A card starts unfolded, and folded when its output is long: more than 20 lines or more than 2 000 characters** (`FOLD_AFTER_LINES`, `FOLD_AFTER_CHARS`). The rule is applied again as the output grows, until the person folds or unfolds the card: from then on it stays as they left it. Folded details are not built at all. For a screen reader the header is a button named "Command: Run the tests — done" (kind, title, status), with its expanded state; the status mark is hidden from it. Colours come from the theme tokens only.

What the agent sends becomes the card through `sidekicks-acp`: each `tool_call` and `tool_call_update` carries the kind, the status, the input (`rawInput`), the output (text content blocks, else `rawOutput`), the locations and the diffs (`ToolCallContent::Diff`: path, old text, new text; no old text is a new file). An update replaces only what it gives: the content it carries replaces the output and the diffs whole, as the protocol says. Terminal content (`ToolCallContent::Terminal`) is not shown yet.

## Permission cards

When an agent asks whether it may run a tool call, a card appears under the answer it is writing (a request that goes under no message shown is at the end of the list). It asks in plain words; the reasons behind it are in [the explanation](../explanation/permissions.md). Go reference: `PermissionCard.svelte`, `tools.ts`.

| Part of the card | What it shows |
| --- | --- |
| The sentence | What the agent wants to do, from the kind of the call: "alice wants to run a command", "… to read a file", "… to change a file", "… to delete a file", "… to move or rename a file", "… to search the files", "… to open a page on the internet", "… to think with a tool", "… to change how it works", else "… to use a tool". |
| The detail | The one thing to check: what the call was given, as a person reads it (the command, the file, the address, the query: the same reading as the input of a tool call card), else the first file it touches, else the agent's title. |
| The warning | "⚠ This may not be undoable: check before allowing." for a deletion, and for a command whose program (at the start, or after `;`, `&`, `|` or `(`, possibly under `sudo`) is `rm`, `rmdir`, `mv`, `dd`, `mkfs`, `shred`, `truncate`, `chmod`, `chown` or `git reset/clean/push`, or that overwrites a file with `>` (`2>&1`, `2>` and `&>` do not count). The list is short on purpose. |
| Insisting | "alice insists after 2 refusals. You can stop it." when the agent asks again after two refusals in the turn (`propose_stop()`). |
| The answers | One button per option the agent offers, under Sidekicks' words, whatever the agent calls it (its own label is the button's accessible description): "Allow once" (the strongest), "Always allow in this session", "Refuse for this session" (`reject_always`), "Refuse just this once" (`reject_once`), in that order. The plain refusal is "Refuse for this session" when the agent offers it, drawn stronger than "Refuse just this once"; without it, "Refuse just this once" is the plain refusal. |
| Stop | "■ Stop alice", at the end of the row: stops the answer (as the Stop of the message box) and cancels the request. Quiet until the agent insists, then in the destructive colour. |
| The outcome | Once answered, the buttons are gone and the card says how it ended: "Allowed once.", "Allowed for this session.", "Refused this time.", "Refused for this session.", or "Not answered: the answer was stopped." when Stop came first. |
| Technical details | Folded: the agent's title and the raw input (JSON) of the call. |

A request is answered once: the answer goes to the agent through the service (`answer_permission`), and a second click, or a click after Stop, is refused without effect. A waiting card has a border in the warning colour; an ended one has the ordinary border, its outcome in the success colour (allowed), the destructive colour (refused) or muted (not answered). For a screen reader, a waiting card is an alert named "Permission request: alice wants to run a command", and a group once it ended; its outcome is announced politely; every button is named by its words and reachable with Tab, and Enter or Space presses it. A view opened while a request waits shows its card (`permissions(channel)`).

## Markdown in answers

The text of an agent is Markdown, drawn as it streams (`sidekicks_ui::markdown`, built on `pulldown-cmark`: zgui has no Markdown component, ADR 0002 decision 3). The text of the person is shown as written.

| Markdown | Drawn as |
| --- | --- |
| Headings, paragraphs, **bold**, *italic*, ~~struck~~, `code` | CommonMark. |
| Lists, numbered lists, task lists (`- [x]`) | Bullets or numbers; ☑ and ☐ for the tasks. |
| Tables | A grid with a header row; a wide table scrolls sideways. |
| Quotes, rules | A bar at the left; a line. |
| Code blocks | A frame with the language above the code, in a fixed-width font, lines kept (a long line scrolls sideways). A fence not closed yet, while the answer is written, is already a code block, to the end of the text. |
| Colours of code | Go, Bash (`sh`, `shell`, `zsh`), YAML (`yml`), JSON, TypeScript (`ts`), JavaScript (`js`), Python (`py`), Rust (`rs`), Markdown (`md`) and TOML are coloured, light and dark, with the colours of the theme: keywords, strings, comments (in italics), numbers and constants, functions, types, properties. The grammars are in the application: nothing is downloaded. A block is plain text first and is recoloured once its fence is closed and its grammar is ready (highlighted off the interface thread with tree-sitter); a block still being written, or in another language, stays plain. |
| Raw HTML (`<b>`, `<script>`…) | Shown as text, never rendered. |
| Links | Underlined; a click, or Enter, follows it: a site (`https:`, `http:`, `mailto:`) opens in the system browser; a file of the agent (a path, relative or absolute, or a `file:` URL) is for the panel beside the conversation, which comes with #81 (nothing happens until then); a heading of the text (`#…`) and other schemes do nothing. |

The text is read again when it changes, once per frame at most; the blocks already written keep their elements, and only the block being written is rebuilt. Measured in the sandbox (Linux arm64, release build, 2026-12-06) with the demonstration answer repeated four times (2 784 bytes, 928 fragments) at 500 fragments a second, one frame every 1/60 s: 116 frames, mean 0.10 ms, p99 0.23 ms, max 0.24 ms per frame for parsing, rebuilding the block and flushing (layout and painting are not in the headless testkit; the Mac check covers them). Run it again with `cargo test -p sidekicks-ui --release --test markdown -- --ignored --nocapture`.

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
| `stop(channel)` | The answer ends as cancelled; the waiting messages are marked not sent; the permission requests waiting are cancelled. |
| `prompts(channel)` | The person's messages of the channel, oldest first, without consecutive repeats: what ↑ brings back. |
| `answer_permission(id, option)` | Gives the person's choice to the agent; refused (`NotPending`) when the request no longer waits, (`UnknownOption`) when it does not offer the option. |
| `permissions(channel)` | The permission requests of the channel still waiting, oldest first: the cards of a view opened late. |

The view then learns everything from `message:updated`, `message:delta`, `turn:changed`, `usage:changed`, `permission:requested` and `permission:resolved` (see [the events](events.md)).

## What is wired today

Until the channels reach real agents (#68), the only implementation is `ScriptedConversations`: one agent per channel, the queue and Stop of ADR 0008, the answer written by a script, which may ask permissions (`Turn::ask`). The tests of the view use it, and so does the demonstration agent: `SIDEKICKS_DEMO=1 cargo run` opens a conversation with an agent named `demo` that streams a fixed Markdown answer at 500 fragments a second and reports a context use that grows with each answer (18 000 tokens of 200 000, then 12 000 more each time); before its text, each answer edits `notes.md` (a card with a diff) and asks the permission to run the tests (a permission card offering the four answers); allowed, it runs them (a card whose 40 lines of output start folded); refused, the test card fails and the answer begins with "I did not run the tests, as you asked."; "Always allow" and "Refuse for this session" are remembered until the application quits, so it stops asking; Stop while it asks ends the answer; a message containing `loop` makes it call a tool that keeps failing, until Stop.
