// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Fake programs on a temporary `PATH`, for the code that runs `sbx` and friends.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

/// A temporary folder of shell scripts standing for real programs, removed when dropped.
///
/// Each fake appends its arguments to `<folder>/calls.log` before running its body, so a test
/// can check what was called.
///
/// ```
/// use sidekicks_testkit::FakeCommands;
/// use std::process::Command;
///
/// let fakes = FakeCommands::new().script("sbx", "echo created");
/// let out = Command::new("sbx")
///     .args(["env", "create", "agents/claude"])
///     .env("PATH", fakes.path())
///     .output()
///     .unwrap();
/// assert_eq!(String::from_utf8_lossy(&out.stdout), "created\n");
/// assert_eq!(fakes.calls(), ["sbx env create agents/claude"]);
/// ```
#[derive(Debug)]
pub struct FakeCommands {
    folder: PathBuf,
}

impl Default for FakeCommands {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeCommands {
    /// An empty folder of fakes.
    ///
    /// # Panics
    ///
    /// When the temporary folder cannot be created.
    #[must_use]
    pub fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let folder = std::env::temp_dir().join(format!(
            "sidekicks-fakes-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&folder).expect("a temporary folder");
        Self { folder }
    }

    /// Adds a program called `name` whose body is the shell code `body` (`$@` holds its
    /// arguments).
    ///
    /// # Panics
    ///
    /// When the script cannot be written.
    #[must_use]
    pub fn script(self, name: &str, body: &str) -> Self {
        let log = self.folder.join("calls.log");
        let script = format!(
            "#!/bin/sh\necho \"{name} $*\" >> '{}'\n{body}\n",
            log.display()
        );
        place_script(&self.folder, name, &script);
        self
    }

    /// The folder holding the fakes.
    #[must_use]
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// A `PATH` with the fakes first, then the system folders (`/usr/bin:/bin`), so `sh`, `echo`
    /// and `sleep` still work but no real `sbx` is found.
    #[must_use]
    pub fn path(&self) -> OsString {
        let mut path = self.folder.clone().into_os_string();
        path.push(":/usr/bin:/bin");
        path
    }

    /// Every call made to a fake, oldest first, as `"<name> <arguments>"`.
    #[must_use]
    pub fn calls(&self) -> Vec<String> {
        std::fs::read_to_string(self.folder.join("calls.log"))
            .map(|log| log.lines().map(str::to_owned).collect())
            .unwrap_or_default()
    }
}

impl Drop for FakeCommands {
    fn drop(&mut self) {
        // Best effort: a leftover temporary folder is harmless.
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// Writes the executable `<folder>/<name>` without this process ever holding it open for
/// writing.
///
/// A test that writes a script and runs it races every other test thread that forks at the same
/// moment: the forked child inherits the open write descriptor until it execs, and running the
/// script then fails with "Text file busy" (`ETXTBSY`). So the text goes to a draft file, and a
/// child process (`install`) copies it into place: only that child ever opens the executable
/// for writing, and no test thread can fork it.
fn place_script(folder: &Path, name: &str, script: &str) {
    let draft = folder.join(format!(".{name}.draft"));
    std::fs::write(&draft, script).expect("a fake script");
    let status = std::process::Command::new("install")
        .arg("-m")
        .arg("0755")
        .arg(&draft)
        .arg(folder.join(name))
        .status()
        .expect("`install` runs");
    assert!(
        status.success(),
        "`install` could not place the fake `{name}`"
    );
    let _ = std::fs::remove_file(draft);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn run(fakes: &FakeCommands, program: &str, args: &[&str]) -> std::process::Output {
        Command::new(program)
            .args(args)
            .env("PATH", fakes.path())
            .output()
            .expect("the fake runs")
    }

    #[test]
    fn a_fake_runs_its_body_and_logs_its_arguments() {
        let fakes = FakeCommands::new().script("sbx", "echo \"ran with $1\"; exit 4");
        let out = run(&fakes, "sbx", &["env", "rm"]);
        assert_eq!(out.status.code(), Some(4));
        assert_eq!(String::from_utf8_lossy(&out.stdout), "ran with env\n");
        assert_eq!(fakes.calls(), ["sbx env rm"]);
    }

    #[test]
    fn calls_of_several_fakes_are_kept_in_order() {
        let fakes = FakeCommands::new()
            .script("sbx", "true")
            .script("mm", "true");
        run(&fakes, "sbx", &["a"]);
        run(&fakes, "mm", &["b"]);
        run(&fakes, "sbx", &["c"]);
        assert_eq!(fakes.calls(), ["sbx a", "mm b", "sbx c"]);
    }

    #[test]
    fn no_call_gives_an_empty_log() {
        assert_eq!(FakeCommands::new().calls(), Vec::<String>::new());
    }

    #[test]
    fn the_folder_is_removed_when_dropped() {
        let fakes = FakeCommands::new().script("sbx", "true");
        let folder = fakes.folder().to_path_buf();
        drop(fakes);
        assert!(!folder.exists());
    }
}
