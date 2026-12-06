// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The explanations of the typed errors of the domain crates.

use sidekicks_acp::AgentError;
use sidekicks_agents::ManagerError;
use sidekicks_config::{ConfigError, EditError};

use super::rules::{explain, start_kind};
use super::{ErrorKind, Explanation};

impl From<&AgentError> for Explanation {
    /// What went wrong with an agent over ACP. A stop or an agent's error whose text says more
    /// (a sandbox missing, a model server unreachable…) is that failure.
    ///
    /// ```
    /// use sidekicks_app::errors::{AgentError, ErrorKind, Explanation};
    ///
    /// let error = AgentError::UnsupportedProtocol { detail: "the agent answered 2".into() };
    /// assert_eq!(Explanation::from(&error).kind(), ErrorKind::ProtocolRefused);
    /// ```
    fn from(error: &AgentError) -> Self {
        let detail = error.to_string();
        match error {
            AgentError::Start {
                program,
                detail: why,
            } => {
                let (kind, values) = start_kind(program, &why.to_ascii_lowercase());
                Explanation::new(kind, values, detail)
            }
            AgentError::UnsupportedProtocol { .. } => {
                Explanation::new(ErrorKind::ProtocolRefused, Vec::new(), detail)
            }
            // Their text says "The agent stopped" or "The agent reported an error" at worst.
            AgentError::Exited { .. } | AgentError::Agent { .. } => explain(&detail),
        }
    }
}

impl From<&ManagerError> for Explanation {
    /// Why the agent manager refused or failed to give an agent.
    ///
    /// ```
    /// use sidekicks_app::errors::{ErrorKind, Explanation, ManagerError};
    ///
    /// let error = ManagerError::LimitReached { busy: vec!["alice".into()], limit: 1 };
    /// let explanation = Explanation::from(&error);
    /// assert_eq!((explanation.kind(), explanation.value("limit")), (ErrorKind::LimitReached, Some("1")));
    /// ```
    fn from(error: &ManagerError) -> Self {
        let detail = error.to_string();
        match error {
            ManagerError::UnknownAgent { agent } => Explanation::new(
                ErrorKind::UnknownAgent,
                vec![("agent", agent.clone())],
                detail,
            ),
            ManagerError::LimitReached { limit, .. } => Explanation::new(
                ErrorKind::LimitReached,
                vec![("limit", limit.to_string())],
                detail,
            ),
            ManagerError::Unsupported { message, .. }
            | ManagerError::StartFailed { message, .. } => explain(message),
            ManagerError::StoppedWhileStarting { .. } => {
                Explanation::new(ErrorKind::StoppedWhileStarting, Vec::new(), detail)
            }
            ManagerError::ShuttingDown => {
                Explanation::new(ErrorKind::ShuttingDown, Vec::new(), detail)
            }
        }
    }
}

impl From<&ConfigError> for Explanation {
    /// Why a configuration could not be loaded or saved. The problems of an invalid one are
    /// listed apart, each with its line (`Problem::describe`).
    ///
    /// ```
    /// use std::path::Path;
    /// use sidekicks_app::config::{Config, Environment};
    /// use sidekicks_app::errors::{ErrorKind, Explanation};
    ///
    /// let error = Config::parse("version: 1\nagents: [\n", Path::new("/c.yaml"), &Environment::default())
    ///     .unwrap_err();
    /// assert_eq!(Explanation::from(&error).kind(), ErrorKind::ConfigInvalid);
    /// ```
    fn from(error: &ConfigError) -> Self {
        let detail = error.to_string();
        match error {
            ConfigError::Read { path, .. } => Explanation::new(
                ErrorKind::ConfigUnreadable,
                vec![("file", path.display().to_string())],
                detail,
            ),
            ConfigError::Write { path, .. } => Explanation::new(
                ErrorKind::ConfigUnwritable,
                vec![("file", path.display().to_string())],
                detail,
            ),
            ConfigError::Invalid { .. } => {
                Explanation::new(ErrorKind::ConfigInvalid, Vec::new(), detail)
            }
        }
    }
}

impl From<&EditError> for Explanation {
    /// Why an agent could not be added to or removed from the configuration.
    ///
    /// ```
    /// use sidekicks_app::config::EditError;
    /// use sidekicks_app::errors::{ErrorKind, Explanation};
    ///
    /// let explanation = Explanation::from(&EditError::NotAMapping);
    /// assert_eq!(explanation.kind(), ErrorKind::ConfigInvalid);
    /// ```
    fn from(error: &EditError) -> Self {
        match error {
            EditError::Config(error) => Explanation::from(error),
            EditError::UnknownAgent { name } => Explanation::new(
                ErrorKind::UnknownAgent,
                vec![("agent", name.clone())],
                error.to_string(),
            ),
            _ => Explanation::new(ErrorKind::ConfigInvalid, Vec::new(), error.to_string()),
        }
    }
}
