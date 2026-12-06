// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The file is reloaded after each save, once per burst of events (#35).

mod common;

use std::fs;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use common::{TempDir, environment};
use sidekicks_config::{ConfigWatcher, Reloaded};

const DELAY: Duration = Duration::from_millis(100);
/// Generous: file events can be slow on a busy machine.
const PATIENCE: Duration = Duration::from_secs(10);

fn watch(path: &std::path::Path) -> (ConfigWatcher, Receiver<Reloaded>) {
    let (sender, receiver) = mpsc::channel();
    let watcher = ConfigWatcher::start_with_delay(path, environment(), DELAY, move |reloaded| {
        let _ = sender.send(reloaded);
    })
    .unwrap();
    (watcher, receiver)
}

fn agent_names(reloaded: Reloaded) -> Vec<String> {
    reloaded
        .unwrap()
        .agents
        .into_iter()
        .map(|agent| agent.name)
        .collect()
}

#[test]
fn a_save_reloads_the_file() {
    let folder = TempDir::new();
    let path = folder.path().join("config.yaml");
    fs::write(&path, "version: 1\nagents: []\n").unwrap();
    let (watcher, changes) = watch(&path);
    assert_eq!(watcher.path(), path);

    fs::write(
        &path,
        "version: 1\nagents:\n  - {name: alice, command: mm}\n",
    )
    .unwrap();
    assert_eq!(
        agent_names(changes.recv_timeout(PATIENCE).unwrap()),
        ["alice"]
    );
}

#[test]
fn a_burst_of_writes_gives_one_reload() {
    let folder = TempDir::new();
    let path = folder.path().join("config.yaml");
    fs::write(&path, "version: 1\nagents: []\n").unwrap();
    let (_watcher, changes) = watch(&path);

    for name in ["a", "b", "c"] {
        fs::write(
            &path,
            format!("version: 1\nagents:\n  - {{name: {name}, command: mm}}\n"),
        )
        .unwrap();
    }
    assert_eq!(agent_names(changes.recv_timeout(PATIENCE).unwrap()), ["c"]);
    assert!(changes.recv_timeout(DELAY * 5).is_err(), "one reload only");
}

#[test]
fn a_save_by_rename_is_seen() {
    let folder = TempDir::new();
    let path = folder.path().join("config.yaml");
    fs::write(&path, "version: 1\nagents: []\n").unwrap();
    let (_watcher, changes) = watch(&path);

    let temporary = folder.path().join("config.yaml.tmp");
    fs::write(
        &temporary,
        "version: 1\nagents:\n  - {name: bob, command: mm}\n",
    )
    .unwrap();
    fs::rename(&temporary, &path).unwrap();
    assert_eq!(
        agent_names(changes.recv_timeout(PATIENCE).unwrap()),
        ["bob"]
    );
}

#[test]
fn an_invalid_save_reports_its_problems() {
    let folder = TempDir::new();
    let path = folder.path().join("config.yaml");
    fs::write(&path, "version: 1\nagents: []\n").unwrap();
    let (_watcher, changes) = watch(&path);

    fs::write(
        &path,
        "version: 1\nagents:\n  - {name: alice, comand: mm}\n",
    )
    .unwrap();
    let error = changes.recv_timeout(PATIENCE).unwrap().unwrap_err();
    assert!(!error.problems().is_empty(), "{error}");
    assert_eq!(error.problems()[0].line, 3);
}

#[test]
fn other_files_of_the_folder_are_ignored() {
    let folder = TempDir::new();
    let path = folder.path().join("config.yaml");
    fs::write(&path, "version: 1\nagents: []\n").unwrap();
    let (_watcher, changes) = watch(&path);

    fs::write(folder.path().join("layout.json"), "{}").unwrap();
    assert!(changes.recv_timeout(DELAY * 5).is_err());
}

#[test]
fn nothing_is_reported_once_the_watcher_is_dropped() {
    let folder = TempDir::new();
    let path = folder.path().join("config.yaml");
    fs::write(&path, "version: 1\nagents: []\n").unwrap();
    let (watcher, changes) = watch(&path);
    drop(watcher);

    fs::write(
        &path,
        "version: 1\nagents:\n  - {name: alice, command: mm}\n",
    )
    .unwrap();
    // The callback (and its sender) is gone with the watcher.
    assert!(matches!(
        changes.recv_timeout(DELAY * 5),
        Err(mpsc::RecvTimeoutError::Disconnected)
    ));
}

#[test]
fn a_missing_folder_cannot_be_watched() {
    let folder = TempDir::new();
    let path = folder.path().join("nowhere/config.yaml");
    assert!(ConfigWatcher::start(&path, environment(), |_| {}).is_err());
}
