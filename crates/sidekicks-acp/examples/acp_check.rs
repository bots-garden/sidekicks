// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Checks a real agent with `sidekicks-acp`: handshake, one turn, and (with `--cancel`) a
//! `session/cancel` sent while a permission request is still open.
//!
//! ```text
//! cargo run -p sidekicks-acp --example acp_check -- [--cancel] <folder> <program> [args…]
//! cargo run -p sidekicks-acp --example acp_check -- agents/claude claude-agent-acp
//! cargo run -p sidekicks-acp --example acp_check -- --cancel agents/mini-me mm --acp -w "$PWD/agents/mini-me"
//! ```
//!
//! `<folder>` holds the agent's `sbxenv.yaml` (`sbx env create --force <folder>` first); the
//! session works in that folder. Set `PROMPT` to change the question.

#![allow(clippy::print_stdout, clippy::print_stderr)] // A command-line tool prints.

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use sidekicks_acp::{
    AgentCommand, ClientHandler, Connection, PendingAnswer, PermissionAnswer, PermissionKind,
    PermissionRequest, SessionId, Update,
};

/// Prints what the agent says. Permissions: allowed at once, or (with `--cancel`) left open for
/// two seconds while the turn is cancelled.
struct Printer {
    cancel: bool,
    asked: Mutex<Option<SessionId>>,
}

impl ClientHandler for Printer {
    fn update(&self, _session: &SessionId, update: Update) {
        match update {
            Update::Message(text) => print!("{text}"),
            Update::ToolCall { title, .. } => println!("\n[tool call] {title}"),
            Update::Commands(commands) => println!("\n[commands] {}", commands.len()),
            _ => {}
        }
        let _ = std::io::stdout().flush();
    }

    fn request_permission(&self, request: PermissionRequest) -> PendingAnswer {
        println!("\n[permission] {}", request.title);
        if self.cancel {
            *self.asked.lock().unwrap() = Some(request.session.clone());
            return Box::pin(async {
                tokio::time::sleep(Duration::from_secs(2)).await;
                println!("[permission] answered late (the turn should be over)");
                PermissionAnswer::Cancelled
            });
        }
        let allow = request
            .options
            .iter()
            .find(|option| option.kind == PermissionKind::AllowOnce)
            .map(|option| option.id.clone());
        Box::pin(
            async move { allow.map_or(PermissionAnswer::Cancelled, PermissionAnswer::Selected) },
        )
    }

    fn log(&self, line: &str) {
        eprintln!("[stderr] {line}");
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let cancel = args.first().is_some_and(|arg| arg == "--cancel");
    if cancel {
        args.remove(0);
    }
    if args.len() < 2 {
        eprintln!("usage: acp_check [--cancel] <folder> <program> [args…]");
        std::process::exit(2);
    }
    let folder = std::fs::canonicalize(PathBuf::from(&args[0])).expect("the agent folder exists");
    let command = AgentCommand::sbx(&folder, &args[1], args[2..].iter().cloned());
    println!("$ {command}");
    let printer = Arc::new(Printer {
        cancel,
        asked: Mutex::new(None),
    });
    let connection = match Connection::open(&command, printer.clone(), |task| {
        tokio::spawn(task);
    })
    .await
    {
        Ok(connection) => Arc::new(connection),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    };
    println!("agent: {:?}", connection.info());
    let session = connection.new_session(&folder).await.expect("a session");
    let prompt = std::env::var("PROMPT").unwrap_or_else(|_| {
        "Run the shell command `ls` in the current folder, then say how many entries it lists."
            .to_owned()
    });
    let watcher = {
        let (connection, printer) = (connection.clone(), printer.clone());
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(50)).await;
                let asked = printer.asked.lock().unwrap().take();
                if let Some(session) = asked {
                    println!("[cancel] sending session/cancel while the permission is open");
                    connection.cancel(&session).expect("cancel sent");
                    return;
                }
            }
        })
    };
    let stop = connection.prompt(&session, &prompt).await;
    println!("\n[turn ended] {stop:?}");
    watcher.abort();
    tokio::time::sleep(Duration::from_millis(2500)).await;
    match Arc::into_inner(connection) {
        Some(connection) => println!("[closed] {:?}", connection.close().await),
        None => println!("[closed] still shared"),
    }
}
