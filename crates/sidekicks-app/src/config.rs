// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The configuration in use: loaded, watched, edited in the Settings panel, switched with
//! Open… (Go: `Core.watch`, `Core.apply`, `Core.Open`, `SettingsService`).
//!
//! Every reload emits `config:changed`: the agents and channels of the file, or its problems
//! in the language of the file. A broken file keeps the previous configuration in use.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use sidekicks_config::{ConfigWatcher, Reloaded};
use sidekicks_events::{ConfigChanged, CoreEvent, Emitter};

pub use sidekicks_config::{
    AgentEntry, Config, ConfigError, EditError, Environment, Language, LifecycleEntry, Location,
    PreferencesStore, Problem, ProblemKind, RuntimeEntry, Source,
};

/// Whether the agent called so is running: only a running agent has to be restarted to take a
/// change into account.
pub type RunningProbe = Box<dyn Fn(&str) -> bool + Send + Sync>;

/// What the configuration in use became, for those who follow it (the agent manager).
#[derive(Clone, Copy, Debug)]
pub enum Applied<'a> {
    /// The file in use was read again (saved here, edited elsewhere) and is valid.
    Reloaded(&'a Config),
    /// Another file was opened (Open…, Recent…); `None` when it does not load.
    Opened(Option<&'a Config>),
}

/// Called with what the configuration in use became, before `config:changed` is emitted: what
/// the listeners of `config:changed` read already takes it into account.
pub type ApplyHook = Box<dyn Fn(Applied<'_>) + Send + Sync>;

/// What a [`ConfigService`] may use besides the file.
#[derive(Default)]
pub struct ConfigOptions {
    /// Where the files opened are remembered (last opened, recent files); `None` remembers
    /// nothing.
    pub preferences: Option<PreferencesStore>,
    /// Which agents are running; `None`: none is.
    pub running: Option<RunningProbe>,
    /// Told what the configuration in use became; `None`: nobody is.
    pub on_apply: Option<ApplyHook>,
}

/// The configuration file in use and what was read from it.
///
/// ```
/// use std::sync::Arc;
/// use sidekicks_app::config::{ConfigOptions, ConfigService, Environment, Location, Source};
/// use sidekicks_app::events::{CoreEvent, Recorder};
///
/// let folder = std::env::temp_dir().join(format!("sidekicks-doc-service-{}", std::process::id()));
/// std::fs::create_dir_all(&folder).unwrap();
/// let path = folder.join("config.yaml");
/// std::fs::write(&path, "version: 1\nagents:\n  - {name: alice, command: mm}\n").unwrap();
///
/// let recorder = Arc::new(Recorder::<CoreEvent>::new());
/// let location = Location { path: path.clone(), source: Source::Flag };
/// let service = ConfigService::new(location, Environment::default(), recorder.clone(), ConfigOptions::default());
/// assert_eq!(service.config().unwrap().agents[0].name, "alice");
///
/// assert!(!service.check("version: 1\nagents: 3\n").is_empty());
/// service.save("version: 1\nagents: []\n").unwrap();
/// assert!(service.config().unwrap().agents.is_empty());
/// assert_eq!(recorder.len(), 1);
/// # std::fs::remove_dir_all(folder).unwrap();
/// ```
pub struct ConfigService {
    environment: Environment,
    emitter: Arc<dyn Emitter<CoreEvent>>,
    preferences: Option<PreferencesStore>,
    running: Option<RunningProbe>,
    on_apply: Option<ApplyHook>,
    state: Mutex<State>,
    watcher: Mutex<Option<ConfigWatcher>>,
}

/// What was read last.
struct State {
    location: Location,
    /// The last valid configuration of this file; `None` when it never loaded.
    config: Option<Config>,
    /// What prevents using the file as it is now; empty when it loaded.
    problems: Vec<Problem>,
}

impl ConfigService {
    /// Loads the file at `location`; nothing is emitted and nothing is watched yet.
    #[must_use]
    pub fn new(
        location: Location,
        environment: Environment,
        emitter: Arc<dyn Emitter<CoreEvent>>,
        options: ConfigOptions,
    ) -> Arc<Self> {
        let (config, problems) = split(Config::load(&location.path, &environment));
        Arc::new(Self {
            environment,
            emitter,
            preferences: options.preferences,
            running: options.running,
            on_apply: options.on_apply,
            state: Mutex::new(State {
                location,
                config,
                problems,
            }),
            watcher: Mutex::new(None),
        })
    }

    /// The file in use, and why it was chosen.
    #[must_use]
    pub fn location(&self) -> Location {
        self.state().location.clone()
    }

    /// The configuration in use: the last valid one read from the file; `None` when the file
    /// never loaded.
    #[must_use]
    pub fn config(&self) -> Option<Config> {
        self.state().config.clone()
    }

    /// What prevents using the file as it is now; empty when it loaded.
    #[must_use]
    pub fn problems(&self) -> Vec<Problem> {
        self.state().problems.clone()
    }

    /// The text of the file in use, as the Settings editor shows it.
    ///
    /// # Errors
    ///
    /// When the file cannot be read.
    pub fn content(&self) -> io::Result<String> {
        fs::read_to_string(self.location().path)
    }

    /// Every problem of `text` as if it were the file in use, warnings included: the live
    /// validation of the Settings editor. Empty when the text is a valid configuration
    /// without warnings.
    #[must_use]
    pub fn check(&self, text: &str) -> Vec<Problem> {
        let path = self.location().path;
        match Config::parse(text, &path, &self.environment) {
            Ok(config) => config.warnings,
            Err(error) => error.problems().to_vec(),
        }
    }

    /// Writes `text` to the file in use, only when it is a valid configuration (ADR 0008,
    /// decision 9), and takes it into account at once.
    ///
    /// # Errors
    ///
    /// [`ConfigError::Invalid`] (nothing written) or [`ConfigError::Write`].
    pub fn save(&self, text: &str) -> Result<(), ConfigError> {
        let path = self.location().path;
        let config = sidekicks_config::save(&path, text, &self.environment)?;
        self.apply(Ok(config));
        Ok(())
    }

    /// Adds an agent to the file in use (the creation assistants) and takes it into account.
    ///
    /// # Errors
    ///
    /// See [`sidekicks_config::append_agent_to_file`]: nothing is written on error.
    pub fn append_agent(&self, entry: &AgentEntry) -> Result<(), EditError> {
        let path = self.location().path;
        let config = sidekicks_config::append_agent_to_file(&path, entry, &self.environment)?;
        self.apply(Ok(config));
        Ok(())
    }

    /// Removes an agent from the file in use and takes it into account.
    ///
    /// # Errors
    ///
    /// See [`sidekicks_config::remove_agent_from_file`]: nothing is written on error.
    pub fn remove_agent(&self, name: &str) -> Result<(), EditError> {
        let path = self.location().path;
        let config = sidekicks_config::remove_agent_from_file(&path, name, &self.environment)?;
        self.apply(Ok(config));
        Ok(())
    }

    /// Reads the file again and emits `config:changed`.
    pub fn reload(&self) {
        let path = self.location().path;
        self.apply(Config::load(&path, &self.environment));
    }

    /// Reloads the file on every save, until the service is dropped or another file is opened.
    /// Returns once the file is watched: a save made afterwards is never missed.
    ///
    /// # Errors
    ///
    /// When the folder of the file cannot be watched.
    pub fn watch(self: &Arc<Self>) -> io::Result<()> {
        // The previous watch ends first: it must not reload into the new state.
        drop(self.watcher().take());
        let service: Weak<Self> = Arc::downgrade(self);
        let watcher = ConfigWatcher::start(
            self.location().path,
            self.environment.clone(),
            move |reloaded| {
                if let Some(service) = service.upgrade() {
                    service.apply(reloaded);
                }
            },
        )?;
        *self.watcher() = Some(watcher);
        Ok(())
    }

    /// Switches to the file at `path` (Open…, Recent…): loads it, with its problems if any,
    /// watches it if the previous one was watched, remembers it as the last opened, and emits
    /// `config:changed`.
    ///
    /// # Errors
    ///
    /// When `path` cannot be made absolute or its folder cannot be watched; the file in use
    /// is then unchanged, or switched but not watched.
    pub fn open(self: &Arc<Self>, path: impl AsRef<Path>) -> io::Result<()> {
        let path = std::path::absolute(path.as_ref())?;
        let watching = self.watcher().take().is_some();
        let (config, problems) = split(Config::load(&path, &self.environment));
        {
            let mut state = self.state();
            state.location = Location {
                path: path.clone(),
                source: Source::LastOpened,
            };
            state.config = config;
            state.problems = problems;
        }
        if let Some(preferences) = &self.preferences {
            // Not remembering it only changes the next start: not worth failing the switch.
            let _ = preferences.remember(&path);
        }
        if let Some(hook) = &self.on_apply {
            hook(Applied::Opened(self.config().as_ref()));
        }
        self.emit(Vec::new());
        if watching {
            self.watch()?;
        }
        Ok(())
    }

    /// The files opened lately, the most recent first (Recent…).
    #[must_use]
    pub fn recent(&self) -> Vec<PathBuf> {
        self.preferences
            .as_ref()
            .map(|preferences| preferences.load().recent)
            .unwrap_or_default()
    }

    /// Takes a reload into account and emits `config:changed`.
    fn apply(&self, reloaded: Reloaded) {
        let config = match reloaded {
            Ok(config) => config,
            Err(error) => {
                self.state().problems = problems_of(&error);
                self.emit(Vec::new());
                return;
            }
        };
        let restart = {
            let mut state = self.state();
            let changed = state
                .config
                .as_ref()
                .map(|before| before.changed_agents(&config))
                .unwrap_or_default();
            state.config = Some(config.clone());
            state.problems.clear();
            changed
        };
        // Who runs is asked before the agents learn the new configuration.
        let running = |name: &String| self.running.as_ref().is_some_and(|probe| probe(name));
        let restart = restart.into_iter().filter(running).collect();
        if let Some(hook) = &self.on_apply {
            hook(Applied::Reloaded(&config));
        }
        self.emit(restart);
    }

    /// Emits the state as it is now.
    fn emit(&self, restart_to_apply: Vec<String>) {
        let event = {
            let state = self.state();
            let language = state
                .config
                .as_ref()
                .map(|config| config.ui.language)
                .unwrap_or_default();
            let names = |config: &Config| {
                let agents = config.agents.iter().map(|agent| agent.name.clone());
                let channels = config.channels.iter().map(|channel| channel.name.clone());
                (agents.collect(), channels.collect())
            };
            let (agents, channels) = state.config.as_ref().map(names).unwrap_or_default();
            ConfigChanged {
                path: state.location.path.display().to_string(),
                valid: state.problems.is_empty(),
                problems: state
                    .problems
                    .iter()
                    .map(|problem| problem.describe(language))
                    .collect(),
                agents,
                channels,
                restart_to_apply,
            }
        };
        self.emitter.emit(CoreEvent::ConfigChanged(event));
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn watcher(&self) -> MutexGuard<'_, Option<ConfigWatcher>> {
        self.watcher.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A load as (configuration, problems).
fn split(loaded: Reloaded) -> (Option<Config>, Vec<Problem>) {
    match loaded {
        Ok(config) => (Some(config), Vec::new()),
        Err(error) => (None, problems_of(&error)),
    }
}

/// The problems of an error; a file that cannot be read or written is one problem without a
/// place, whose message is the error.
fn problems_of(error: &ConfigError) -> Vec<Problem> {
    if error.problems().is_empty() {
        vec![Problem {
            line: 0,
            column: 0,
            path: String::new(),
            kind: ProblemKind::Other {
                detail: error.to_string(),
            },
        }]
    } else {
        error.problems().to_vec()
    }
}
