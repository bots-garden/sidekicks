// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Checks a real agent with `sidekicks-acp`: handshake, one turn, and (with `--cancel`) a
//! `session/cancel` sent while the turn runs.
//!
//! ```text
//! cargo run -p sidekicks-acp --example acp_check -- [--cancel] [--workdir <dir>] <folder> <program> [args…]
//! cargo run -p sidekicks-acp --example acp_check -- --workdir agents/claude/workspace agents/claude claude-agent-acp
//! cargo run -p sidekicks-acp --example acp_check -- --workdir agents/mini-me agents/mini-me mm --acp
//! ```
//!
//! `<folder>` holds the agent's `sbxenv.yaml` (`sbx env create --force <folder>` first).
//! `--workdir` is where the program starts inside the sandbox (`sbx env exec -w`) and the folder
//! of the session; without it, the session works in `<folder>`. Set `PROMPT` to change the
//! question.
//!
//! With `--cancel`, the turn is cancelled as soon as the agent asks for a permission (the
//! request is then answered two seconds late), or 300 ms after its answer starts streaming,
//! whichever comes first: an agent that never asks (Claude in `bypassPermissions` mode, mm with
//! `yolo: on`) is still cancelled mid-answer. The default prompt asks for a long story, so the
//! turn is still running then.

#![allow(clippy::print_stdout, clippy::print_stderr)] // A command-line tool prints.

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sidekicks_acp::{
    AgentCommand, ClientHandler, Connection, PendingAnswer, PermissionAnswer, PermissionKind,
    PermissionRequest, SessionId, Update,
};

/// How long the answer streams before `--cancel` stops it: short, because a fast agent writes
/// a whole short answer in a second or two.
const STREAMING_BEFORE_CANCEL: Duration = Duration::from_millis(300);

/// What makes the watcher send `session/cancel`.
#[derive(Default)]
struct CancelTriggers {
    /// A permission request is open.
    permission: bool,
    /// When the answer started streaming.
    streaming_since: Option<Instant>,
}

/// Prints what the agent says and notes what the `--cancel` watcher waits for.
struct Printer {
    cancel: bool,
    triggers: Mutex<CancelTriggers>,
}

impl ClientHandler for Printer {
    fn update(&self, _session: &SessionId, update: Update) {
        match update {
            Update::Message(text) => {
                self.triggers
                    .lock()
                    .unwrap()
                    .streaming_since
                    .get_or_insert_with(Instant::now);
                print!("{text}");
            }
            Update::ToolCall(call) => println!("\n[tool call] {}", call.title),
            Update::Plan(entries) => println!("\n[plan] {} steps", entries.len()),
            Update::Usage(usage) => println!("\n[usage] {} of {} tokens", usage.used, usage.size),
            Update::Commands(commands) => println!("\n[commands] {}", commands.len()),
            _ => {}
        }
        let _ = std::io::stdout().flush();
    }

    fn request_permission(&self, request: PermissionRequest) -> PendingAnswer {
        println!("\n[permission] {}", request.title);
        if self.cancel {
            self.triggers.lock().unwrap().permission = true;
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

/// The command line, once read.
struct Options {
    cancel: bool,
    workdir: Option<PathBuf>,
    folder: PathBuf,
    program: String,
    args: Vec<String>,
}

fn options() -> Options {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut cancel = false;
    let mut workdir = None;
    loop {
        match args.first().map(String::as_str) {
            Some("--cancel") => {
                cancel = true;
                args.remove(0);
            }
            Some("--workdir") if args.len() > 1 => {
                workdir = Some(absolute(&args[1]));
                args.drain(..2);
            }
            _ => break,
        }
    }
    if args.len() < 2 {
        eprintln!("usage: acp_check [--cancel] [--workdir <dir>] <folder> <program> [args…]");
        std::process::exit(2);
    }
    Options {
        cancel,
        workdir,
        folder: absolute(&args[0]),
        program: args[1].clone(),
        args: args[2..].to_vec(),
    }
}

fn absolute(path: &str) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| panic!("{path} does not exist"))
}

/// Sends `session/cancel` once a permission is open, or shortly after the answer starts.
async fn watch(connection: Arc<Connection>, printer: Arc<Printer>, session: SessionId) {
    loop {
        tokio::time::sleep(Duration::from_millis(50)).await;
        let why = {
            let triggers = printer.triggers.lock().unwrap();
            if triggers.permission {
                Some("a permission is open")
            } else if triggers
                .streaming_since
                .is_some_and(|since| since.elapsed() >= STREAMING_BEFORE_CANCEL)
            {
                Some("the answer has started streaming")
            } else {
                None
            }
        };
        if let Some(why) = why {
            println!("\n[cancel] sending session/cancel: {why}");
            connection.cancel(&session).expect("cancel sent");
            return;
        }
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let options = options();
    let command = match &options.workdir {
        Some(workdir) => AgentCommand::sbx_in(
            &options.folder,
            workdir,
            &options.program,
            options.args.clone(),
        ),
        None => AgentCommand::sbx(&options.folder, &options.program, options.args.clone()),
    };
    println!("$ {command}");
    let printer = Arc::new(Printer {
        cancel: options.cancel,
        triggers: Mutex::default(),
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
    let cwd = options.workdir.as_ref().unwrap_or(&options.folder);
    let session = connection.new_session(cwd).await.expect("a session");
    let default_prompt = if options.cancel {
        "Write a story of at least 1500 words about a lighthouse keeper, without using any tool."
    } else {
        "Run the shell command `ls` in the current folder, then say how many entries it lists."
    };
    let prompt = std::env::var("PROMPT").unwrap_or_else(|_| default_prompt.to_owned());
    let watcher = options
        .cancel
        .then(|| tokio::spawn(watch(connection.clone(), printer.clone(), session.clone())));
    let stop = connection.prompt(&session, &prompt).await;
    println!("\n[turn ended] {stop:?}");
    if let Some(watcher) = watcher {
        watcher.abort();
    }
    tokio::time::sleep(Duration::from_millis(2500)).await;
    match Arc::into_inner(connection) {
        Some(connection) => println!("[closed] {:?}", connection.close().await),
        None => println!("[closed] still shared"),
    }
}
