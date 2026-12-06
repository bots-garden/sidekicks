// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Test helpers shared by the crates: a fake ACP agent, a wire-level agent and fake commands on
//! a temporary `PATH`.
//!
//! Used as a dev-dependency only; no crate depends on it for its normal build.
//!
//! - [`fake_agent`]: the path of the `fake-acp-agent` binary, scripted by the [`prompts`].
//! - [`odd_agent`]: a hand-written agent that answers any protocol version (the library's own
//!   agent side would normalise it).
//! - [`FakeCommands`]: shell scripts standing for `sbx` and other programs.
//!
//! Go reference: `internal/acp` tests, `internal/creator/creatortest`.

mod commands;
mod fake_agent;

pub use commands::FakeCommands;
pub use fake_agent::{fake_agent, odd_agent};

/// The prompts that script the fake agent. Any other text gives the full turn, in this order: a
/// thought (`Let me look.`), a message chunk (`Hello `), an unknown `session/update` kind, a
/// plan of one high-priority step (`List the files`, in progress), a tool call `t1` (`bash: ls`,
/// kind execute, pending), a permission request for it (kind execute, raw input
/// `{"command":"ls"}`, location `/workspace`, mm's four options `allow`, `allow_always`,
/// `reject`, `never`; its outcome is echoed in the next chunk, `world [permission: …]`), a `tool_call_update` completing `t1`, the plan again with
/// its step completed, a `usage_update` (53 000 of 200 000 tokens) and an
/// `available_commands_update` (`review`).
///
/// Each `session/new` opens a new session (`s1`, `s2`…); `session/cancel` ends only the turn of
/// the session it names.
///
/// ```
/// assert_eq!(sidekicks_testkit::prompts::HANG, "hang");
/// ```
pub mod prompts {
    /// The turn ends with a JSON-RPC error.
    pub const ERROR: &str = "error";
    /// The process exits with status 3 in the middle of the turn, after a line on stderr.
    pub const CRASH: &str = "crash";
    /// The answer is the agent's working directory.
    pub const CWD: &str = "cwd";
    /// A line on stderr, then the end of the turn.
    pub const STDERR: &str = "stderr";
    /// Three chunks, 100 ms apart.
    pub const SLOW: &str = "slow";
    /// One chunk (`thinking...`), then the turn waits for `session/cancel`.
    pub const HANG: &str = "hang";
    /// A permission request titled `wait`, then the turn waits for the answer or for
    /// `session/cancel`, whichever comes first.
    pub const PERMISSION_WAIT: &str = "permission-wait";
    /// A permission request titled `strict`, then the turn waits for its answer only, even
    /// after `session/cancel`, as a strict agent does; it ends `cancelled` when the answer is
    /// "cancelled", else `end_turn`.
    pub const PERMISSION_STRICT: &str = "permission-strict";
}
