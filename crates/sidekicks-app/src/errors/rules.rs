// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! [`explain`]: recognises a known failure in the text of an error.

use std::path::Path;

use super::{ErrorKind, Explanation};

/// The values of an explanation.
type Values = Vec<(&'static str, String)>;

/// A rule that recognises a failure from the text and its ASCII-lowercased copy (same byte
/// offsets), with the values its texts need.
type Recognise = fn(&str, &str) -> Option<(ErrorKind, Values)>;

/// One rule of the table.
enum Rule {
    /// The kind, when the lowercased text holds one of the phrases.
    Phrases(&'static [&'static str], ErrorKind),
    /// A rule that also reads values.
    Reads(Recognise),
}

impl Rule {
    fn recognise(&self, raw: &str, lower: &str) -> Option<(ErrorKind, Values)> {
        match self {
            Rule::Phrases(phrases, kind) => phrases
                .iter()
                .any(|phrase| lower.contains(phrase))
                .then(|| (*kind, Vec::new())),
            Rule::Reads(recognise) => recognise(raw, lower),
        }
    }
}

/// The rules, in order: the first that recognises the text wins, so the most specific come
/// first (an agent that stopped because its model server is unreachable is "unreachable").
const RULES: &[Rule] = &[
    Rule::Phrases(
        &["not signed in to docker", "not authenticated to docker"],
        ErrorKind::SbxNotSignedIn,
    ),
    Rule::Reads(unsupported_runtime),
    Rule::Reads(start_failure),
    Rule::Reads(sandbox_missing),
    Rule::Phrases(
        &[
            "acp protocol version",
            "agent client protocol other than version 1",
        ],
        ErrorKind::ProtocolRefused,
    ),
    Rule::Reads(no_answer),
    Rule::Phrases(
        &["authentication required", "auth_required"],
        ErrorKind::AuthRequired,
    ),
    Rule::Reads(limit_reached),
    Rule::Reads(unknown_agent),
    Rule::Phrases(
        &["was stopped while starting"],
        ErrorKind::StoppedWhileStarting,
    ),
    Rule::Phrases(&["sidekicks is quitting"], ErrorKind::ShuttingDown),
    Rule::Phrases(
        &[
            "connection refused",
            "econnrefused",
            "could not connect",
            "sbx policy log",
        ],
        ErrorKind::Unreachable,
    ),
    Rule::Phrases(
        &["the agent stopped", "its process ended"],
        ErrorKind::AgentStopped,
    ),
    Rule::Phrases(&["the agent reported an error"], ErrorKind::AgentReported),
];

/// Which known failure the text of an error is; [`ErrorKind::Unknown`] when it is none. The
/// text is kept as the explanation's detail.
///
/// ```
/// use sidekicks_app::errors::{ErrorKind, explain};
///
/// let explanation = explain("Sidekicks could not start `mm`: No such file or directory (os error 2)");
/// assert_eq!(explanation.kind(), ErrorKind::ProgramNotFound);
/// assert_eq!(explanation.value("program"), Some("mm"));
/// assert_eq!(explain("something odd").kind(), ErrorKind::Unknown);
/// ```
#[must_use]
pub fn explain(raw: &str) -> Explanation {
    let lower = raw.to_ascii_lowercase();
    let (kind, values) = RULES
        .iter()
        .find_map(|rule| rule.recognise(raw, &lower))
        .unwrap_or((ErrorKind::Unknown, Vec::new()));
    Explanation::new(kind, values, raw)
}

/// What a failed start of `program` is, from the lowercased `detail` of the system.
pub(super) fn start_kind(program: &str, detail: &str) -> (ErrorKind, Values) {
    let name = Path::new(program)
        .file_name()
        .map_or(program, |name| name.to_str().unwrap_or(program));
    if name == "sbx" {
        return (ErrorKind::SbxMissing, Vec::new());
    }
    let kind = if detail.contains("permission denied") {
        ErrorKind::ProgramNotExecutable
    } else if detail.contains("not found") || detail.contains("no such file") {
        ErrorKind::ProgramNotFound
    } else {
        ErrorKind::StartFailed
    };
    (kind, vec![("program", program.to_owned())])
}

