// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Architecture rules of the workspace, checked on the real dependency graph.
//!
//! 1. Every crate of the workspace has a layer in [`LAYERS`]; a new crate must be placed there.
//! 2. A crate depends only on crates of a strictly lower layer (no upward edge, hence no cycle).
//! 3. `sidekicks-testkit` is a dev-dependency only.
//! 4. Only the interface crates ([`ZGUI_ALLOWED`]) reach zgui, directly or through another crate.
//! 5. Only the binary ([`RUNTIME_ALLOWED`]) enables tokio's runtime features ([`RUNTIME_FEATURES`])
//!    for its normal build (ADR 0006): the other crates may use `time`, `sync`… and enable the
//!    runtime in their dev-dependencies, for their tests. The rule reads the features each crate
//!    *declares*, not the unified build, where zgui and the binary turn the runtime on for all.
//!
//! The graph comes from `cargo metadata --locked --offline --filter-platform <host>`, so the test
//! needs no network: it reads the `Cargo.lock` and the sources cargo already downloaded to build
//! this test, for this machine's platform.
//!
//! Run it alone with `cargo test -p sidekicks-testkit --test layering`.

use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

use serde_json::Value;

/// The layer of each crate: a crate may depend only on crates of a lower layer.
/// It is the architecture of `docs/en/explanation/architecture.md` and of `docs/diagrams/crates.drawio`; change them together.
const LAYERS: &[(&str, u8)] = &[
    ("sidekicks-events", 0),
    ("sidekicks-config", 0),
    ("sidekicks-acp", 0),
    ("sidekicks-store", 0),
    ("sidekicks-workspace", 1),
    ("sidekicks-agents", 1),
    ("sidekicks-creator", 1),
    ("sidekicks-testkit", 1),
    ("sidekicks-channels", 2),
    ("sidekicks-lifecycle", 2),
    ("sidekicks-sbxcreate", 3),
    ("sidekicks-app", 4),
    ("sidekicks-ui", 5),
    ("sidekicks", 6),
];

/// The only crates allowed to depend on zgui (ADR 0002): the views and the binary.
const ZGUI_ALLOWED: &[&str] = &["sidekicks-ui", "sidekicks"];

const TESTKIT: &str = "sidekicks-testkit";

/// The only crates allowed to turn tokio's runtime on in their normal dependencies: the binary,
/// which owns the runtime (ADR 0006), and the testkit, a dev-dependency only (rule 3) whose fake
/// agent is a program of its own.
const RUNTIME_ALLOWED: &[&str] = &["sidekicks", TESTKIT];

/// The tokio features that build a runtime (`full` and `test-util` turn `rt` on).
const RUNTIME_FEATURES: &[&str] = &["rt", "rt-multi-thread", "full", "test-util"];

/// A dependency on tokio as a crate of the workspace declares it.
struct Declaration {
    package: String,
    kind: Kind,
    features: Vec<String>,
}

/// Kind of a dependency edge, as `cargo metadata` reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Normal,
    Build,
    Dev,
}

/// A package and the packages it depends on, by name.
#[derive(Default)]
struct Graph {
    members: BTreeSet<String>,
    edges: BTreeMap<String, BTreeSet<(String, Kind)>>,
}

impl Graph {
    fn add_edge(&mut self, from: &str, to: &str, kind: Kind) {
        self.edges
            .entry(from.to_owned())
            .or_default()
            .insert((to.to_owned(), kind));
    }

    fn dependencies(&self, package: &str) -> impl Iterator<Item = &(String, Kind)> {
        self.edges.get(package).into_iter().flatten()
    }
}

/// Reads the workspace graph from `cargo metadata`.
fn workspace_graph() -> Graph {
    graph_from_metadata(&metadata())
}

/// The output of `cargo metadata` for this machine's platform.
fn metadata() -> Value {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    // Only the dependencies of this machine's platform: the others (`wasi`, `windows-sys`…)
    // were never downloaded, and `--offline` cannot fetch them.
    let output = Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--locked", "--offline"])
        .args(["--filter-platform", &host_triple()])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("cargo metadata runs");
    assert!(
        output.status.success(),
        "cargo metadata failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("cargo metadata is JSON")
}

/// The target triple of this machine, from `rustc -vV` (`host: aarch64-apple-darwin`).
fn host_triple() -> String {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_owned());
    let output = Command::new(rustc).arg("-vV").output().expect("rustc runs");
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .expect("rustc -vV names the host")
        .to_owned()
}

