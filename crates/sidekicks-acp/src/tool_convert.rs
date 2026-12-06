// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The tool calls of the library's schema in Sidekicks' own types: kind, status, input, output,
//! locations and diffs.
//!
//! Go reference: `toolCallUpdate`, `contentText`, `diffs` and `locations` in
//! `internal/acp/session.go`, `mainDetail` in `frontend/src/lib/tools.ts`.

use std::path::PathBuf;

use agent_client_protocol::v1::schema::{
    self as acp, ContentBlock, ToolCallContent, ToolCallLocation, ToolCallStatus,
};
use serde_json::Value;

use crate::diff::Diff;
use crate::update::{ToolCall, ToolCallUpdate, ToolKind, ToolStatus};

/// The keys of a tool's input that say best what it works on, in order of preference.
const MAIN_KEYS: [&str; 9] = [
    "command",
    "cmd",
    "path",
    "file_path",
    "file",
    "url",
    "query",
    "pattern",
    "prompt",
];

pub(crate) fn tool_call(call: acp::ToolCall) -> ToolCall {
    let output = output(Some(&call.content), call.raw_output.as_ref()).unwrap_or_default();
    ToolCall {
        id: call.tool_call_id.0.to_string(),
        title: call.title,
        kind: tool_kind(call.kind),
        status: tool_status(call.status),
        input: call.raw_input.as_ref().and_then(input),
        output,
        locations: locations(call.locations),
        diffs: diffs(&call.content),
    }
}

pub(crate) fn tool_call_update(call: acp::ToolCallUpdate) -> ToolCallUpdate {
    let fields = call.fields;
    ToolCallUpdate {
        id: call.tool_call_id.0.to_string(),
        title: fields.title,
        kind: fields.kind.map(tool_kind),
        status: fields.status.map(tool_status),
        input: fields.raw_input.as_ref().and_then(input),
        output: output(fields.content.as_deref(), fields.raw_output.as_ref()),
        locations: fields.locations.map(locations),
        diffs: fields.content.as_deref().map(diffs),
    }
}

pub(crate) fn tool_kind(kind: acp::ToolKind) -> ToolKind {
    match kind {
        acp::ToolKind::Read => ToolKind::Read,
        acp::ToolKind::Edit => ToolKind::Edit,
        acp::ToolKind::Delete => ToolKind::Delete,
        acp::ToolKind::Move => ToolKind::Move,
        acp::ToolKind::Search => ToolKind::Search,
        acp::ToolKind::Execute => ToolKind::Execute,
        acp::ToolKind::Think => ToolKind::Think,
        acp::ToolKind::Fetch => ToolKind::Fetch,
        acp::ToolKind::SwitchMode => ToolKind::SwitchMode,
        // `Other`, and any kind a later version adds.
        _ => ToolKind::Other,
    }
}

pub(crate) fn tool_status(status: ToolCallStatus) -> ToolStatus {
    match status {
        ToolCallStatus::InProgress => ToolStatus::InProgress,
        ToolCallStatus::Completed => ToolStatus::Completed,
        ToolCallStatus::Failed => ToolStatus::Failed,
        // `Pending`, and any status a later version adds: not known to be running.
        _ => ToolStatus::Pending,
    }
}

/// What a tool was given, as a person reads it: the value of its main key (a command given as a
/// list of words is joined with spaces), else the input as indented JSON; `None` for no input.
pub(crate) fn input(raw: &Value) -> Option<String> {
    match raw {
        Value::Null => None,
        Value::String(text) => Some(text.clone()),
        Value::Object(map) if map.is_empty() => None,
        Value::Object(map) => MAIN_KEYS
            .iter()
            .find_map(|key| map.get(*key).and_then(words))
            .or_else(|| serde_json::to_string_pretty(raw).ok()),
        _ => serde_json::to_string_pretty(raw).ok(),
    }
}

/// A string, or a list of strings joined with spaces.
fn words(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Array(items) => items
            .iter()
            .map(|item| item.as_str())
            .collect::<Option<Vec<_>>>()
            .map(|words| words.join(" ")),
        _ => None,
    }
}

