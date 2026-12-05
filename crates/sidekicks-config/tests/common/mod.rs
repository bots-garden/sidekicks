// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Helpers shared by the integration tests of `sidekicks-config`.

// Each test file is its own crate and uses a part of these helpers: the others are dead there.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use sidekicks_config::{Config, ConfigError, Environment};

/// The configuration path the tests parse against, as in the Go tests.
pub(crate) const PATH: &str = "/home/me/team/config.yaml";

/// An environment whose home is `/home/me`.
pub(crate) fn environment() -> Environment {
    Environment::default().with_home("/home/me")
}

/// Parses `text` as the file at [`PATH`].
pub(crate) fn parse(text: &str) -> Result<Config, ConfigError> {
    Config::parse(text, Path::new(PATH), &environment())
}

/// The content of a fixture of `tests/fixtures`.
pub(crate) fn fixture(name: &str) -> String {
    std::fs::read_to_string(fixture_path(name)).unwrap()
}

/// The path of a fixture of `tests/fixtures`.
pub(crate) fn fixture_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// The fixtures of a folder of `tests/fixtures`, sorted.
pub(crate) fn fixtures(folder: &str) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(fixture_path(folder))
        .unwrap()
        .map(|entry| format!("{folder}/{}", entry.unwrap().file_name().to_string_lossy()))
        .collect();
    names.sort();
    names
}

/// A folder of its own under the system's temporary folder, removed when dropped.
pub(crate) struct TempDir(PathBuf);

impl TempDir {
    pub(crate) fn new() -> Self {
        static COUNTER: AtomicU32 = AtomicU32::new(0);
        let path = std::env::temp_dir().join(format!(
            "sidekicks-config-test-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
