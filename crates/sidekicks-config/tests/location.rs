// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Issue #34: where the configuration is, the default file, and the preferences that remember
//! the files opened. Every test gives its own folders: the real home is never touched.

mod common;

use std::path::{Path, PathBuf};

use common::TempDir;
use sidekicks_config::{
    Config, DEFAULT_CONTENT, Environment, LocationError, MAX_RECENT, Preferences, PreferencesStore,
    Source, default_path, ensure_default, locate,
};

fn environment(config_dir: &Path) -> Environment {
    Environment::default()
        .with_home("/home/me")
        .with_config_dir(config_dir)
}

#[test]
fn the_four_sources_come_in_the_go_order() {
    let base = environment(Path::new("/c"));
    let with_variable = base.clone().with_config_variable("/b.yaml");
    let default = PathBuf::from("/c/sidekicks/config.yaml");
    let cases = [
        (
            Some("/a.yaml"),
            &with_variable,
            Some("/c.yaml"),
            ("/a.yaml".into(), Source::Flag),
        ),
        (
            None,
            &with_variable,
            Some("/c.yaml"),
            ("/b.yaml".into(), Source::Environment),
        ),
        (
            None,
            &base,
            Some("/c.yaml"),
            ("/c.yaml".into(), Source::LastOpened),
        ),
        (None, &base, None, (default, Source::Default)),
    ];
    for (flag, environment, last, (path, source)) in cases {
        let chosen = locate(flag.map(Path::new), last.map(Path::new), environment).unwrap();
        assert_eq!(
            (chosen.path, chosen.source),
            (path, source),
            "{flag:?} {last:?}"
        );
    }
}

#[test]
fn empty_values_count_as_absent() {
    let environment = environment(Path::new("/c")).with_config_variable("");
    let chosen = locate(Some(Path::new("")), Some(Path::new("")), &environment).unwrap();
    assert_eq!(chosen.source, Source::Default);
}

#[test]
fn given_paths_are_made_absolute() {
    let environment = environment(Path::new("/c"));
    let chosen = locate(Some(Path::new("~/team/config.yaml")), None, &environment).unwrap();
    assert_eq!(chosen.path, Path::new("/home/me/team/config.yaml"));

    let chosen = locate(Some(Path::new("team/../config.yaml")), None, &environment).unwrap();
    assert_eq!(
        chosen.path,
        std::env::current_dir().unwrap().join("config.yaml")
    );
}

#[test]
fn without_a_configuration_folder_the_default_cannot_be_chosen() {
    let error = locate(None, None, &Environment::default()).unwrap_err();
    assert!(matches!(error, LocationError::NoConfigFolder), "{error}");
    // A given file needs no folder.
    assert!(locate(Some(Path::new("/a.yaml")), None, &Environment::default()).is_ok());
}

#[test]
fn the_default_path_ends_with_sidekicks_config() {
    let path = default_path(&environment(Path::new("/c"))).unwrap();
    assert!(
        path.ends_with("sidekicks/config.yaml"),
        "{}",
        path.display()
    );
    assert_eq!(default_path(&Environment::default()), None);
}

#[test]
fn the_default_file_is_created_once_valid_and_commented_in_english() {
    let folder = TempDir::new();
    let environment = environment(folder.path());
    let location = locate(None, None, &environment).unwrap();
    assert!(ensure_default(&location.path).unwrap());

    let config = Config::load(&location.path, &environment).unwrap();
    assert_eq!(config.agents.len(), 0);
    assert_eq!(config.channels[0].name, "general");
    assert_eq!(config.warnings, []);
    assert!(DEFAULT_CONTENT.starts_with(
        "# Sidekicks configuration\n#\n# This file lists the agents you can talk to.\n"
    ));

    let mine = "version: 1\nagents: []\n";
    std::fs::write(&location.path, mine).unwrap();
    assert!(!ensure_default(&location.path).unwrap());
    assert_eq!(std::fs::read_to_string(&location.path).unwrap(), mine);
}