fn graph_from_metadata(metadata: &Value) -> Graph {
    let names: BTreeMap<&str, &str> = metadata["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .map(|package| {
            (
                package["id"].as_str().expect("package id"),
                package["name"].as_str().expect("package name"),
            )
        })
        .collect();
    let name_of = |id: &Value| names[id.as_str().expect("an id")];

    let mut graph = Graph::default();
    for id in metadata["workspace_members"].as_array().expect("members") {
        graph.members.insert(name_of(id).to_owned());
    }
    for node in metadata["resolve"]["nodes"].as_array().expect("resolve") {
        let from = name_of(&node["id"]);
        for dependency in node["deps"].as_array().expect("deps") {
            let to = name_of(&dependency["pkg"]);
            for kind in dependency["dep_kinds"].as_array().expect("dep_kinds") {
                graph.add_edge(from, to, kind_of(&kind["kind"]));
            }
        }
    }
    graph
}

fn kind_of(kind: &Value) -> Kind {
    match kind.as_str() {
        None => Kind::Normal,
        Some("build") => Kind::Build,
        Some("dev") => Kind::Dev,
        Some(other) => panic!("unknown dependency kind {other}"),
    }
}

/// The dependencies on tokio the crates of the workspace declare, with their features.
fn tokio_declarations(metadata: &Value) -> Vec<Declaration> {
    let members: BTreeSet<&str> = metadata["workspace_members"]
        .as_array()
        .expect("members")
        .iter()
        .map(|id| id.as_str().expect("an id"))
        .collect();
    let mut found = Vec::new();
    for package in metadata["packages"].as_array().expect("packages") {
        if !members.contains(package["id"].as_str().expect("package id")) {
            continue;
        }
        for dependency in package["dependencies"].as_array().expect("dependencies") {
            if dependency["name"] != "tokio" {
                continue;
            }
            found.push(Declaration {
                package: package["name"].as_str().expect("package name").to_owned(),
                kind: kind_of(&dependency["kind"]),
                features: dependency["features"]
                    .as_array()
                    .expect("features")
                    .iter()
                    .map(|feature| feature.as_str().expect("a feature").to_owned())
                    .collect(),
            });
        }
    }
    found
}

/// One line per crate that turns tokio's runtime on outside its dev-dependencies (rule 5).
fn runtime_violations(declarations: &[Declaration], allowed: &[&str]) -> Vec<String> {
    declarations
        .iter()
        .filter(|declaration| {
            declaration.kind != Kind::Dev && !allowed.contains(&declaration.package.as_str())
        })
        .filter_map(|declaration| {
            let runtime: Vec<&str> = declaration
                .features
                .iter()
                .map(String::as_str)
                .filter(|feature| RUNTIME_FEATURES.contains(feature))
                .collect();
            (!runtime.is_empty()).then(|| {
                format!(
                    "{} enables tokio's runtime ({}) outside its dev-dependencies",
                    declaration.package,
                    runtime.join(", ")
                )
            })
        })
        .collect()
}

/// Returns one line per broken rule; empty when the graph follows the architecture.
fn violations(graph: &Graph, layers: &[(&str, u8)], zgui_allowed: &[&str]) -> Vec<String> {
    let layer_of: BTreeMap<&str, u8> = layers.iter().copied().collect();
    let mut found = Vec::new();

    for member in &graph.members {
        match layer_of.get(member.as_str()) {
            Some(&layer) => {
                for (dependency, kind) in graph.dependencies(member) {
                    found.extend(edge_violation(member, layer, dependency, *kind, &layer_of));
                }
            }
            None => found.push(format!("{member} has no layer in LAYERS")),
        }
        if !zgui_allowed.contains(&member.as_str())
            && let Some(path) = path_to_zgui(graph, member)
        {
            found.push(format!("{member} reaches zgui: {}", path.join(" -> ")));
        }
    }
    found
}

