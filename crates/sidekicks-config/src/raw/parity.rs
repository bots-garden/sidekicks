// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The strict model and `schema/config.schema.json` allow the same keys, at every level.
//!
//! For each object of the schema (`properties`, followed through `$ref`, `items` and nested
//! properties), the test puts an unknown key at that place in a file holding every key
//! (`tests/fixtures/model/every-key.yaml`): the model must refuse it, and its error lists the keys
//! it knows there, which must be the keys of the schema. The fixture must hold every schema key,
//! so the model is also shown to accept each of them.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

use super::RawConfig;
use crate::problem::ProblemKind;
use crate::yaml;

const SCHEMA: &str = include_str!("../../schema/config.schema.json");
const EVERY_KEY: &str = include_str!("../../tests/fixtures/model/every-key.yaml");
const UNKNOWN: &str = "zz-not-a-key";

/// A step from a value to the one inside it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Step {
    Key(String),
    Item,
}

/// The node `node` designates once its `$ref`s are followed.
fn resolve<'a>(schema: &'a Value, mut node: &'a Value) -> &'a Value {
    while let Some(reference) = node.get("$ref").and_then(Value::as_str) {
        node = schema
            .pointer(reference.trim_start_matches('#'))
            .expect("every $ref of the schema points somewhere");
    }
    node
}

/// Every object of the schema with properties: where it is, and its keys.
fn schema_objects(
    schema: &Value,
    node: &Value,
    at: &[Step],
    found: &mut BTreeMap<Vec<Step>, BTreeSet<String>>,
) {
    let node = resolve(schema, node);
    if let Some(properties) = node.get("properties").and_then(Value::as_object) {
        found.insert(at.to_vec(), properties.keys().cloned().collect());
        for (key, property) in properties {
            let mut next = at.to_vec();
            next.push(Step::Key(key.clone()));
            schema_objects(schema, property, &next, found);
        }
    }
    if let Some(items) = node.get("items") {
        let mut next = at.to_vec();
        next.push(Step::Item);
        schema_objects(schema, items, &next, found);
    }
}

/// Every value of `root` at `at` (an `Item` step goes into every element).
fn values_at<'a>(root: &'a Value, at: &[Step]) -> Vec<&'a Value> {
    let Some((step, rest)) = at.split_first() else {
        return vec![root];
    };
    match (step, root) {
        (Step::Key(key), Value::Object(map)) => map
            .get(key)
            .map(|value| values_at(value, rest))
            .unwrap_or_default(),
        (Step::Item, Value::Array(items)) => items
            .iter()
            .flat_map(|item| values_at(item, rest))
            .collect(),
        _ => Vec::new(),
    }
}

/// The first mapping of `root` at `at`, to add a key to.
fn first_object_at<'a>(root: &'a mut Value, at: &[Step]) -> &'a mut Map<String, Value> {
    let mut node = root;
    for step in at {
        node = match (step, node) {
            (Step::Key(key), Value::Object(map)) => map.get_mut(key).expect("present"),
            (Step::Item, Value::Array(items)) => items.first_mut().expect("not empty"),
            (step, _) => panic!("the fixture has no {step:?} here"),
        };
    }
    node.as_object_mut().expect("a mapping")
}

/// The keys the model says it knows, from its `unknown field` error.
fn model_keys(document: &Value) -> BTreeSet<String> {
    let text = serde_json::to_string(document).expect("JSON");
    let problem = yaml::read::<RawConfig>(&text).expect_err("the unknown key is refused");
    let ProblemKind::Syntax { detail } = problem.kind else {
        panic!("not a syntax problem: {problem:?}");
    };
    let expected = detail
        .split_once("expected one of ")
        .unwrap_or_else(|| panic!("not an unknown-field error: {detail}"))
        .1;
    expected.split(", ").map(str::to_owned).collect()
}

#[test]
fn the_model_and_the_schema_allow_the_same_keys() {
    let schema: Value = serde_json::from_str(SCHEMA).expect("the schema is JSON");
    let every_key: Value = yaml::read(EVERY_KEY).expect("the fixture is YAML");
    yaml::read::<RawConfig>(EVERY_KEY).expect("the model accepts every key of the schema");

    let mut objects = BTreeMap::new();
    schema_objects(&schema, &schema, &[], &mut objects);
    assert!(objects.len() >= 8, "objects found: {objects:?}");

    for (at, schema_keys) in &objects {
        let written: BTreeSet<String> = values_at(&every_key, at)
            .into_iter()
            .filter_map(Value::as_object)
            .flat_map(|map| map.keys().cloned())
            .collect();
        assert_eq!(&written, schema_keys, "the fixture misses keys at {at:?}");

        let mut document = every_key.clone();
        first_object_at(&mut document, at).insert(UNKNOWN.into(), Value::Null);
        assert_eq!(
            &model_keys(&document),
            schema_keys,
            "the model and the schema differ at {at:?}"
        );
    }
}
