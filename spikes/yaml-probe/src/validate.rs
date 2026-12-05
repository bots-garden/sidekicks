//! Validating a configuration against the JSON Schema and naming the line and the key.

use std::str::FromStr;

use jsonschema::error::ValidationErrorKind;
use serde_json::Value;
use yaml_edit::{Document, YamlNode};

pub const SCHEMA: &str = include_str!("../fixtures/config.schema.json");

#[derive(Debug, Clone, PartialEq)]
pub struct Problem {
    /// 1-based line and column of the key (or of the value) the problem is about.
    pub line: usize,
    pub column: usize,
    /// JSON pointer of the value, `/agents/0/command`.
    pub path: String,
    pub message: String,
    pub hint: Option<String>,
}

fn position(text: &str, offset: usize) -> (usize, usize) {
    let before = &text[..offset.min(text.len())];
    let line = before.matches('\n').count() + 1;
    let column = before.rsplit('\n').next().map_or(0, |l| l.chars().count()) + 1;
    (line, column)
}

fn segments(pointer: &str) -> Vec<String> {
    pointer
        .split('/')
        .skip(1)
        .map(|s| s.replace("~1", "/").replace("~0", "~"))
        .collect()
}

/// The node a pointer designates, or the deepest one that exists.
fn locate(root: &YamlNode, path: &[String]) -> YamlNode {
    let mut node = root.clone();
    for segment in path {
        let next = if let Some(mapping) = node.as_mapping() {
            mapping.get(segment.as_str())
        } else if let Some(sequence) = node.as_sequence() {
            segment.parse::<usize>().ok().and_then(|i| sequence.get(i))
        } else {
            None
        };
        match next {
            Some(next) => node = next,
            None => break,
        }
    }
    node
}

/// Offset of the key `key` inside the mapping `node`, when it has one.
fn key_offset(node: &YamlNode, key: &str) -> Option<usize> {
    let entry = node.as_mapping()?.find_entry_by_key(key)?;
    Some(entry.key_node()?.byte_range().start as usize)
}

/// The keys a schema allows at `path`, following `$ref`s.
fn allowed_keys(schema: &Value, path: &[String]) -> Vec<String> {
    fn resolve<'a>(root: &'a Value, mut node: &'a Value) -> &'a Value {
        while let Some(reference) = node.get("$ref").and_then(Value::as_str) {
            node = root
                .pointer(reference.trim_start_matches('#'))
                .unwrap_or(node);
        }
        node
    }
    let mut node = resolve(schema, schema);
    for segment in path {
        let next = if segment.parse::<usize>().is_ok() {
            node.get("items")
        } else {
            node.get("properties").and_then(|p| p.get(segment))
        };
        match next {
            Some(next) => node = resolve(schema, next),
            None => return vec![],
        }
    }
    node.get("properties")
        .and_then(Value::as_object)
        .map(|p| p.keys().cloned().collect())
        .unwrap_or_default()
}

fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut previous = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let current = row[j + 1];
            row[j + 1] = (previous + usize::from(ca != *cb))
                .min(row[j] + 1)
                .min(row[j + 1] + 1);
            previous = current;
        }
    }
    row[b.len()]
}

fn suggestion(unknown: &str, allowed: &[String]) -> Option<String> {
    allowed
        .iter()
        .map(|candidate| (distance(unknown, candidate), candidate))
        .filter(|(d, _)| *d <= 2)
        .min_by_key(|(d, _)| *d)
        .map(|(_, candidate)| candidate.clone())
}

/// Every problem of `content`: syntax first, then the schema.
pub fn validate(content: &str) -> Vec<Problem> {
    let syntax = |line, column, message: String| Problem {
        line,
        column,
        path: String::new(),
        message,
        hint: None,
    };

    let value: Value = match serde_yaml_ng::from_str(content) {
        Ok(value) => value,
        Err(error) => {
            let (line, column) = error.location().map_or((1, 1), |l| (l.line(), l.column()));
            return vec![syntax(line, column, error.to_string())];
        }
    };
    let document = match Document::from_str(content) {
        Ok(document) => document,
        Err(error) => return vec![syntax(1, 1, error.to_string())],
    };
    let Some(root) = document.as_mapping().map(|m| YamlNode::Mapping(m.clone())) else {
        return vec![syntax(
            1,
            1,
            "the configuration is not a YAML mapping".into(),
        )];
    };

    let schema: Value = serde_json::from_str(SCHEMA).expect("the schema is valid JSON");
    let validator = jsonschema::validator_for(&schema).expect("the schema is valid");

    let mut problems = Vec::new();
    for error in validator.iter_errors(&value) {
        let pointer = error.instance_path().to_string();
        let path = segments(&pointer);
        let node = locate(&root, &path);
        match error.kind() {
            ValidationErrorKind::AdditionalProperties { unexpected } => {
                let allowed = allowed_keys(&schema, &path);
                for key in unexpected {
                    let offset =
                        key_offset(&node, key).unwrap_or_else(|| node.byte_range().start as usize);
                    let (line, column) = position(content, offset);
                    problems.push(Problem {
                        line,
                        column,
                        path: format!("{pointer}/{key}"),
                        message: format!("unknown key `{key}`"),
                        hint: suggestion(key, &allowed).map(|s| format!("did you mean `{s}`?")),
                    });
                }
            }
            _ => {
                let (line, column) = position(content, node.byte_range().start as usize);
                problems.push(Problem {
                    line,
                    column,
                    path: pointer,
                    message: error.to_string(),
                    hint: None,
                });
            }
        }
    }
    problems.sort_by_key(|p| (p.line, p.column));
    problems
}