/// Checks one edge `member -> dependency` against the layers; third-party crates are not checked.
fn edge_violation(
    member: &str,
    layer: u8,
    dependency: &str,
    kind: Kind,
    layer_of: &BTreeMap<&str, u8>,
) -> Option<String> {
    let &dependency_layer = layer_of.get(dependency)?;
    if dependency == TESTKIT {
        return (kind != Kind::Dev)
            .then(|| format!("{member} depends on {TESTKIT} outside dev-dependencies"));
    }
    (dependency_layer >= layer).then(|| {
        format!("{member} (layer {layer}) depends on {dependency} (layer {dependency_layer})")
    })
}

/// Finds a chain from `start` to a `zgui*` package: through any direct dependency of `start`
/// (dev-dependencies included, a test must not need zgui either), then through normal and build
/// dependencies only.
fn path_to_zgui(graph: &Graph, start: &str) -> Option<Vec<String>> {
    let mut seen = BTreeSet::from([start.to_owned()]);
    let mut queue = std::collections::VecDeque::from([vec![start.to_owned()]]);
    while let Some(path) = queue.pop_front() {
        let current = path.last().expect("a path is never empty");
        let is_start = path.len() == 1;
        for (dependency, kind) in graph.dependencies(current) {
            if !is_start && *kind == Kind::Dev {
                continue;
            }
            let mut next = path.clone();
            next.push(dependency.clone());
            if dependency.starts_with("zgui") {
                return Some(next);
            }
            if seen.insert(dependency.clone()) {
                queue.push_back(next);
            }
        }
    }
    None
}

#[test]
fn the_workspace_follows_the_layering_rules() {
    let graph = workspace_graph();
    assert!(
        graph.members.contains("sidekicks"),
        "the graph lists the members"
    );
    let found = violations(&graph, LAYERS, ZGUI_ALLOWED);
    assert!(
        found.is_empty(),
        "architecture rules broken:\n{}",
        found.join("\n")
    );
}

#[test]
fn only_the_binary_enables_the_tokio_runtime() {
    let declarations = tokio_declarations(&metadata());
    assert!(
        declarations
            .iter()
            .any(|declaration| declaration.package == "sidekicks"),
        "the binary declares tokio"
    );
    let found = runtime_violations(&declarations, RUNTIME_ALLOWED);
    assert!(found.is_empty(), "ADR 0006 broken:\n{}", found.join("\n"));
}

#[test]
fn every_crate_in_layers_exists_in_the_workspace() {
    let graph = workspace_graph();
    for (name, _) in LAYERS {
        assert!(
            graph.members.contains(*name),
            "{name} is in LAYERS but not in the workspace"
        );
    }
}

// The rules themselves, on small hand-made graphs, so a rule that silently stopped matching
// anything would be noticed.

fn graph(members: &[&str], edges: &[(&str, &str, Kind)]) -> Graph {
    let mut graph = Graph {
        members: members.iter().map(|name| (*name).to_owned()).collect(),
        ..Graph::default()
    };
    for (from, to, kind) in edges {
        graph.add_edge(from, to, *kind);
    }
    graph
}

const TEST_LAYERS: &[(&str, u8)] = &[("low", 0), ("high", 1), (TESTKIT, 1), ("view", 2)];

#[test]
fn a_downward_dependency_is_accepted() {
    let graph = graph(&["low", "high"], &[("high", "low", Kind::Normal)]);
    assert_eq!(violations(&graph, TEST_LAYERS, &[]), Vec::<String>::new());
}

#[test]
fn an_upward_dependency_is_refused() {
    let graph = graph(&["low", "high"], &[("low", "high", Kind::Normal)]);
    assert_eq!(
        violations(&graph, TEST_LAYERS, &[]),
        ["low (layer 0) depends on high (layer 1)"]
    );
}

#[test]
fn a_dependency_within_the_same_layer_is_refused() {
    let graph = graph(&["high", TESTKIT], &[("high", "high", Kind::Build)]);
    assert_eq!(
        violations(&graph, TEST_LAYERS, &[]),
        ["high (layer 1) depends on high (layer 1)"]
    );
}

