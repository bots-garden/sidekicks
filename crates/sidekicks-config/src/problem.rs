// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! What can be wrong with a configuration file, located for a person (Go: `config.Problem`,
//! `config.Error`).

use std::fmt;
use std::io;
use std::path::PathBuf;

use crate::model::Language;

/// One thing wrong with a configuration file: where, and what.
///
/// The text for a person comes from [`Problem::message`] in the language of the interface; the
/// problem itself holds no text of ours, only data.
///
/// ```
/// use sidekicks_config::{Language, Problem, ProblemKind};
///
/// let problem = Problem {
///     line: 2,
///     column: 9,
///     path: String::new(),
///     kind: ProblemKind::Syntax { detail: "unclosed bracket '['".into() },
/// };
/// assert_eq!(
///     problem.describe(Language::En),
///     "line 2 — the file is not valid YAML: unclosed bracket '['"
/// );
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

/// The kinds of problem.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProblemKind {
    /// The file is not YAML, or does not have the shape of a configuration.
    Syntax {
        /// What the YAML reader said, in English.
        detail: String,
    },
}

impl Problem {
    /// What is wrong and how to fix it, in `language`.
    ///
    /// ```
    /// use sidekicks_config::{Language, Problem, ProblemKind};
    ///
    /// let problem = Problem {
    ///     line: 0,
    ///     column: 0,
    ///     path: String::new(),
    ///     kind: ProblemKind::Syntax { detail: "oops".into() },
    /// };
    /// assert_eq!(problem.message(Language::Fr), "le fichier n'est pas du YAML valide : oops");
    /// ```
    #[must_use]
    pub fn message(&self, language: Language) -> String {
        match (&self.kind, language) {
            (ProblemKind::Syntax { detail }, Language::En) => {
                format!("the file is not valid YAML: {detail}")
            }
            (ProblemKind::Syntax { detail }, Language::Fr) => {
                format!("le fichier n'est pas du YAML valide : {detail}")
            }
        }
    }

    /// The whole line shown to a person: `line 12 — agents[0].name: message` (Go format).
    ///
    /// ```
    /// use sidekicks_config::{Language, Problem, ProblemKind};
    ///
    /// let problem = Problem {
    ///     line: 3,
    ///     column: 5,
    ///     path: "agents[0]".into(),
    ///     kind: ProblemKind::Syntax { detail: "oops".into() },
    /// };
    /// assert_eq!(
    ///     problem.describe(Language::Fr),
    ///     "ligne 3 — agents[0] : le fichier n'est pas du YAML valide : oops"
    /// );
    /// ```
    #[must_use]
    pub fn describe(&self, language: Language) -> String {
        let (line_word, separator) = match language {
            Language::En => ("line", ": "),
            Language::Fr => ("ligne", " : "),
        };
        let mut text = if self.line > 0 {
            format!("{line_word} {} — ", self.line)
        } else {
            String::new()
        };
        if !self.path.is_empty() {
            text.push_str(&self.path);
            text.push_str(separator);
        }
        text.push_str(&self.message(language));
        text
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
