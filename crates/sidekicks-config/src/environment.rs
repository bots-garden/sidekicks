// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! What the configuration reads from the machine, gathered in one value so tests can give their
//! own and never touch the real home folder or `PATH`.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The parts of the machine the configuration depends on.
///
/// [`Environment::from_system`] reads them the way Go does; tests build one by hand.
///
/// ```
/// use sidekicks_config::Environment;
///
/// let environment = Environment::default().with_home("/home/me").with_path("/usr/bin:/bin");
/// assert_eq!(environment.home.as_deref(), Some(std::path::Path::new("/home/me")));
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Environment {
    /// The home folder, which `~` stands for; `None` leaves `~` as it is written.
    pub home: Option<PathBuf>,
    /// The `PATH` where bare program names are looked for; `None` finds none.
    pub path: Option<OsString>,
}

impl Environment {
    /// The environment of this process: the home folder is `$HOME` (`%USERPROFILE%` on Windows),
    /// as Go's `os.UserHomeDir` reads it, and `PATH` is `$PATH`.
    ///
    /// ```
    /// let environment = sidekicks_config::Environment::from_system();
    /// # let _ = environment;
    /// ```
    #[must_use]
    pub fn from_system() -> Self {
        Self {
            home: non_empty_var(HOME_VARIABLE).map(PathBuf::from),
            path: non_empty_var("PATH"),
        }
    }

    /// The same environment with another home folder.
    ///
    /// ```
    /// let environment = sidekicks_config::Environment::default().with_home("/home/me");
    /// assert!(environment.home.is_some());
    /// ```
    #[must_use]
    pub fn with_home(mut self, home: impl Into<PathBuf>) -> Self {
        self.home = Some(home.into());
        self
    }

    /// The same environment with another `PATH`.
    ///
    /// ```
    /// let environment = sidekicks_config::Environment::default().with_path("/usr/bin");
    /// assert!(environment.path.is_some());
    /// ```
    #[must_use]
    pub fn with_path(mut self, path: impl Into<OsString>) -> Self {
        self.path = Some(path.into());
        self
    }

    /// Whether `program` can be started: an absolute path must be a file; a bare name must be an
    /// executable file of a folder of `PATH` (Go: `exec.LookPath`).
    ///
    /// ```
    /// use sidekicks_config::Environment;
    ///
    /// let nowhere = Environment::default();
    /// assert!(!nowhere.finds("sh"));
    /// assert!(!nowhere.finds("/no/such/program"));
    /// ```
    #[must_use]
    pub fn finds(&self, program: impl AsRef<Path>) -> bool {
        let program = program.as_ref();
        if program.is_absolute() {
            return program.is_file();
        }
        self.path.as_ref().is_some_and(|path| {
            std::env::split_paths(path).any(|folder| is_executable(&folder.join(program)))
        })
    }
}

#[cfg(unix)]
fn is_executable(candidate: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    candidate
        .metadata()
        .is_ok_and(|metadata| metadata.is_file() && metadata.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn is_executable(candidate: &Path) -> bool {
    candidate.is_file()
}

#[cfg(windows)]
const HOME_VARIABLE: &str = "USERPROFILE";
#[cfg(not(windows))]
const HOME_VARIABLE: &str = "HOME";

/// The variable, `None` when it is unset or empty.
fn non_empty_var(name: &str) -> Option<OsString> {
    std::env::var_os(name).filter(|value| !value.is_empty())
}
