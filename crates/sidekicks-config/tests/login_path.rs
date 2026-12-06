// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! `login_shell_path` and `resolve_path` with fake shells (shell scripts written to a temporary
//! folder), so the person's own shell and profile are never run.

#![cfg(unix)]

use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use sidekicks_config::{login_shell_path, resolve_path};

/// Generous on purpose: a loaded machine (several builds at once) can take seconds to start a
/// shell. The timeout itself is tested with a short one, in `a_slow_shell_is_given_up_after_the_timeout`.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(30);

fn fake_shell(name: &str, body: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("sidekicks-shell-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join(name);
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// A shell that ignores its options, prints a banner, then runs the `-c` script with PATH set.
fn printing_shell(name: &str, path: &str, exit: u8) -> PathBuf {
    fake_shell(
        name,
        &format!(
            "echo 'Last login: today'\nPATH='{path}'; export PATH\nshift 3\neval \"$1\"\nexit {exit}"
        ),
    )
}

#[test]
fn the_login_shell_path_is_read() {
    let shell = printing_shell("ok", "/opt/homebrew/bin:/usr/bin", 0);
    assert_eq!(
        login_shell_path(&shell, ANSWER_TIMEOUT).as_deref(),
        Some("/opt/homebrew/bin:/usr/bin")
    );
}

#[test]
fn a_shell_that_fails_after_printing_still_answers() {
    let shell = printing_shell("noisy", "/a:/b", 1);
    assert_eq!(
        login_shell_path(&shell, ANSWER_TIMEOUT).as_deref(),
        Some("/a:/b")
    );
}

#[test]
fn a_slow_shell_is_given_up_after_the_timeout() {
    let shell = fake_shell("slow", "sleep 5");
    let started = Instant::now();
    assert_eq!(login_shell_path(&shell, Duration::from_millis(200)), None);
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn a_shell_that_cannot_run_gives_nothing() {
    assert_eq!(
        login_shell_path(Path::new("/nowhere/sh"), Duration::from_secs(1)),
        None
    );
}

#[test]
fn the_resolved_path_puts_the_shell_first_then_the_inherited_then_the_usual_folders() {
    let shell = printing_shell("resolve", "/shell/bin:/usr/bin", 0);
    let path = resolve_path(
        Some(OsStr::new("/usr/bin:/inherited")),
        Some(&shell),
        Some(Path::new("/home/me")),
        ANSWER_TIMEOUT,
    );
    let path = path.to_string_lossy();
    assert!(
        path.starts_with("/shell/bin:/usr/bin:/inherited:"),
        "{path}"
    );
    assert!(path.contains("/home/me/.local/bin"), "{path}");
}

#[test]
fn without_an_answer_the_inherited_path_is_kept() {
    let path = resolve_path(
        Some(OsStr::new("/inherited")),
        Some(Path::new("/nowhere/sh")),
        None,
        Duration::from_millis(200),
    );
    assert!(
        path.to_string_lossy().starts_with("/inherited:"),
        "{path:?}"
    );
}