#[test]
fn the_example_agent_of_the_default_file_is_a_supported_one() {
    // Uncommented as the file says: remove the "#" of the example and the "[]" above it.
    let mut text = String::new();
    let mut in_example = false;
    for line in DEFAULT_CONTENT.lines() {
        if line == "agents: []" {
            text.push_str("agents:\n");
            continue;
        }
        in_example |= line.starts_with("#   - name:");
        in_example &= line.starts_with('#');
        match line.strip_prefix('#') {
            Some(example) if in_example => text.push_str(example),
            _ => text.push_str(line),
        }
        text.push('\n');
    }
    let config = Config::parse(text, Path::new("/home/me/c.yaml"), &Environment::default())
        .unwrap_or_else(|error| panic!("{error}"));
    let [agent] = &config.agents[..] else {
        panic!("one agent");
    };
    assert!(agent.is_supported());
    assert_eq!(
        agent.args[..4],
        ["env", "exec", "-i", "/Users/me/agents/claude"]
    );
}

#[test]
fn missing_or_corrupt_preferences_are_empty() {
    let folder = TempDir::new();
    let store = PreferencesStore::new(folder.path().join("none.json"));
    assert_eq!(store.load(), Preferences::default());

    let path = folder.path().join("preferences.json");
    std::fs::write(&path, "{not json").unwrap();
    assert_eq!(PreferencesStore::new(&path).load(), Preferences::default());
    std::fs::write(&path, r#"{"lastOpened": "/a.yaml", "recent": null}"#).unwrap();
    assert_eq!(PreferencesStore::new(&path).load(), Preferences::default());
}

#[test]
fn remember_keeps_the_most_recent_first_without_duplicates() {
    let folder = TempDir::new();
    let path = folder.path().join("sidekicks").join("preferences.json");
    let store = PreferencesStore::new(&path);
    for file in ["/a.yaml", "/b.yaml", "/a.yaml", "/c.yaml"] {
        store.remember(Path::new(file)).unwrap();
    }
    let preferences = PreferencesStore::new(&path).load();
    assert_eq!(
        preferences.last_opened.as_deref(),
        Some(Path::new("/c.yaml"))
    );
    assert_eq!(
        preferences.recent,
        [
            Path::new("/c.yaml"),
            Path::new("/a.yaml"),
            Path::new("/b.yaml")
        ]
    );
    assert!(store.remember(Path::new("")).is_err());
}

#[test]
fn the_recent_files_are_bounded() {
    let folder = TempDir::new();
    let store = PreferencesStore::new(folder.path().join("preferences.json"));
    for index in 0..MAX_RECENT + 5 {
        store
            .remember(Path::new(&format!("/{index}.yaml")))
            .unwrap();
    }
    let recent = store.load().recent;
    assert_eq!(recent.len(), MAX_RECENT);
    assert_eq!(recent[0], Path::new(&format!("/{}.yaml", MAX_RECENT + 4)));
}

#[test]
fn the_preferences_file_is_the_one_of_the_go_version() {
    let folder = TempDir::new();
    let environment = environment(folder.path());
    let path = PreferencesStore::default_path(&environment).unwrap();
    assert_eq!(path, folder.path().join("sidekicks/preferences.json"));
    assert_eq!(path.parent(), default_path(&environment).unwrap().parent());

    // Written by the Go version: read as is.
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(
        &path,
        "{\n  \"lastOpened\": \"/team/config.yaml\",\n  \"recent\": [\n    \"/team/config.yaml\"\n  ]\n}\n",
    )
    .unwrap();
    let store = PreferencesStore::new(&path);
    assert_eq!(
        store.load().last_opened.as_deref(),
        Some(Path::new("/team/config.yaml"))
    );
    // Written here: the same format.
    store.remember(Path::new("/other.yaml")).unwrap();
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "{\n  \"lastOpened\": \"/other.yaml\",\n  \"recent\": [\n    \"/other.yaml\",\n    \"/team/config.yaml\"\n  ]\n}\n"
    );

    store.clear().unwrap();
    assert!(!path.exists());
    store.clear().unwrap();
}

#[test]
fn the_last_opened_file_is_chosen_at_the_next_start() {
    let folder = TempDir::new();
    let environment = environment(folder.path());
    let store = PreferencesStore::new(PreferencesStore::default_path(&environment).unwrap());
    store.remember(Path::new("/team/config.yaml")).unwrap();

    let last = store.load().last_opened;
    let chosen = locate(None, last.as_deref(), &environment).unwrap();
    assert_eq!(
        (chosen.path.as_path(), chosen.source),
        (Path::new("/team/config.yaml"), Source::LastOpened)
    );
}
