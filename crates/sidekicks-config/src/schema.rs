// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Validation against `schema/config.schema.json`, the contract shared with the Go version
//! (copied unchanged), and the translation of each violation into a located [`Problem`].

use std::sync::OnceLock;

use jsonschema::error::{TypeKind, ValidationErrorKind};
use jsonschema::{ValidationError, Validator};
use serde_json::Value;

use crate::locate::{Locator, display_path};
use crate::problem::{Problem, ProblemKind};

/// The JSON Schema of the configuration file (draft 2020-12), as the Go version ships it.
///
/// ```
/// let schema: serde_json::Value = serde_json::from_str(sidekicks_config::SCHEMA).unwrap();
/// assert_eq!(schema["required"], serde_json::json!(["version", "agents"]));
/// ```
pub const SCHEMA: &str = include_str!("../schema/config.schema.json");

/// The schema, parsed once.
fn schema() -> &'static Value {
    static SCHEMA_VALUE: OnceLock<Value> = OnceLock::new();
    SCHEMA_VALUE.get_or_init(|| serde_json::from_str(SCHEMA).expect("the embedded schema is JSON"))
}

/// The validator, compiled once.
fn validator() -> &'static Validator {
    static VALIDATOR: OnceLock<Validator> = OnceLock::new();
    VALIDATOR.get_or_init(|| {
        jsonschema::validator_for(schema()).expect("the embedded schema is a valid JSON Schema")
    })
}

/// Every violation of the schema by `document`, located in its text, in the order of the file.
pub(crate) fn problems(document: &Value, locator: &Locator<'_>) -> Vec<Problem> {
    let mut problems: Vec<Problem> = Vec::new();
    for error in validator().iter_errors(document) {
        for problem in translate(&error, locator) {
            if !problems.contains(&problem) {
                problems.push(problem);
            }
        }
    }
    problems.sort_by_key(|problem| (problem.line, problem.column));
    problems
}

/// The problems one violation stands for (one per key for unknown keys).
fn translate(error: &ValidationError<'_>, locator: &Locator<'_>) -> Vec<Problem> {
    let path: Vec<String> = error
        .instance_path()
        .to_string()
        .split('/')
        .skip(1)
        .map(|segment| segment.replace("~1", "/").replace("~0", "~"))
        .collect();
    let located_on_value = |kind| {
        let (line, column) = locator.value(&path);
        Problem {
            line,
            column,
            path: display_path(&path),
            kind,
        }
    };
    let located_on_key = |path: Vec<String>, kind| {
        let (line, column) = locator.key(&path);
        Problem {
            line,
            column,
            path: display_path(&path),
            kind,
        }
    };
    match error.kind() {
        ValidationErrorKind::AdditionalProperties { unexpected } => unexpected
            .iter()
            .map(|key| {
                let suggestion = suggestion(key, &allowed_keys(&path));
                let mut key_path = path.clone();
                key_path.push(key.clone());
                located_on_key(
                    key_path,
                    ProblemKind::UnknownKey {
                        key: key.clone(),
                        suggestion,
                    },
                )
            })
            .collect(),
        ValidationErrorKind::FalseSchema => {
            let key = path.last().cloned().unwrap_or_default();
            vec![located_on_key(path, ProblemKind::NotAllowedHere { key })]
        }
        _ => vec![located_on_value(value_kind(
            error,
            path.last().map(String::as_str),
        ))],
    }
}

/// The kind of a violation about a value; `key` is the key the value belongs to.
fn value_kind(error: &ValidationError<'_>, key: Option<&str>) -> ProblemKind {
    let value = error.instance();
    let text = written(value);
    match error.kind() {
        ValidationErrorKind::Required { property } => ProblemKind::MissingKey {
            key: written(property),
        },
        ValidationErrorKind::Pattern { .. } => match key {
            Some("stopIdleAgentsAfter") => ProblemKind::InvalidDuration { value: text },
            Some("workspacePath") => ProblemKind::NotAbsolute { value: text },
            _ => ProblemKind::InvalidName { value: text },
        },
        ValidationErrorKind::Enum { options } => ProblemKind::NotOneOf {
            value: text,
            choices: options
                .as_array()
                .map(|choices| choices.iter().map(written).collect())
                .unwrap_or_default(),
        },
        ValidationErrorKind::Constant { .. } => ProblemKind::UnknownVersion { value: text },
        ValidationErrorKind::Minimum { limit } => ProblemKind::TooSmall {
            value: text,
            minimum: limit.to_string(),
        },
        // `stopIdleAgentsAfter` has a maximum of 0: a number there can only be 0.
        ValidationErrorKind::Maximum { .. } if key == Some("stopIdleAgentsAfter") => {
            ProblemKind::InvalidDuration { value: text }
        }
        ValidationErrorKind::Maximum { limit } => ProblemKind::TooLarge {
            value: text,
            maximum: limit.to_string(),
        },
        ValidationErrorKind::Type { kind } => ProblemKind::WrongType {
            expected: match kind {
                TypeKind::Single(single) => single.to_string(),
                TypeKind::Multiple(set) => set
                    .iter()
                    .map(|one| one.to_string())
                    .collect::<Vec<_>>()
                    .join(" / "),
            },
        },
        ValidationErrorKind::UniqueItems => ProblemKind::DuplicateItem {
            value: first_duplicate(value).map(written).unwrap_or_default(),
        },
        ValidationErrorKind::MinLength { .. } => ProblemKind::Empty,
        ValidationErrorKind::MaxLength { limit } => ProblemKind::TooLong {
            maximum: limit.to_string(),
        },
        ValidationErrorKind::MinItems { .. } => ProblemKind::EmptyList,
        _ => ProblemKind::Other {
            detail: error.to_string(),
        },
    }
}

