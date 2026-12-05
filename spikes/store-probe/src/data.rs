//! Deterministic, realistic-looking messages: a few words of chat to a few hundred of answer.

use crate::Message;

const WORDS: &[&str] = &[
    "the", "agent", "channel", "message", "file", "run", "test", "build", "error", "config", "sandbox",
    "prompt", "answer", "folder", "write", "read", "list", "change", "commit", "review", "plan", "step",
    "result", "output", "stream", "session", "update", "version", "schema", "model", "token", "user",
    "terminal", "window", "button", "setting", "theme", "history", "search", "queue", "limit", "start",
    "stop", "idle", "log", "path", "key", "value", "name", "title", "icon", "command", "argument", "docker",
    "kit", "secret", "network", "policy", "allow", "deny", "report", "decision", "spike", "ticket",
];

pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
}

pub fn text(rng: &mut Rng, words: usize) -> String {
    let mut out = String::new();
    for i in 0..words {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(WORDS[(rng.next() % WORDS.len() as u64) as usize]);
    }
    out
}

/// A message of 5 to 250 words (about 30 to 1500 bytes; average about 420 bytes), authored by the
/// user or one of three agents.
pub fn message(rng: &mut Rng, ts_ms: u64) -> Message {
    let words = 5 + (rng.next() % 246) as usize;
    let author = ["user", "claude", "codex", "mm"][(rng.next() % 4) as usize];
    Message {
        id: ulid::Ulid::from_parts(ts_ms, rng.next() as u128 | ((rng.next() as u128) << 64)).to_string(),
        author: author.to_string(),
        text: text(rng, words),
        ts_ms,
    }
}
