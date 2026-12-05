// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! What can be wrong with a configuration file, located for a person (Go: `config.Problem`,
//! `config.Error`).

use std::fmt;
use std::io;
use std::path::PathBuf;

use crate::catalogue;
use crate::model::Language;

/// One thing wrong with a configuration file: where, and what.
///
/// A problem holds data, not text: [`Problem::message`] writes it in the language of the
/// interface from the catalogue of this crate. A warning ([`Problem::is_warning`]) does not
/// prevent using the configuration.
///
/// ```
/// use sidekicks_config::{Language, Problem, ProblemKind};
///
/// let problem = Problem {
///     line: 4,
///     column: 5,
///     path: "agents[0].comand".into(),
///     kind: ProblemKind::UnknownKey { key: "comand".into(), suggestion: Some("command".into()) },
/// };
/// assert_eq!(
///     problem.describe(Language::En),
///     r#"line 4 — agents[0].comand: unknown key "comand"; did you mean "command"?"#
/// );
/// assert!(!problem.is_warning());
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// 1-based line; 0 when the problem has no precise place.
    pub line: usize,
    /// 1-based column; 0 when the problem has no precise place.
    pub column: usize,
    /// The key, e.g. `agents[0].name`; empty for the whole file.
    pub path: String,
    /// What is wrong.
    pub kind: ProblemKind,
}

/// The kinds of problem, with what their message needs.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProblemKind {
    /// The file is not YAML, or does not have the shape of a configuration.
    Syntax {
        /// What the YAML reader said, in English.
        detail: String,
    },
    /// A key the format does not have.
    UnknownKey {
        /// The key as written.
        key: String,
        /// The closest known key, when one is close enough.
        suggestion: Option<String>,
    },
    /// A required key is missing.
    MissingKey {
        /// The missing key.
        key: String,
    },
    /// An agent name (or a name in a channel's `agents`) that is not an identifier.
    InvalidName {
        /// The name as written.
        value: String,
    },
    /// A value outside its list of choices.
    NotOneOf {
        /// The value as written.
        value: String,
        /// The possible values.
        choices: Vec<String>,
    },
    /// A `version` other than 1.
    UnknownVersion {
        /// The version as written.
        value: String,
    },
    /// A number below its minimum.
    TooSmall {
        /// The number as written.
        value: String,
        /// The minimum.
        minimum: String,
    },
    /// A number above its maximum.
    TooLarge {
        /// The number as written.
        value: String,
        /// The maximum.
        maximum: String,
    },
    /// A duration that cannot be read.
    InvalidDuration {
        /// The duration as written.
        value: String,
    },
    /// A value of the wrong type.
    WrongType {
        /// The types expected, e.g. `string`, `string / integer`.
        expected: String,
    },
    /// A list item written twice.
    DuplicateItem {
        /// The item.
        value: String,
    },
    /// A key that makes no sense with this runtime type.
    NotAllowedHere {
        /// The key.
        key: String,
    },
    /// A `workspacePath` that is not absolute.
    NotAbsolute {
        /// The path as written.
        value: String,
    },
    /// A text longer than allowed.
    TooLong {
        /// The longest length allowed, in characters.
        maximum: String,
    },
    /// An empty text.
    Empty,
    /// An empty list where one item at least is needed.
    EmptyList,
    /// Two agents with the same name.
    DuplicateAgent {
        /// The name.
        name: String,
    },
    /// Two channels with the same name.
    DuplicateChannel {
        /// The name.
        name: String,
    },
    /// A channel member that is no agent.
    UnknownMember {
        /// The name in the channel's `agents`.
        agent: String,
    },
    /// Warning: an agent whose runtime Sidekicks does not run (`local`, `container`).
    UnsupportedRuntime {
        /// The agent.
        agent: String,
        /// The runtime as written.
        runtime: String,
    },
    /// Warning: an agent without `runtime`, hence `local`, which Sidekicks does not run.
    UnsupportedDefaultRuntime {
        /// The agent.
        agent: String,
    },
    /// Warning: a program (`command`, `afterStop`) that cannot be found.
    CommandNotFound {
        /// The program as resolved.
        command: String,
        /// The agent.
        agent: String,
    },
    /// Warning: a name of `agentTools.offer` that is no tool.
    UnknownTool {
        /// The name.
        name: String,
        /// The tools there are.
        tools: Vec<String>,
    },
    /// Warning: an icon `logo:<name>` whose logo Sidekicks does not ship.
    UnknownLogo {
        /// The name after `logo:`.
        name: String,
        /// The logos there are.
        logos: Vec<String>,
    },
    /// Anything else the schema refuses, in the validator's English.
    Other {
        /// What the validator said.
        detail: String,
    },
}