/// A value as a person wrote it: a text without quotes, anything else as JSON.
fn written(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// The first item of an array that appeared before.
fn first_duplicate(value: &Value) -> Option<&Value> {
    let items = value.as_array()?;
    items
        .iter()
        .enumerate()
        .find(|(index, item)| items[..*index].contains(item))
        .map(|(_, item)| item)
}

/// The keys the schema allows in the mapping at `path`, following `$ref`s, `items` and
/// `properties`; empty when the schema does not list them.
pub(crate) fn allowed_keys(path: &[String]) -> Vec<String> {
    let root = schema();
    let resolve = |mut node: &'static Value| {
        while let Some(reference) = node.get("$ref").and_then(Value::as_str) {
            match root.pointer(reference.trim_start_matches('#')) {
                Some(target) => node = target,
                None => break,
            }
        }
        node
    };
    let mut node = resolve(root);
    for segment in path {
        let next = if segment.parse::<usize>().is_ok() {
            node.get("items")
        } else {
            node.get("properties")
                .and_then(|properties| properties.get(segment))
        };
        match next {
            Some(next) => node = resolve(next),
            None => return Vec::new(),
        }
    }
    node.get("properties")
        .and_then(Value::as_object)
        .map(|properties| properties.keys().cloned().collect())
        .unwrap_or_default()
}

/// The allowed key closest to `unknown`, ignoring case, when it is at most 2 edits away (Go:
/// `suggestion`).
pub(crate) fn suggestion(unknown: &str, allowed: &[String]) -> Option<String> {
    let unknown = unknown.to_lowercase();
    allowed
        .iter()
        .map(|candidate| (levenshtein(&unknown, &candidate.to_lowercase()), candidate))
        .filter(|(distance, _)| *distance <= 2)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, candidate)| candidate.clone())
}

/// The number of one-character edits between `a` and `b`.
fn levenshtein(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (diagonal + usize::from(ca != *cb))
                .min(row[j] + 1)
                .min(above + 1);
            diagonal = above;
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locate::path;

    #[test]
    fn the_allowed_keys_follow_refs_and_items() {
        let agent = allowed_keys(&path(&["agents", "0"]));
        assert!(agent.contains(&"command".to_owned()), "{agent:?}");
        let lifecycle = allowed_keys(&path(&["agents", "3", "runtime", "lifecycle"]));
        assert_eq!(lifecycle.len(), 4, "{lifecycle:?}");
        assert_eq!(
            allowed_keys(&path(&["agents", "0", "env"])),
            Vec::<String>::new()
        );
        assert_eq!(allowed_keys(&path(&["nowhere"])), Vec::<String>::new());
    }

    #[test]
    fn the_suggestion_is_the_closest_key_within_two_edits() {
        let keys = path(&["name", "command", "args", "afterStop"]);
        assert_eq!(suggestion("comand", &keys).as_deref(), Some("command"));
        assert_eq!(suggestion("AfterStop", &keys).as_deref(), Some("afterStop"));
        assert_eq!(suggestion("arg", &keys).as_deref(), Some("args"));
        assert_eq!(suggestion("workspace", &keys), None);
    }

    #[test]
    fn levenshtein_counts_edits() {
        assert_eq!(levenshtein("kitten", "sitting"), 3);
        assert_eq!(levenshtein("", "abc"), 3);
        assert_eq!(levenshtein("é", "e"), 1);
    }

    #[test]
    fn the_first_duplicate_is_found() {
        let value = serde_json::json!(["a", "b", "a", "b"]);
        assert_eq!(first_duplicate(&value), Some(&serde_json::json!("a")));
        assert_eq!(first_duplicate(&serde_json::json!(["a"])), None);
    }
}
