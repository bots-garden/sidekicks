// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Reloading the file each time it changes (Go: `Watch`, `WatchWithReady`).
//!
//! The folder is watched rather than the file: editors often save by writing a new file and
//! renaming it over the old one, which a watch on the file itself would miss. The bursts of
//! events of one save (write, rename…) are grouped into one reload, [`WATCH_DELAY`] after the
//! last of them.

use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use notify::event::ModifyKind;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use crate::environment::Environment;
use crate::model::Config;
use crate::problem::ConfigError;

/// How long after the last event of a burst the file is reloaded (Go: `WatchDelay`).
pub const WATCH_DELAY: Duration = Duration::from_millis(200);

/// What a reload gives: the configuration, or why it cannot be used.
pub type Reloaded = Result<Config, ConfigError>;

/// Watches a configuration file; dropping it stops the watch.
///
/// ```no_run
/// use sidekicks_config::{ConfigWatcher, Environment};
///
/// let watcher = ConfigWatcher::start("team/config.yaml", Environment::from_system(), |reloaded| {
///     match reloaded {
///         Ok(config) => println!("{} agents", config.agents.len()),
///         Err(error) => println!("{error}"),
///     }
/// })?;
/// // … the file is reloaded on every save until `watcher` is dropped.
/// drop(watcher);
/// # Ok::<(), std::io::Error>(())
/// ```
#[derive(Debug)]
pub struct ConfigWatcher {
    path: PathBuf,
    watcher: Option<RecommendedWatcher>,
    reloader: Option<JoinHandle<()>>,
}

impl ConfigWatcher {
    /// Starts watching the file at `path` with the default [`WATCH_DELAY`]; see
    /// [`ConfigWatcher::start_with_delay`].
    ///
    /// # Errors
    ///
    /// When the folder of `path` cannot be watched (it does not exist, the system refuses).
    pub fn start(
        path: impl AsRef<Path>,
        environment: Environment,
        on_change: impl FnMut(Reloaded) + Send + 'static,
    ) -> io::Result<Self> {
        Self::start_with_delay(path, environment, WATCH_DELAY, on_change)
    }

    /// Starts watching the file at `path`: `on_change` gets the reloaded configuration, or its
    /// problems, `delay` after the last change of each burst, on a thread of the watcher.
    ///
    /// When this returns, the folder is watched: a change made afterwards is never missed (Go:
    /// `WatchWithReady`). A watch error is reported to `on_change` as a read error.
    ///
    /// # Errors
    ///
    /// When the folder of `path` cannot be watched (it does not exist, the system refuses).
    pub fn start_with_delay(
        path: impl AsRef<Path>,
        environment: Environment,
        delay: Duration,
        on_change: impl FnMut(Reloaded) + Send + 'static,
    ) -> io::Result<Self> {
        let path = std::path::absolute(path.as_ref())?;
        let folder = path.parent().map(Path::to_path_buf).unwrap_or_default();
        let name = path.file_name().map(OsString::from).unwrap_or_default();
        let (sender, receiver) = mpsc::channel();
        let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
            let signal = match event {
                Ok(event) if concerns(&event, &name) => Some(Ok(())),
                Ok(_) => None,
                Err(error) => Some(Err(error.to_string())),
            };
            if let Some(signal) = signal {
                // The reloader is gone only when the watch is being dropped.
                let _ = sender.send(signal);
            }
        })
        .map_err(io::Error::other)?;
        watcher
            .watch(&folder, RecursiveMode::NonRecursive)
            .map_err(io::Error::other)?;
        let reload = Reload {
            path: path.clone(),
            environment,
            delay,
        };
        let reloader = thread::Builder::new()
            .name("sidekicks-config-watch".into())
            .spawn(move || reload.run(&receiver, on_change))?;
        Ok(Self {
            path,
            watcher: Some(watcher),
            reloader: Some(reloader),
        })
    }

    /// The file watched (absolute).
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for ConfigWatcher {
    /// Stops the system watch, then waits for a reload in progress: once dropped, `on_change`
    /// is never called again.
    fn drop(&mut self) {
        drop(self.watcher.take());
        if let Some(reloader) = self.reloader.take() {
            // Dropped by `on_change` itself (it held the last reference to its owner): the
            // thread ends when `on_change` returns, and cannot wait for itself.
            if reloader.thread().id() != thread::current().id() {
                // A panic in `on_change` has been reported by the thread already.
                let _ = reloader.join();
            }
        }
    }
}

/// Whether an event is about the file: any change of it but a read or a change of its
/// permissions (Go ignores `Chmod`).
fn concerns(event: &Event, name: &OsString) -> bool {
    let relevant = !matches!(
        event.kind,
        EventKind::Access(_) | EventKind::Modify(ModifyKind::Metadata(_))
    );
    relevant
        && event
            .paths
            .iter()
            .any(|path| path.file_name() == Some(name.as_os_str()))
}

/// The reloading side of a watch.
struct Reload {
    path: PathBuf,
    environment: Environment,
    delay: Duration,
}

impl Reload {
    /// Waits for a change, lets the burst end, reloads; until the watch is dropped.
    fn run(&self, changes: &Receiver<Result<(), String>>, mut on_change: impl FnMut(Reloaded)) {
        while let Ok(first) = changes.recv() {
            if let Err(error) = first {
                on_change(Err(self.watch_error(error)));
                continue;
            }
            let ended = loop {
                match changes.recv_timeout(self.delay) {
                    Ok(Ok(())) => {}
                    Ok(Err(error)) => on_change(Err(self.watch_error(error))),
                    Err(RecvTimeoutError::Timeout) => break false,
                    Err(RecvTimeoutError::Disconnected) => break true,
                }
            };
            if ended {
                return;
            }
            on_change(Config::load(&self.path, &self.environment));
        }
    }

    fn watch_error(&self, error: String) -> ConfigError {
        ConfigError::Read {
            path: self.path.clone(),
            source: io::Error::other(error),
        }
    }
}
