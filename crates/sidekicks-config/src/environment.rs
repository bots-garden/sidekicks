// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! What the configuration reads from the machine, gathered in one value so tests can give their
//! own and never touch the real home folder, `PATH` or configuration folder.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The variable that names the configuration file, after `--config` and before the last file
/// opened.
pub const ENVIRONMENT_VARIABLE: &str = "SIDEKICKS_CONFIG";

/// The parts of the machine the configuration depends on.
///
/// [`Environment::from_system`] reads them the way Go does; tests build one by hand.
///
/// ```
/// use sidekicks_config::Environment;
///
/// let environment = Environment::default()
///     .with_home("/home/me")
///     .with_path("/usr/bin:/bin")
///     .with_config_dir("/home/me/.config");
/// assert_eq!(environment.home.as_deref(), Some(std::path::Path::new("/home/me")));
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Environment {
    /// The home folder, which `~` stands for; `None` leaves `~` as it is written.
    pub home: Option<PathBuf>,
    /// The `PATH` where bare program names are looked for; `None` finds none.
    pub path: Option<OsString>,
    /// The user's configuration folder (Go: `os.UserConfigDir`), where the default configuration
    /// and the preferences live; `None` when the machine has none.
    pub config_dir: Option<PathBuf>,
    /// The value of [`SIDEKICKS_CONFIG`](ENVIRONMENT_VARIABLE), when it is set and not empty.
    pub config_variable: Option<PathBuf>,
}

impl Environment {
    /// The environment of this process, read as Go reads it: the home folder is `$HOME`
    /// (`%USERPROFILE%` on Windows), `PATH` is `$PATH`, the configuration folder is
    /// `~/Library/Application Support` on macOS, `%AppData%` on Windows and `$XDG_CONFIG_HOME`
    /// (when absolute) or `~/.config` elsewhere.
    ///
    /// ```
    /// let environment = sidekicks_config::Environment::from_system();
    /// # let _ = environment;
    /// ```
    #[must_use]
    pub fn from_system() -> Self {
        let variable = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
        Self {
            home: variable(HOME_VARIABLE).map(PathBuf::from),
            path: variable("PATH"),
            config_dir: user_config_dir(Platform::current(), variable),
            config_variable: variable(ENVIRONMENT_VARIABLE).map(PathBuf::from),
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

    /// The same environment with its PATH replaced by the one Sidekicks uses for the processes
    /// it starts: the login shell's PATH, then this PATH, then the usual install folders of
    /// `sbx` (issue #46, [`resolve_path`](crate::resolve_path)). Waits at most
    /// [`SHELL_TIMEOUT`](crate::SHELL_TIMEOUT) for the shell; the shell is `$SHELL`.
    ///
    /// ```no_run
    /// use sidekicks_config::Environment;
    ///
    /// let environment = Environment::from_system().with_login_path();
    /// ```
    #[must_use]
    pub fn with_login_path(mut self) -> Self {
        let shell = std::env::var_os("SHELL").map(PathBuf::from);
        self.path = Some(crate::resolve_path(
            self.path.as_deref(),
            shell.as_deref(),
            self.home.as_deref(),
            crate::SHELL_TIMEOUT,
        ));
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

    /// The same environment with another configuration folder.
    ///
    /// ```
    /// let environment = sidekicks_config::Environment::default().with_config_dir("/tmp/c");
    /// assert!(environment.config_dir.is_some());
    /// ```
    #[must_use]
    pub fn with_config_dir(mut self, folder: impl Into<PathBuf>) -> Self {
        self.config_dir = Some(folder.into());
        self
    }

    /// The same environment with `SIDEKICKS_CONFIG` set to `file`.
    ///
    /// ```
    /// let environment = sidekicks_config::Environment::default().with_config_variable("team.yaml");
    /// assert!(environment.config_variable.is_some());
    /// ```
    #[must_use]
    pub fn with_config_variable(mut self, file: impl Into<PathBuf>) -> Self {
        self.config_variable = Some(file.into());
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

/// The families of systems whose configuration folder differs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Platform {
    MacOs,
    Windows,
    OtherUnix,
}

impl Platform {
    /// The platform this program was built for.
    fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::MacOs
        } else if cfg!(windows) {
            Self::Windows
        } else {
            Self::OtherUnix
        }
    }
}

/// The user's configuration folder on `platform`, from its variables (non-empty values only),
/// as Go's `os.UserConfigDir` finds it.
fn user_config_dir(
    platform: Platform,
    variable: impl Fn(&str) -> Option<OsString>,
) -> Option<PathBuf> {
    match platform {
        Platform::Windows => variable("AppData").map(PathBuf::from),
        Platform::MacOs => {
            variable("HOME").map(|home| PathBuf::from(home).join("Library/Application Support"))
        }
        Platform::OtherUnix => match variable("XDG_CONFIG_HOME").map(PathBuf::from) {
            // Go refuses a relative $XDG_CONFIG_HOME.
            Some(folder) => folder.is_absolute().then_some(folder),
            None => variable("HOME").map(|home| PathBuf::from(home).join(".config")),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn variables(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> {
        let pairs: Vec<(String, String)> = pairs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect();
        move |name| {
            pairs
                .iter()
                .find(|(variable, _)| variable == name)
                .map(|(_, value)| OsString::from(value))
        }
    }

    #[test]
    fn the_configuration_folder_is_the_one_go_finds() {
        let home = [("HOME", "/Users/me")];
        assert_eq!(
            user_config_dir(Platform::MacOs, variables(&home)),
            Some(PathBuf::from("/Users/me/Library/Application Support"))
        );
        assert_eq!(
            user_config_dir(Platform::OtherUnix, variables(&home)),
            Some(PathBuf::from("/Users/me/.config"))
        );
        assert_eq!(
            user_config_dir(
                Platform::OtherUnix,
                variables(&[("HOME", "/h"), ("XDG_CONFIG_HOME", "/x")])
            ),
            Some(PathBuf::from("/x"))
        );
        assert_eq!(
            user_config_dir(Platform::OtherUnix, variables(&[("XDG_CONFIG_HOME", "x")])),
            None
        );
        assert_eq!(
            user_config_dir(Platform::Windows, variables(&[("AppData", r"C:\AppData")])),
            Some(PathBuf::from(r"C:\AppData"))
        );
        assert_eq!(user_config_dir(Platform::MacOs, variables(&[])), None);
    }
}
