// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The catalogue of errors (issue #52): each entry is recognised from the texts the domain
//! crates and `sbx` really write, and from the typed errors.

use std::io;
use std::path::{Path, PathBuf};

use sidekicks_agents::unsupported_runtime;
use sidekicks_app::config::{Config, ConfigError, EditError, Environment, Language};
use sidekicks_app::errors::{AgentError, ErrorKind, Explanation, ManagerError, explain};
use sidekicks_config::RuntimeKind;

/// The kind and values of `explanation`.
fn found(explanation: &Explanation) -> (ErrorKind, Vec<(&'static str, &str)>) {
    (explanation.kind(), explanation.values())
}

#[test]
fn sbx_not_signed_in() {
    let explanation = explain("ERROR: You are not signed in to Docker. Run `sbx login`.");
    assert_eq!(found(&explanation), (ErrorKind::SbxNotSignedIn, vec![]));
}

#[test]
fn sbx_missing_from_its_start_error() {
    let error = AgentError::Start {
        program: "sbx".into(),
        detail: "No such file or directory (os error 2)".into(),
    };
    assert_eq!(
        found(&Explanation::from(&error)),
        (ErrorKind::SbxMissing, vec![])
    );
    assert_eq!(explain(&error.to_string()).kind(), ErrorKind::SbxMissing);
    let full_path = AgentError::Start {
        program: "/usr/local/bin/sbx".into(),
        detail: "Permission denied".into(),
    };
    assert_eq!(Explanation::from(&full_path).kind(), ErrorKind::SbxMissing);
}

#[test]
fn sandbox_missing_names_the_sandbox() {
    for text in [
        "The agent stopped: Process exited with exit status: 1: sandbox \"milo-sbx\" not found",
        "Error: sandbox milo-sbx does not exist",
        "no such sandbox: milo-sbx",
    ] {
        assert_eq!(
            found(&explain(text)),
            (ErrorKind::SandboxMissing, vec![("sandbox", "milo-sbx")]),
            "{text}"
        );
    }
    let exited = AgentError::Exited {
        detail: "sandbox \"milo-sbx\" not found".into(),
    };
    assert_eq!(Explanation::from(&exited).kind(), ErrorKind::SandboxMissing);
    assert_eq!(
        explain("Check that its sandbox does not exist").kind(),
        ErrorKind::Unknown,
        "a sandbox needs a name"
    );
}

#[test]
fn unsupported_runtime_in_both_languages() {
    for (kind, name) in [
        (RuntimeKind::Local, "local"),
        (RuntimeKind::Container, "container"),
    ] {
        for language in [Language::En, Language::Fr] {
            let text = unsupported_runtime(kind, language);
            assert_eq!(
                found(&explain(&text)),
                (ErrorKind::UnsupportedRuntime, vec![("runtime", name)]),
                "{text}"
            );
        }
    }
    let error = ManagerError::Unsupported {
        agent: "old".into(),
        message: unsupported_runtime(RuntimeKind::Local, Language::En),
    };
    assert_eq!(
        Explanation::from(&error).kind(),
        ErrorKind::UnsupportedRuntime
    );
}

#[test]
fn program_not_found_not_executable_or_not_started() {
    let cases = [
        (
            "No such file or directory (os error 2)",
            ErrorKind::ProgramNotFound,
        ),
        ("program not found", ErrorKind::ProgramNotFound),
        (
            "Permission denied (os error 13)",
            ErrorKind::ProgramNotExecutable,
        ),
        ("it ended at once", ErrorKind::StartFailed),
    ];
    for (detail, kind) in cases {
        let error = AgentError::Start {
            program: "mm".into(),
            detail: detail.into(),
        };
        assert_eq!(
            found(&Explanation::from(&error)),
            (kind, vec![("program", "mm")])
        );
        assert_eq!(
            found(&explain(&error.to_string())),
            (kind, vec![("program", "mm")])
        );
    }
}

#[test]
fn no_answer_gives_the_seconds() {
    let text = "The agent did not answer within 30 seconds of its start. Check that its sandbox \
                exists and that its program speaks ACP on its standard input and output.";
    assert_eq!(
        found(&explain(text)),
        (ErrorKind::NoAnswer, vec![("seconds", "30")])
    );
    let failed = ManagerError::StartFailed {
        agent: "alice".into(),
        message: text.into(),
    };
    assert_eq!(Explanation::from(&failed).kind(), ErrorKind::NoAnswer);
}

#[test]
fn protocol_refused() {
    let error = AgentError::UnsupportedProtocol {
        detail: "unsupported ACP protocol version 2".into(),
    };
    assert_eq!(
        found(&Explanation::from(&error)),
        (ErrorKind::ProtocolRefused, vec![])
    );
    assert_eq!(
        explain(&error.to_string()).kind(),
        ErrorKind::ProtocolRefused
    );
}

#[test]
fn authentication_required() {
    let error = AgentError::Agent {
        message: "Authentication required".into(),
    };
    assert_eq!(Explanation::from(&error).kind(), ErrorKind::AuthRequired);
    assert_eq!(explain(&error.to_string()).kind(), ErrorKind::AuthRequired);
}

#[test]
fn unreachable_services() {
    for message in [
        "connect ECONNREFUSED 127.0.0.1:11434",
        "could not connect to the model server",
        "llamacpp: authentication failed ($LLAMA_API_KEY)",
    ] {
        let error = AgentError::Agent {
            message: message.into(),
        };
        assert_eq!(
            Explanation::from(&error).kind(),
            ErrorKind::Unreachable,
            "{message}"
        );
        assert_eq!(
            explain(&error.to_string()).kind(),
            ErrorKind::Unreachable,
            "{message}"
        );
    }
}

#[test]
fn an_agent_that_stopped() {
    let crash = AgentError::Exited {
        detail: "Process exited with exit status: 3: panic".into(),
    };
    assert_eq!(Explanation::from(&crash).kind(), ErrorKind::AgentStopped);
    assert_eq!(explain(&crash.to_string()).kind(), ErrorKind::AgentStopped);
    assert_eq!(explain("the agent stopped").kind(), ErrorKind::AgentStopped);
}

#[test]
fn an_agent_that_reported_an_error() {
    let error = AgentError::Agent {
        message: "exceeded maximum tool call iterations (40)".into(),
    };
    let explanation = Explanation::from(&error);
    assert_eq!(explanation.kind(), ErrorKind::AgentReported);
    assert!(explanation.detail().contains("iterations (40)"));
    assert_eq!(explain(&error.to_string()).kind(), ErrorKind::AgentReported);
}

#[test]
fn stopped_while_starting_and_shutting_down() {
    let stopped = ManagerError::StoppedWhileStarting {
        agent: "alice".into(),
    };
    assert_eq!(
        Explanation::from(&stopped).kind(),
        ErrorKind::StoppedWhileStarting
    );
    assert_eq!(
        explain(&stopped.to_string()).kind(),
        ErrorKind::StoppedWhileStarting
    );
    assert_eq!(
        Explanation::from(&ManagerError::ShuttingDown).kind(),
        ErrorKind::ShuttingDown
    );
    assert_eq!(
        explain("Sidekicks is quitting").kind(),
        ErrorKind::ShuttingDown
    );
}

#[test]
fn unknown_agent_names_it() {
    let error = ManagerError::UnknownAgent {
        agent: "zoe".into(),
    };
    let expected = (ErrorKind::UnknownAgent, vec![("agent", "zoe")]);
    assert_eq!(found(&Explanation::from(&error)), expected);
    assert_eq!(found(&explain(&error.to_string())), expected);
    let edit = EditError::UnknownAgent { name: "zoe".into() };
    assert_eq!(found(&Explanation::from(&edit)), expected);
    assert_eq!(found(&explain(&edit.to_string())), expected);
}

#[test]
fn limit_reached_gives_the_limit() {
    let error = ManagerError::LimitReached {
        busy: vec!["alice".into(), "bob".into()],
        limit: 2,
    };
    let expected = (ErrorKind::LimitReached, vec![("limit", "2")]);
    assert_eq!(found(&Explanation::from(&error)), expected);
    assert_eq!(found(&explain(&error.to_string())), expected);
}

#[test]
fn configuration_errors() {
    let invalid = Config::parse(
        "version: 1\nagents: [\n",
        Path::new("/c.yaml"),
        &Environment::default(),
    )
    .unwrap_err();
    let explanation = Explanation::from(&invalid);
    assert_eq!(explanation.kind(), ErrorKind::ConfigInvalid);
    assert!(
        explanation.detail().contains("/c.yaml"),
        "{}",
        explanation.detail()
    );
    assert_eq!(
        Explanation::from(&EditError::AgentsNotAList).kind(),
        ErrorKind::ConfigInvalid
    );

    let read = ConfigError::Read {
        path: PathBuf::from("/c.yaml"),
        source: io::Error::from(io::ErrorKind::NotFound),
    };
    assert_eq!(
        found(&Explanation::from(&read)),
        (ErrorKind::ConfigUnreadable, vec![("file", "/c.yaml")])
    );
    let write = ConfigError::Write {
        path: PathBuf::from("/c.yaml"),
        source: io::Error::from(io::ErrorKind::PermissionDenied),
    };
    let edit = EditError::Config(write);
    assert_eq!(
        found(&Explanation::from(&edit)),
        (ErrorKind::ConfigUnwritable, vec![("file", "/c.yaml")])
    );
}

#[test]
fn an_unknown_error_keeps_its_text() {
    let explanation = explain("  something odd happened \n");
    assert_eq!(found(&explanation), (ErrorKind::Unknown, vec![]));
    assert_eq!(explanation.detail(), "something odd happened");
}

#[test]
fn every_value_is_a_variable_of_its_kind() {
    let samples = [
        explain("sandbox \"a\" not found"),
        explain(&unsupported_runtime(RuntimeKind::Local, Language::En)),
        explain("Sidekicks could not start `mm`: not found"),
        explain("did not answer within 5 seconds"),
        explain("unknown agent: zoe"),
        explain("too many agents running: 1 agent(s) busy (a), the limit is 1"),
    ];
    for explanation in samples {
        for (name, _) in explanation.values() {
            assert!(
                explanation.kind().variables().contains(&name),
                "{explanation:?}"
            );
        }
    }
    assert_eq!(ErrorKind::ALL.len(), 21);
}