/// The text a tool gave back: the text blocks of its content, one after the other; else its raw
/// output (a string as is, anything else as indented JSON). `None` when neither is given, so an
/// update without them leaves the output as it was.
fn output(content: Option<&[ToolCallContent]>, raw: Option<&Value>) -> Option<String> {
    let text = content.map(|content| {
        content
            .iter()
            .filter_map(|item| match item {
                ToolCallContent::Content(content) => match &content.content {
                    ContentBlock::Text(text) => Some(text.text.as_str()),
                    _ => None,
                },
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    });
    let raw = raw.filter(|raw| !raw.is_null()).map(|raw| match raw {
        Value::String(text) => text.clone(),
        _ => serde_json::to_string_pretty(raw).unwrap_or_default(),
    });
    match (text, raw) {
        (Some(text), _) if !text.is_empty() => Some(text),
        (_, Some(raw)) => Some(raw),
        (text, None) => text,
    }
}

fn diffs(content: &[ToolCallContent]) -> Vec<Diff> {
    content
        .iter()
        .filter_map(|item| match item {
            ToolCallContent::Diff(diff) => Some(Diff {
                path: diff.path.clone(),
                old_text: diff.old_text.clone(),
                new_text: diff.new_text.clone(),
            }),
            _ => None,
        })
        .collect()
}

fn locations(locations: Vec<ToolCallLocation>) -> Vec<PathBuf> {
    locations
        .into_iter()
        .map(|location| location.path)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn call(value: Value) -> ToolCall {
        tool_call(serde_json::from_value(value).expect("a tool call of the schema"))
    }

    fn update(value: Value) -> ToolCallUpdate {
        tool_call_update(serde_json::from_value(value).expect("an update of the schema"))
    }

    #[test]
    fn an_edit_brings_its_input_its_locations_and_its_diff() {
        let call = call(json!({
            "toolCallId": "t1", "title": "Edit notes.md", "kind": "edit", "status": "in_progress",
            "rawInput": {"file_path": "/w/notes.md", "old_string": "a", "new_string": "b"},
            "locations": [{"path": "/w/notes.md", "line": 3}],
            "content": [
                {"type": "diff", "path": "/w/notes.md", "oldText": "a", "newText": "b"},
                {"type": "content", "content": {"type": "text", "text": "Edited."}}
            ]
        }));
        assert_eq!(
            (call.kind, call.status),
            (ToolKind::Edit, ToolStatus::InProgress)
        );
        assert_eq!(call.input.as_deref(), Some("/w/notes.md"));
        assert_eq!(call.locations, [PathBuf::from("/w/notes.md")]);
        assert_eq!(call.diffs, [Diff::new("/w/notes.md", Some("a"), "b")]);
        assert_eq!(call.output, "Edited.");
    }

    #[test]
    fn a_diff_without_old_text_is_a_new_file() {
        let call = call(json!({
            "toolCallId": "t1", "title": "Write",
            "content": [{"type": "diff", "path": "/w/new.md", "newText": "hello"}]
        }));
        assert!(call.diffs[0].is_new_file());
        assert_eq!(call.input, None);
        assert_eq!(call.output, "");
    }

    #[test]
    fn the_input_is_its_main_detail_or_its_json() {
        assert_eq!(
            input(&json!({"command": ["bash", "-lc", "ls"], "cwd": "/w"})).as_deref(),
            Some("bash -lc ls")
        );
        assert_eq!(input(&json!("ls -la")).as_deref(), Some("ls -la"));
        assert_eq!(input(&json!({})), None);
        assert_eq!(input(&Value::Null), None);
        assert_eq!(input(&json!({"a": 1})).as_deref(), Some("{\n  \"a\": 1\n}"));
    }

    #[test]
    fn the_output_is_the_text_of_the_content_else_the_raw_output() {
        let call = call(json!({
            "toolCallId": "t1", "title": "ls",
            "content": [
                {"type": "content", "content": {"type": "text", "text": "a"}},
                {"type": "content", "content": {"type": "text", "text": "b"}}
            ],
            "rawOutput": "ignored"
        }));
        assert_eq!(call.output, "a\nb");
        let update = update(json!({"toolCallId": "t1", "rawOutput": {"exit": 1}}));
        assert_eq!(update.output.as_deref(), Some("{\n  \"exit\": 1\n}"));
        assert_eq!(update.diffs, None, "no content: the diffs stay");
    }

    #[test]
    fn an_update_without_content_changes_neither_output_nor_diffs() {
        let update = update(json!({"toolCallId": "t1", "status": "completed"}));
        assert_eq!(update.status, Some(ToolStatus::Completed));
        assert_eq!(
            (update.input, update.output, update.locations, update.diffs),
            (None, None, None, None)
        );
    }

    #[test]
    fn an_update_with_content_replaces_output_and_diffs() {
        let update = update(json!({
            "toolCallId": "t1", "status": "failed",
            "content": [{"type": "content", "content": {"type": "text", "text": "boom"}}]
        }));
        assert_eq!(update.status, Some(ToolStatus::Failed));
        assert_eq!(update.output.as_deref(), Some("boom"));
        assert_eq!(update.diffs, Some(Vec::new()));
    }
}