impl ProblemKind {
    /// Whether the configuration can still be used: true for the warnings.
    ///
    /// ```
    /// use sidekicks_config::ProblemKind;
    ///
    /// assert!(ProblemKind::UnsupportedDefaultRuntime { agent: "alice".into() }.is_warning());
    /// assert!(!ProblemKind::Empty.is_warning());
    /// ```
    #[must_use]
    pub fn is_warning(&self) -> bool {
        matches!(
            self,
            Self::UnsupportedRuntime { .. }
                | Self::UnsupportedDefaultRuntime { .. }
                | Self::CommandNotFound { .. }
                | Self::UnknownTool { .. }
                | Self::UnknownLogo { .. }
        )
    }
}

impl Problem {
    /// What is wrong and how to fix it, in `language`.
    ///
    /// ```
    /// use sidekicks_config::{Language, Problem, ProblemKind};
    ///
    /// let problem = Problem {
    ///     line: 5,
    ///     column: 7,
    ///     path: "agents[1].name".into(),
    ///     kind: ProblemKind::DuplicateAgent { name: "a".into() },
    /// };
    /// assert_eq!(
    ///     problem.message(Language::Fr),
    ///     "il y a déjà un agent nommé « a » ; les noms doivent être uniques"
    /// );
    /// ```
    #[must_use]
    pub fn message(&self, language: Language) -> String {
        catalogue::message(&self.kind, language)
    }

    /// Whether the configuration can still be used (see [`ProblemKind::is_warning`]).
    ///
    /// ```
    /// use sidekicks_config::{Problem, ProblemKind};
    ///
    /// let problem = Problem { line: 1, column: 1, path: String::new(), kind: ProblemKind::Empty };
    /// assert!(!problem.is_warning());
    /// ```
    #[must_use]
    pub fn is_warning(&self) -> bool {
        self.kind.is_warning()
    }

    /// The whole line shown to a person: `line 12 — agents[0].name: message` (the Go format).
    ///
    /// ```
    /// use sidekicks_config::{Language, Problem, ProblemKind};
    ///
    /// let problem = Problem {
    ///     line: 6,
    ///     column: 5,
    ///     path: "agents[0].comand".into(),
    ///     kind: ProblemKind::UnknownKey { key: "comand".into(), suggestion: Some("command".into()) },
    /// };
    /// assert_eq!(
    ///     problem.describe(Language::Fr),
    ///     "ligne 6 — agents[0].comand : clé inconnue « comand » ; vouliez-vous dire « command » ?"
    /// );
    /// ```
    #[must_use]
    pub fn describe(&self, language: Language) -> String {
        catalogue::describe(self.line, &self.path, &self.message(language), language)
    }
}

/// Why a configuration could not be loaded or saved.
#[derive(Debug)]
pub enum ConfigError {
    /// The file could not be read.
    Read {
        /// The file.
        path: PathBuf,
        /// Why.
        source: io::Error,
    },
    /// The file could not be written.
    Write {
        /// The file.
        path: PathBuf,
        /// Why.
        source: io::Error,
    },
    /// The content is not a valid configuration.
    Invalid {
        /// The file.
        path: PathBuf,
        /// The language the file asks for (`ui.language`), for the messages.
        language: Language,
        /// Every problem found, in the order of the file.
        problems: Vec<Problem>,
    },
}

impl ConfigError {
    /// The problems of an invalid configuration; empty for a read or write error.
    ///
    /// ```
    /// # use std::path::Path;
    /// use sidekicks_config::{Config, Environment};
    ///
    /// let error = Config::parse("version: 1\nagents: [\n", Path::new("/c.yaml"), &Environment::default())
    ///     .unwrap_err();
    /// assert_eq!(error.problems()[0].line, 2);
    /// ```
    #[must_use]
    pub fn problems(&self) -> &[Problem] {
        match self {
            Self::Invalid { problems, .. } => problems,
            Self::Read { .. } | Self::Write { .. } => &[],
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            Self::Write { path, source } => {
                write!(f, "cannot write {}: {source}", path.display())
            }
            Self::Invalid {
                path,
                language,
                problems,
            } => {
                let described: Vec<String> = problems
                    .iter()
                    .map(|problem| problem.describe(*language))
                    .collect();
                write!(f, "{}: {}", path.display(), described.join("; "))
            }
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read { source, .. } | Self::Write { source, .. } => Some(source),
            Self::Invalid { .. } => None,
        }
    }
}
