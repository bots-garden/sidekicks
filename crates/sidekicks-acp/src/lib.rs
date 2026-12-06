// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The Agent Client Protocol client over stdio.
//!
//! Wraps the `agent-client-protocol` crate (ADR 0003), protocol version 1; its types never
//! leave this crate. It is runtime-agnostic: [`Connection::open`] takes the function that runs
//! its background task (ADR 0006).
//!
//! ```no_run
//! use std::path::Path;
//! use std::sync::Arc;
//! use sidekicks_acp::{AgentCommand, ClientHandler, Connection, PendingAnswer, PermissionAnswer,
//!     PermissionRequest, SessionId, Update};
//!
//! struct Print;
//! impl ClientHandler for Print {
//!     fn update(&self, _session: &SessionId, update: Update) {
//!         if let Update::Message(text) = update { print!("{text}"); }
//!     }
//!     fn request_permission(&self, _request: PermissionRequest) -> PendingAnswer {
//!         Box::pin(async { PermissionAnswer::Cancelled })
//!     }
//! }
//!
//! # async fn run() -> Result<(), sidekicks_acp::AgentError> {
//! let folder = Path::new("/agents/claude");
//! let command = AgentCommand::sbx(folder, "claude-agent-acp", Vec::<String>::new());
//! let agent = Connection::open(&command, Arc::new(Print), |task| { tokio::spawn(task); }).await?;
//! let session = agent.new_session(folder).await?;
//! agent.prompt(&session, "Say hello").await?;
//! agent.close().await
//! # }
//! ```
//!
//! Go reference: `internal/acp`. Depends on no other crate of the workspace.

mod command;
mod connection;
mod convert;
mod diff;
mod error;
mod tool_convert;
mod types;
mod update;
mod waits;

pub use command::AgentCommand;
pub use connection::{Connection, Task};
pub use diff::{ALIGN_LIMIT, Diff, DiffLine, LineChange};
pub use error::AgentError;
pub use types::{
    AgentInfo, ClientHandler, PendingAnswer, PermissionAnswer, PermissionKind, PermissionOption,
    PermissionRequest, SessionId, StopReason,
};
pub use update::{
    Command, PlanEntry, PlanPriority, PlanStatus, ToolCall, ToolCallUpdate, ToolKind, ToolStatus,
    Update, Usage,
};
