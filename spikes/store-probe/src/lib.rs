//! Probe of issue #20: the same history-store operations on three embedded engines.
//!
//! The operations are the ones the Go version's `internal/store` and the issues #65 (store), #66
//! (search) and #67 (import) need: append the messages of one turn atomically, read the last N
//! messages of a channel, read what came after a given message (the unseen-context rule), count,
//! search every message for a substring, and keep a few `value/<key>` entries (schema version).
//! Message ids are ULIDs, so the byte order of the keys is the order of the conversation.

use serde::{Deserialize, Serialize};

pub mod backends;
pub mod data;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub id: String,
    pub author: String,
    pub text: String,
    pub ts_ms: u64,
}

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;

/// Why a second opener was refused, when it is known to be the lock.
#[derive(Debug)]
pub enum OpenError {
    /// Another process holds the database.
    Locked(String),
    Other(String),
}

impl std::fmt::Display for OpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OpenError::Locked(m) => write!(f, "locked: {m}"),
            OpenError::Other(m) => write!(f, "{m}"),
        }
    }
}
impl std::error::Error for OpenError {}

pub trait Store: Sized {
    const NAME: &'static str;

    fn open(dir: &std::path::Path) -> std::result::Result<Self, OpenError>;

    /// Writes the messages of one turn in one atomic commit; with `durable`, they are on disk
    /// (fsync) when this returns.
    fn append(&mut self, channel: &str, messages: &[Message], durable: bool) -> Result<()>;

    /// The last `n` messages of the channel, oldest first.
    fn last(&self, channel: &str, n: usize) -> Result<Vec<Message>>;

    /// At most `limit` messages after `after_id` (exclusive), oldest first.
    fn after(&self, channel: &str, after_id: &str, limit: usize) -> Result<Vec<Message>>;

    fn count(&self, channel: &str) -> Result<usize>;

    /// Case-insensitive substring search over every message of every channel; returns the number
    /// of matches (bounded by `limit`).
    fn search(&self, needle: &str, limit: usize) -> Result<usize>;

    fn put_value(&mut self, key: &str, value: &str) -> Result<()>;
    fn get_value(&self, key: &str) -> Result<Option<String>>;

    /// Makes everything written so far durable.
    fn sync(&mut self) -> Result<()>;
}

pub fn msg_key(channel: &str, id: &str) -> Vec<u8> {
    format!("msg/{channel}/{id}").into_bytes()
}

pub fn channel_prefix(channel: &str) -> Vec<u8> {
    format!("msg/{channel}/").into_bytes()
}

/// The first key after every key that starts with `prefix` (`prefix` ends with `/`, so `0` follows).
pub fn prefix_end(prefix: &[u8]) -> Vec<u8> {
    let mut end = prefix.to_vec();
    *end.last_mut().expect("a prefix") += 1;
    end
}

pub fn matches(text: &str, needle_lower: &str) -> bool {
    text.to_lowercase().contains(needle_lower)
}
