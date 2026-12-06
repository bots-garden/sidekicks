// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The `afterStop` command: run each time an agent's process ends, in its workspace, with its
//! environment; what it prints goes to the agent's log.

use std::process::Stdio;

use sidekicks_config::{Agent, CommandLine};

use crate::process::LogSink;

/// The prefix of the log lines of an `afterStop` command.
pub const AFTER_STOP_PREFIX: &str = "afterStop: ";

/// Runs `command` (the `afterStop` of `agent`) in the agent's workspace with the agent's
/// environment added to Sidekicks' own, and writes what it prints (standard output, then
/// standard error) to `log`, one line at a time, prefixed with `afterStop: `. A failure to run
/// or a non-zero exit is logged too. Dropping the future kills the command.
///
/// Needs a tokio runtime with its I/O and process drivers.
///
/// ```no_run
/// # async fn run(agent: sidekicks_config::Agent) {
/// use std::sync::Arc;
/// use sidekicks_agents::run_after_stop;
///
/// if let Some(command) = &agent.after_stop {
///     run_after_stop(&agent, command, Arc::new(|line| println!("{line}"))).await;
/// }
/// # }
/// ```
pub fn run_after_stop(
    agent: &Agent,
    command: &CommandLine,
    log: LogSink,
) -> impl Future<Output = ()> + Send + 'static {
    let mut process = tokio::process::Command::new(&command.program);
    process
        .args(&command.args)
        .current_dir(&agent.workspace)
        .envs(&agent.env)
        .stdin(Stdio::null())
        .kill_on_drop(true);
    async move {
        match process.output().await {
            Ok(output) => {
                for stream in [&output.stdout, &output.stderr] {
                    String::from_utf8_lossy(stream)
                        .lines()
                        .filter(|line| !line.trim().is_empty())
                        .for_each(|line| log(format!("{AFTER_STOP_PREFIX}{line}")));
                }
                if !output.status.success() {
                    log(format!("{AFTER_STOP_PREFIX}{}", output.status));
                }
            }
            Err(error) => log(format!("{AFTER_STOP_PREFIX}{error}")),
        }
    }
}
