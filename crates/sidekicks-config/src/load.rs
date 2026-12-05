// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Loading and saving the file (Go: `Load`, `Parse`, `Save`, `writeFileAtomically`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::environment::Environment;
use crate::model::{Config, Language};
use crate::paths::clean;
use crate::problem::ConfigError;
use crate::raw::RawConfig;
use crate::yaml;

impl Config {
    /// Reads and parses the file at `path` (see [`Config::parse`]).
    ///
    /// ```no_run
    /// use sidekicks_config::{Config, Environment};
    ///
    /// let config = Config::load("team/config.yaml", &Environment::from_system())?;
    /// println!("{} agents", config.agents.len());
    /// # Ok::<(), sidekicks_config::ConfigError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`ConfigError::Read`] when the file cannot be read, [`ConfigError::Invalid`] when it is not
    /// a valid configuration.
    pub fn load(path: impl AsRef<Path>, environment: &Environment) -> Result<Self, ConfigError> {
        let path = absolute(path.as_ref())?;
        let source = fs::read_to_string(&path).map_err(|source| ConfigError::Read {
            path: path.clone(),
            source,
        })?;
        Self::parse(source, &path, environment)
    }

    /// Parses `source`, the content of the file at `path`: defaults applied, paths resolved
    /// against the folder of `path`, `~` against the home folder of `environment`.
    ///
    /// An agent whose runtime is not supported loads like any other (see
    /// [`Agent::is_supported`](crate::Agent::is_supported)).
    ///
    /// ```
    /// use std::path::Path;
    /// use sidekicks_config::{Config, Environment};
    ///
    /// let text = "version: 1\nagents:\n  - name: alice\n    command: ./bin/alice\n";
    /// let config = Config::parse(text, Path::new("/team/config.yaml"), &Environment::default())?;
    /// assert_eq!(config.agents[0].command, Path::new("/team/bin/alice"));
    /// # Ok::<(), sidekicks_config::ConfigError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// [`ConfigError::Invalid`] with every problem found.
    pub fn parse(
        source: impl Into<String>,
        path: &Path,
        environment: &Environment,
    ) -> Result<Self, ConfigError> {
        let source = source.into();
        let path = absolute(path)?;
        match yaml::read::<RawConfig>(&source) {
            Ok(raw) => Ok(raw.into_config(&path, environment.home.as_deref(), source)),
            Err(problem) => Err(ConfigError::Invalid {
                path,
                language: Language::default(),
                problems: vec![problem],
            }),
        }
    }
}

/// Validates `content` and, only when it is a valid configuration, writes it to `path` as it is.
///
/// This is the save of the Settings editor: the text is written byte for byte, never re-encoded,
/// so comments, quotes and the entries of unsupported agents stay as the person wrote them. The
/// file is replaced atomically: a reader never sees half of it.
///
/// ```
/// use sidekicks_config::{save, Environment};
///
/// let folder = std::env::temp_dir().join(format!("sidekicks-doc-save-{}", std::process::id()));
/// let path = folder.join("config.yaml");
/// let text = "version: 1 # keep me\nagents: []\n";
/// save(&path, text, &Environment::default())?;
/// assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
/// assert!(save(&path, "version: [\n", &Environment::default()).is_err());
/// assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
/// # std::fs::remove_dir_all(folder).unwrap();
/// # Ok::<(), sidekicks_config::ConfigError>(())
/// ```
///
/// # Errors
///
/// [`ConfigError::Invalid`] (nothing is written) or [`ConfigError::Write`].
pub fn save(
    path: impl AsRef<Path>,
    content: &str,
    environment: &Environment,
) -> Result<Config, ConfigError> {
    let path = absolute(path.as_ref())?;
    let config = Config::parse(content, &path, environment)?;
    write_atomically(&path, content.as_bytes())
        .map_err(|source| ConfigError::Write { path, source })?;
    Ok(config)
}

/// `path` made absolute against the current directory, and cleaned.
fn absolute(path: &Path) -> Result<PathBuf, ConfigError> {
    std::path::absolute(path)
        .map(|absolute| clean(&absolute))
        .map_err(|source| ConfigError::Read {
            path: path.to_path_buf(),
            source,
        })
}

/// Writes `content` next to `path`, then renames it over `path`, keeping the permissions of the
/// file it replaces.
pub(crate) fn write_atomically(path: &Path, content: &[u8]) -> io::Result<()> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let folder = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(folder)?;
    let temporary = folder.join(format!(
        ".sidekicks-{}-{}.tmp",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    let result = fs::write(&temporary, content)
        .and_then(|()| match fs::metadata(path) {
            Ok(existing) => fs::set_permissions(&temporary, existing.permissions()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        })
        .and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        // Best effort: the error that matters is the one returned.
        let _ = fs::remove_file(&temporary);
    }
    result
}
