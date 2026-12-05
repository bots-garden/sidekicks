// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The application's own preferences — not the person's configuration: the configuration file
//! opened last and the recent ones, in a small JSON file next to the default configuration (Go:
//! `internal/prefs`, same file name and format, so the two versions share it).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::environment::Environment;
use crate::load::write_atomically;

/// How many recent configuration files are kept.
pub const MAX_RECENT: usize = 8;

/// The application preferences.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Preferences {
    /// The configuration file last opened from the application.
    pub last_opened: Option<PathBuf>,
    /// The configuration files opened from the application, most recent first, at most
    /// [`MAX_RECENT`].
    pub recent: Vec<PathBuf>,
}

/// The file as the Go version writes it: `{"lastOpened": "", "recent": []}`.
#[derive(Default, Deserialize, Serialize)]
struct PreferencesFile {
    #[serde(rename = "lastOpened", default)]
    last_opened: String,
    #[serde(default)]
    recent: Vec<String>,
}

/// Reads and writes the preferences file. It is safe to share between threads: each change
/// reads, updates and writes the file under one lock.
#[derive(Debug)]
pub struct PreferencesStore {
    path: PathBuf,
    lock: Mutex<()>,
}

impl PreferencesStore {
    /// A store for the file at `path`; the file is created by the first [`remember`].
    ///
    /// [`remember`]: PreferencesStore::remember
    ///
    /// ```
    /// let store = sidekicks_config::PreferencesStore::new("/tmp/preferences.json");
    /// assert_eq!(store.path(), std::path::Path::new("/tmp/preferences.json"));
    /// ```
    #[must_use]
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            lock: Mutex::new(()),
        }
    }

    /// `<user config dir>/sidekicks/preferences.json`, next to the default configuration;
    /// `None` without a user configuration folder.
    ///
    /// ```
    /// use std::path::Path;
    /// use sidekicks_config::{Environment, PreferencesStore};
    ///
    /// let environment = Environment::default().with_config_dir("/home/me/.config");
    /// assert_eq!(
    ///     PreferencesStore::default_path(&environment).unwrap(),
    ///     Path::new("/home/me/.config/sidekicks/preferences.json")
    /// );
    /// ```
    #[must_use]
    pub fn default_path(environment: &Environment) -> Option<PathBuf> {
        Some(
            environment
                .config_dir
                .as_ref()?
                .join("sidekicks")
                .join("preferences.json"),
        )
    }

    /// The path of the preferences file.
    ///
    /// ```
    /// let store = sidekicks_config::PreferencesStore::new("prefs.json");
    /// assert_eq!(store.path(), std::path::Path::new("prefs.json"));
    /// ```
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The preferences. A missing or unreadable file gives empty preferences, never an error:
    /// preferences are a convenience.
    ///
    /// ```
    /// let store = sidekicks_config::PreferencesStore::new("/no/such/preferences.json");
    /// assert_eq!(store.load(), sidekicks_config::Preferences::default());
    /// ```
    #[must_use]
    pub fn load(&self) -> Preferences {
        let _guard = self
            .lock
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.read()
    }

    /// Records `config_path` as the last opened file and puts it first in the recent files,
    /// without repeating it, keeping [`MAX_RECENT`] at most.
    ///
    /// ```
    /// use std::path::Path;
    /// use sidekicks_config::PreferencesStore;
    ///
    /// let folder = std::env::temp_dir().join(format!("sidekicks-doc-prefs-{}", std::process::id()));
    /// let store = PreferencesStore::new(folder.join("preferences.json"));
    /// store.remember(Path::new("/a.yaml"))?;
    /// store.remember(Path::new("/b.yaml"))?;
    /// store.remember(Path::new("/a.yaml"))?;
    /// let preferences = store.load();
    /// assert_eq!(preferences.last_opened.as_deref(), Some(Path::new("/a.yaml")));
    /// assert_eq!(preferences.recent, [Path::new("/a.yaml"), Path::new("/b.yaml")]);
    /// # std::fs::remove_dir_all(folder)?;
    /// # Ok::<(), std::io::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// An empty path, or the error of writing the file.
    pub fn remember(&self, config_path: &Path) -> io::Result<()> {
        if config_path.as_os_str().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "empty configuration path",
            ));
        }
        let _guard = self
            .lock
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut preferences = self.read();
        preferences.recent.retain(|path| path != config_path);
        preferences.recent.insert(0, config_path.to_path_buf());
        preferences.recent.truncate(MAX_RECENT);
        preferences.last_opened = Some(config_path.to_path_buf());
        self.write(&preferences)
    }

    /// Forgets every preference by removing the file; a missing file is not an error.
    ///
    /// ```
    /// let store = sidekicks_config::PreferencesStore::new("/no/such/preferences.json");
    /// assert!(store.clear().is_ok());
    /// ```
    ///
    /// # Errors
    ///
    /// The error of removing the file.
    pub fn clear(&self) -> io::Result<()> {
        let _guard = self
            .lock
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        match fs::remove_file(&self.path) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn read(&self) -> Preferences {
        let Some(file) = fs::read(&self.path)
            .ok()
            .and_then(|content| serde_json::from_slice::<PreferencesFile>(&content).ok())
        else {
            return Preferences::default();
        };
        Preferences {
            last_opened: Some(PathBuf::from(file.last_opened))
                .filter(|path| !path.as_os_str().is_empty()),
            recent: file.recent.into_iter().map(PathBuf::from).collect(),
        }
    }

    fn write(&self, preferences: &Preferences) -> io::Result<()> {
        let text = |path: &Path| path.to_string_lossy().into_owned();
        let file = PreferencesFile {
            last_opened: preferences
                .last_opened
                .as_deref()
                .map(text)
                .unwrap_or_default(),
            recent: preferences.recent.iter().map(|path| text(path)).collect(),
        };
        let mut content = serde_json::to_vec_pretty(&file).map_err(io::Error::other)?;
        content.push(b'\n');
        write_atomically(&self.path, &content)
    }
}
