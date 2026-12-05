// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! What the configuration reads from the machine, gathered in one value so tests can give their
//! own and never touch the real home folder.

use std::path::PathBuf;

/// The parts of the machine the configuration depends on.
///
/// [`Environment::from_system`] reads them the way Go does; tests build one by hand.
///
/// ```
/// use sidekicks_config::Environment;
///
/// let environment = Environment::default().with_home("/home/me");
/// assert_eq!(environment.home.as_deref(), Some(std::path::Path::new("/home/me")));
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Environment {
    /// The home folder, which `~` stands for; `None` leaves `~` as it is written.
    pub home: Option<PathBuf>,
}

impl Environment {
    /// The environment of this process: the home folder is `$HOME` (`%USERPROFILE%` on Windows),
    /// as Go's `os.UserHomeDir` reads it.
    ///
    /// ```
    /// let environment = sidekicks_config::Environment::from_system();
    /// # let _ = environment;
    /// ```
    #[must_use]
    pub fn from_system() -> Self {
        Self {
            home: non_empty_var(HOME_VARIABLE),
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
}

#[cfg(windows)]
const HOME_VARIABLE: &str = "USERPROFILE";
#[cfg(not(windows))]
const HOME_VARIABLE: &str = "HOME";

/// The variable as a path, `None` when it is unset or empty.
fn non_empty_var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}