/// The message of an agent whose runtime is not supported (`sidekicks_agents::unsupported_runtime`,
/// English or French): it names `runtime: type: sbx` and quotes the runtime.
fn unsupported_runtime(raw: &str, lower: &str) -> Option<(ErrorKind, Values)> {
    if !lower.contains("runtime: type: sbx") {
        return None;
    }
    let runtime = quoted(raw)?;
    Some((ErrorKind::UnsupportedRuntime, vec![("runtime", runtime)]))
}

/// "Sidekicks could not start `program`: why" (`AgentError::Start`).
fn start_failure(raw: &str, lower: &str) -> Option<(ErrorKind, Values)> {
    const START: &str = "could not start `";
    let at = lower.find(START)? + START.len();
    let (program, _) = raw[at..].split_once('`')?;
    Some(start_kind(program, &lower[at..]))
}

/// What `sbx` says of a sandbox that does not exist: `sandbox "milo" not found`.
fn sandbox_missing(raw: &str, lower: &str) -> Option<(ErrorKind, Values)> {
    const SANDBOX: &str = "sandbox";
    let missing = ["not found", "does not exist", "no such sandbox"];
    if !missing.iter().any(|phrase| lower.contains(phrase)) {
        return None;
    }
    let at = lower.find(SANDBOX)? + SANDBOX.len();
    let name = raw[at..]
        .trim_start_matches(|c: char| c.is_whitespace() || "\"'«:".contains(c))
        .split(|c: char| !(c.is_alphanumeric() || "._-".contains(c)))
        .next()
        .filter(|name| !name.is_empty() && !matches!(*name, "not" | "does"))?;
    Some((
        ErrorKind::SandboxMissing,
        vec![("sandbox", name.to_owned())],
    ))
}

/// "The agent did not answer within 30 seconds of its start" (the manager's start timeout).
fn no_answer(_raw: &str, lower: &str) -> Option<(ErrorKind, Values)> {
    let seconds = number_after(lower, "did not answer within ")?;
    Some((ErrorKind::NoAnswer, vec![("seconds", seconds)]))
}

/// "too many agents running: … the limit is 2" (`ManagerError::LimitReached`).
fn limit_reached(_raw: &str, lower: &str) -> Option<(ErrorKind, Values)> {
    if !lower.contains("too many agents running") {
        return None;
    }
    let limit = number_after(lower, "the limit is ")?;
    Some((ErrorKind::LimitReached, vec![("limit", limit)]))
}

/// "unknown agent: zoe" (`ManagerError::UnknownAgent`), or `no agent is called "zoe"`
/// (`EditError::UnknownAgent`).
fn unknown_agent(raw: &str, lower: &str) -> Option<(ErrorKind, Values)> {
    let agent = if let Some(at) = lower.find("no agent is called ") {
        quoted(&raw[at..])?
    } else {
        const UNKNOWN: &str = "unknown agent";
        let at = lower.find(UNKNOWN)? + UNKNOWN.len();
        raw[at..]
            .trim_start_matches([':', ' '])
            .split_whitespace()
            .next()?
            .to_owned()
    };
    Some((ErrorKind::UnknownAgent, vec![("agent", agent)]))
}

/// The digits right after `prefix` in `lower`.
fn number_after(lower: &str, prefix: &str) -> Option<String> {
    let at = lower.find(prefix)? + prefix.len();
    let digits: String = lower[at..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    (!digits.is_empty()).then_some(digits)
}

/// The first text between `"…"`, `« … »` or `` `…` `` in `text`.
fn quoted(text: &str) -> Option<String> {
    [('"', '"'), ('«', '»'), ('`', '`')]
        .iter()
        .find_map(|(open, close)| {
            let (_, rest) = text.split_once(*open)?;
            let (inside, _) = rest.split_once(*close)?;
            let inside = inside.trim();
            (!inside.is_empty()).then(|| inside.to_owned())
        })
}
