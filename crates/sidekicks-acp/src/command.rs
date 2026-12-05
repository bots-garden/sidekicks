// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! How an agent is started: a program, its arguments and its environment.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

/// The command that starts an agent speaking ACP on its standard input and output.
///
/// In Sidekicks an agent always runs in its `sbx` sandbox, so the command is built with
/// [`AgentCommand::sbx`]; [`AgentCommand::new`] is for tests and tools.
///
/// ```
/// use sidekicks_acp::AgentCommand;
/// use std::path::Path;
///
/// let claude = AgentCommand::sbx(Path::new("/agents/claude"), "claude-agent-acp", Vec::<String>::new());
/// assert_eq!(
///     claude.to_string(),
///     "sbx env exec -i /agents/claude -- claude-agent-acp"
/// );
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentCommand {
    program: String,
    args: Vec<String>,
    env: BTreeMap<String, String>,
}

impl AgentCommand {
    /// A command that runs `program` with no argument.
    ///
    /// ```
    /// use sidekicks_acp::AgentCommand;
    ///
    /// let echo = AgentCommand::new("python3").arg("agent.py").env("DEBUG", "1");
    /// assert_eq!(echo.to_string(), "python3 agent.py");
    /// ```
    pub fn new(program: impl Into<String>) -> Self {
        Self {
            program: program.into(),
            args: Vec::new(),
            env: BTreeMap::new(),
        }
    }

    /// The command that runs `program` (with `args`) inside the sandbox of the agent whose
    /// folder is `folder`: `sbx env exec -i <folder> -- <program> <args>…`. `sbx` finds the
    /// sandbox from the `sbxenv.yaml` of the folder (ADR 0003). The program starts in the
    /// sandbox's default folder; see [`AgentCommand::sbx_in`] to choose it.
    pub fn sbx<I, S>(folder: &Path, program: &str, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self::sbx_command(folder, None, program, args)
    }

    /// The same, with the program started in `workdir`: `sbx env exec -i -w <workdir> <folder>
    /// -- <program> <args>…`. `workdir` must exist inside the sandbox (the sandbox mounts the
    /// agent's workspace at the same path). `mm` needs it: it reads `.mm/agent.yaml` from the
    /// folder it starts in.
    ///
    /// ```
    /// use sidekicks_acp::AgentCommand;
    /// use std::path::Path;
    ///
    /// let folder = Path::new("/agents/mini-me");
    /// let mm = AgentCommand::sbx_in(folder, folder, "mm", ["--acp"]);
    /// assert_eq!(
    ///     mm.to_string(),
    ///     "sbx env exec -i -w /agents/mini-me /agents/mini-me -- mm --acp"
    /// );
    /// ```
    pub fn sbx_in<I, S>(folder: &Path, workdir: &Path, program: &str, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self::sbx_command(folder, Some(workdir), program, args)
    }

    fn sbx_command<I, S>(folder: &Path, workdir: Option<&Path>, program: &str, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let mut command = Self::new("sbx").args(["env", "exec", "-i"]);
        if let Some(workdir) = workdir {
            command = command.arg("-w").arg(workdir.display().to_string());
        }
        command
            .arg(folder.display().to_string())
            .arg("--")
            .arg(program)
            .args(args)
    }

    /// Adds one argument.
    #[must_use]
    pub fn arg(mut self, arg: impl Into<String>) -> Self {
        self.args.push(arg.into());
        self
    }

    /// Adds several arguments.
    #[must_use]
    pub fn args<I, S>(mut self, args: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }

    /// Sets an environment variable of the process.
    #[must_use]
    pub fn env(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.env.insert(name.into(), value.into());
        self
    }

    /// The program.
    #[must_use]
    pub fn program(&self) -> &str {
        &self.program
    }

    /// The arguments.
    #[must_use]
    pub fn arguments(&self) -> &[String] {
        &self.args
    }

    pub(crate) fn environment(&self) -> &BTreeMap<String, String> {
        &self.env
    }
}

impl fmt::Display for AgentCommand {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.program)?;
        for arg in &self.args {
            write!(formatter, " {arg}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sbx_command_puts_the_program_after_the_double_dash() {
        let mm = AgentCommand::sbx(Path::new("/agents/mini-me"), "mm", ["--acp", "--debug"]);
        assert_eq!(mm.program(), "sbx");
        assert_eq!(
            mm.arguments(),
            [
                "env",
                "exec",
                "-i",
                "/agents/mini-me",
                "--",
                "mm",
                "--acp",
                "--debug"
            ]
        );
    }

    #[test]
    fn the_working_folder_goes_to_sbx_before_the_sandbox_folder() {
        let claude = AgentCommand::sbx_in(
            Path::new("/agents/claude"),
            Path::new("/agents/claude/workspace"),
            "claude-agent-acp",
            Vec::<String>::new(),
        );
        assert_eq!(
            claude.arguments(),
            [
                "env",
                "exec",
                "-i",
                "-w",
                "/agents/claude/workspace",
                "/agents/claude",
                "--",
                "claude-agent-acp"
            ]
        );
    }

    #[test]
    fn environment_variables_are_kept_by_name() {
        let command = AgentCommand::new("agent")
            .env("B", "2")
            .env("A", "1")
            .env("B", "3");
        let names: Vec<_> = command.environment().iter().collect();
        assert_eq!(
            names,
            [
                (&"A".to_owned(), &"1".to_owned()),
                (&"B".to_owned(), &"3".to_owned())
            ]
        );
    }
}