#[test]
fn an_upward_dev_dependency_is_refused_unless_it_is_the_testkit() {
    let graph = graph(
        &["low", "high", TESTKIT],
        &[("low", "high", Kind::Dev), ("low", TESTKIT, Kind::Dev)],
    );
    assert_eq!(
        violations(&graph, TEST_LAYERS, &[]),
        ["low (layer 0) depends on high (layer 1)"]
    );
}

#[test]
fn the_testkit_as_a_normal_dependency_is_refused() {
    let graph = graph(&["view", TESTKIT], &[("view", TESTKIT, Kind::Normal)]);
    assert_eq!(
        violations(&graph, TEST_LAYERS, &[]),
        ["view depends on sidekicks-testkit outside dev-dependencies"]
    );
}

#[test]
fn a_crate_without_a_layer_is_refused() {
    let graph = graph(&["stray"], &[]);
    assert_eq!(
        violations(&graph, TEST_LAYERS, &[]),
        ["stray has no layer in LAYERS"]
    );
}

#[test]
fn zgui_reached_through_a_third_party_crate_is_refused() {
    let graph = graph(
        &["low"],
        &[
            ("low", "widgets", Kind::Normal),
            ("widgets", "zgui-core", Kind::Normal),
        ],
    );
    assert_eq!(
        violations(&graph, TEST_LAYERS, &[]),
        ["low reaches zgui: low -> widgets -> zgui-core"]
    );
}

#[test]
fn zgui_in_a_direct_dev_dependency_is_refused() {
    let graph = graph(&["low"], &[("low", "zgui-testkit-view", Kind::Dev)]);
    assert_eq!(
        violations(&graph, TEST_LAYERS, &[]),
        ["low reaches zgui: low -> zgui-testkit-view"]
    );
}

#[test]
fn zgui_behind_a_dev_dependency_of_a_dependency_is_ignored() {
    // Cargo does not build the dev-dependencies of a dependency.
    let graph = graph(
        &["low"],
        &[
            ("low", "helper", Kind::Normal),
            ("helper", "zgui", Kind::Dev),
        ],
    );
    assert_eq!(violations(&graph, TEST_LAYERS, &[]), Vec::<String>::new());
}

#[test]
fn zgui_in_an_allowed_crate_is_accepted() {
    let graph = graph(&["view"], &[("view", "zgui", Kind::Normal)]);
    assert_eq!(
        violations(&graph, TEST_LAYERS, &["view"]),
        Vec::<String>::new()
    );
}

fn tokio(package: &str, kind: Kind, features: &[&str]) -> Declaration {
    Declaration {
        package: package.to_owned(),
        kind,
        features: features
            .iter()
            .map(|feature| (*feature).to_owned())
            .collect(),
    }
}

#[test]
fn a_domain_crate_may_use_timers_and_locks() {
    let declarations = [tokio("low", Kind::Normal, &["time", "sync", "process"])];
    assert_eq!(
        runtime_violations(&declarations, &["app"]),
        Vec::<String>::new()
    );
}

#[test]
fn a_domain_crate_that_enables_the_runtime_is_refused() {
    let declarations = [
        tokio("low", Kind::Normal, &["time", "rt"]),
        tokio("high", Kind::Build, &["full"]),
        tokio("view", Kind::Normal, &["rt-multi-thread", "test-util"]),
    ];
    assert_eq!(
        runtime_violations(&declarations, &["app"]),
        [
            "low enables tokio's runtime (rt) outside its dev-dependencies",
            "high enables tokio's runtime (full) outside its dev-dependencies",
            "view enables tokio's runtime (rt-multi-thread, test-util) outside its dev-dependencies",
        ]
    );
}

#[test]
fn the_runtime_in_dev_dependencies_or_in_an_allowed_crate_is_accepted() {
    let declarations = [
        tokio("low", Kind::Dev, &["rt", "macros", "test-util"]),
        tokio("app", Kind::Normal, &["rt-multi-thread"]),
    ];
    assert_eq!(
        runtime_violations(&declarations, &["app"]),
        Vec::<String>::new()
    );
}
