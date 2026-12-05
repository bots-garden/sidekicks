// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Where the fake agents are.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

/// The path of the `fake-acp-agent` binary, built on first use.
///
/// Cargo only gives a binary's path to the tests of its own package, so the first call builds
/// it with `cargo build -p sidekicks-testkit --bin fake-acp-agent --offline` (the dependencies
/// are already there: the test that calls this was built with them).
///
/// # Panics
///
/// When the build fails: the test cannot run without its agent.
///
/// ```no_run
/// let agent = sidekicks_testkit::fake_agent();
/// assert!(agent.ends_with("fake-acp-agent"));
/// ```
#[must_use]
pub fn fake_agent() -> PathBuf {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT
        .get_or_init(|| {
            let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
            let status = Command::new(cargo)
                .args([
                    "build",
                    "--offline",
                    "-p",
                    "sidekicks-testkit",
                    "--bin",
                    "fake-acp-agent",
                ])
                .current_dir(workspace_root())
                .status()
                .expect("cargo runs");
            assert!(status.success(), "building fake-acp-agent failed");
            target_dir()
                .join("debug")
                .join(format!("fake-acp-agent{}", std::env::consts::EXE_SUFFIX))
        })
        .clone()
}

/// The command line of a hand-written ACP agent (`fixtures/odd_agent.py`, run with `python3`)
/// that answers `initialize` with protocol `version`, whatever the client asked, then one chunk
/// (`odd hello`) to any prompt.
///
/// ```
/// let command = sidekicks_testkit::odd_agent(2);
/// assert_eq!(command[0], "python3");
/// assert_eq!(command.last().unwrap(), "2");
/// ```
#[must_use]
pub fn odd_agent(version: u16) -> Vec<String> {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/odd_agent.py");
    vec![
        "python3".to_owned(),
        script.display().to_string(),
        version.to_string(),
    ]
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/sidekicks-testkit is two levels below the workspace")
        .to_path_buf()
}

fn target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map_or_else(|| workspace_root().join("target"), PathBuf::from)
}
