// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The PATH of the person's login shell (issue #46).
//!
//! An application opened from the Finder or a desktop launcher does not inherit the PATH the
//! person's shell builds, so `sbx` (installed by Homebrew or in `~/.local/bin`) is not found.
//! Like the Go version (`internal/shellpath`), Sidekicks asks the login shell for its PATH at
//! start, merges it in front of the inherited one, and adds the folders `sbx` is usually
//! installed in. The process environment is not changed (that is `unsafe` in Rust 2024, which the
//! project forbids): the result goes to [`Environment::with_path`](crate::Environment) and to the
//! environment of the processes Sidekicks starts.

use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How long the login shell may take before Sidekicks gives up and keeps the inherited PATH.
pub const SHELL_TIMEOUT: Duration = Duration::from_secs(3);

const START: &str = "__SIDEKICKS_PATH_START__";
const END: &str = "__SIDEKICKS_PATH_END__";

/// The folders `sbx` and the agents' tools are usually installed in, below the home folder or
/// absolute, added at the end of the PATH when they are missing from it.
const USUAL_FOLDERS: [&str; 5] = [
    "/opt/homebrew/bin",
    "/usr/local/bin",
    "~/.local/bin",
    "~/.docker/bin",
    "~/bin",
];

/// Asks `shell` (run as an interactive login shell) for its PATH, waiting at most `timeout`.
/// `None` when the shell cannot be run, takes too long, or prints no PATH.
///
/// ```no_run
/// use sidekicks_config::{login_shell_path, SHELL_TIMEOUT};
/// use std::path::Path;
///
/// let path = login_shell_path(Path::new("/bin/zsh"), SHELL_TIMEOUT);
/// ```
#[must_use]
pub fn login_shell_path(shell: &Path, timeout: Duration) -> Option<String> {
    let script = format!("printf '%s%s%s' '{START}' \"$PATH\" '{END}'");
    let mut child = Command::new(shell)
        .args(["-i", "-l", "-c", &script])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let started = Instant::now();
    loop {
        match child.try_wait() {
            // A shell that fails after printing its PATH (a noisy profile) still answered.
            Ok(Some(_)) => break,
            Ok(None) if started.elapsed() < timeout => {
                std::thread::sleep(Duration::from_millis(10));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let mut output = String::new();
    child.stdout.take()?.read_to_string(&mut output).ok()?;
    between_markers(&output)
}

/// The text between the last start marker and the end marker after it: profiles may print
/// anything before.
fn between_markers(output: &str) -> Option<String> {
    let start = output.rfind(START)? + START.len();
    let length = output[start..].find(END)?;
    Some(output[start..start + length].to_owned())
}

/// The folders of `first` then those of `second`, each once, empty entries dropped.
///
/// ```
/// use sidekicks_config::merge_paths;
///
/// assert_eq!(merge_paths("/a:/b", "/b:/c:"), "/a:/b:/c");
/// ```
#[must_use]
pub fn merge_paths(first: &str, second: &str) -> String {
    let mut folders: Vec<PathBuf> = Vec::new();
    for list in [first, second] {
        for folder in std::env::split_paths(OsStr::new(list)) {
            if !folder.as_os_str().is_empty() && !folders.contains(&folder) {
                folders.push(folder);
            }
        }
    }
    std::env::join_paths(folders)
        .map(|joined| joined.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The PATH Sidekicks uses for the processes it starts: the login shell's (on macOS and Linux;
/// Windows keeps the inherited one), then the inherited one, then the usual install folders.
/// `shell` is `$SHELL` (`/bin/zsh` on macOS, `/bin/sh` elsewhere when unset), `home` the home
/// folder for the `~/` folders.
#[must_use]
pub fn resolve_path(
    inherited: Option<&OsStr>,
    shell: Option<&Path>,
    home: Option<&Path>,
    timeout: Duration,
) -> OsString {
    let inherited = inherited
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default();
    let from_shell = if cfg!(windows) {
        None
    } else {
        let default_shell = if cfg!(target_os = "macos") {
            "/bin/zsh"
        } else {
            "/bin/sh"
        };
        login_shell_path(shell.unwrap_or(Path::new(default_shell)), timeout)
    };
    let merged = merge_paths(from_shell.as_deref().unwrap_or(""), &inherited);
    OsString::from(merge_paths(&merged, &usual_folders(home)))
}

fn usual_folders(home: Option<&Path>) -> String {
    let folders: Vec<PathBuf> = USUAL_FOLDERS
        .iter()
        .filter_map(|folder| match folder.strip_prefix("~/") {
            Some(rest) => home.map(|home| home.join(rest)),
            None => Some(PathBuf::from(folder)),
        })
        .collect();
    std::env::join_paths(folders)
        .map(|joined| joined.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_path_is_read_between_the_markers_after_any_noise() {
        let output = format!("Welcome!\n{START}stale{END}\nmotd {START}/a:/b{END}trailing");
        assert_eq!(between_markers(&output).as_deref(), Some("/a:/b"));
    }

    #[test]
    fn no_markers_means_no_path() {
        assert_eq!(between_markers("only a banner"), None);
        assert_eq!(between_markers(&format!("{START}/a:/b")), None);
    }

    #[test]
    fn merging_keeps_the_first_order_and_drops_duplicates_and_empties() {
        assert_eq!(merge_paths("/x::/y", "/y:/z:/x"), "/x:/y:/z");
        assert_eq!(merge_paths("", ""), "");
    }

    #[test]
    fn usual_folders_below_home_need_a_home() {
        let without = usual_folders(None);
        assert!(without.contains("/opt/homebrew/bin") && !without.contains(".local"));
        let with = usual_folders(Some(Path::new("/home/me")));
        assert!(with.contains("/home/me/.local/bin") && with.contains("/home/me/.docker/bin"));
    }
}
