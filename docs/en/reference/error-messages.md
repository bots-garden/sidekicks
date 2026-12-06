# Reference: error messages

When something fails, Sidekicks says what went wrong and what to do, in the language of the interface, and keeps the technical text folded under "Technical details" for the curious. The errors of the agents, of ACP, of Docker Sandboxes (`sbx`) and of the configuration are technical; one catalogue recognises the known ones. An error that is no known one is shown as it is.

## Where errors are shown

| Place | What it shows | For a screen reader |
| --- | --- | --- |
| [The Agents panel](agents-panel.md), under an agent in the error state | Why the agent failed or is not supported | An alert named "Error: <message>" |
| [The conversation](the-conversation.md), under an answer that ended with an error | "The answer ended with an error.", then the error | A group named "Error: <message>" (kept in the history, not announced) |
| The Settings panel, after Save or Open… fails ([how to edit the configuration](../how-to/edit-or-switch-the-configuration.md)) | Why the file was not written or opened | An alert named "Error: <message>" |

Each one shows, in order: the message (in the destructive colour), what to do, then "Technical details", a fold that opens with a click, Enter or Space and holds the error's own text. An unknown error shows only its text, with no fold.

The problems of the configuration being edited are not errors of this catalogue: each one is already listed with its line and what to change ([the configuration file](configuration.md)). The status bar only counts the agents in error; the Logs panel shows what the agents write, as they write it.

## The catalogue

`{name}` is filled with the value read in the error: the program, the sandbox, the runtime, the agent, the limit, the seconds, the file.

| Entry | When | Message | What to do |
| --- | --- | --- | --- |
| `SbxNotSignedIn` | `sbx` says it is not signed in to Docker | Docker Sandboxes (sbx) needs you to be signed in to Docker. | In a terminal, run sbx login (a free Docker account is enough), then start the agent again. |
| `SbxMissing` | the program `sbx` cannot be started | Sidekicks cannot run Docker Sandboxes (sbx): it is not installed, or not where Sidekicks looks for it. | Install Docker Sandboxes, check that sbx works in a terminal, then start the agent again. |
| `SandboxMissing` | `sbx` says `sandbox "<name>" not found` (or `does not exist`, `no such sandbox`) | The sbx sandbox {sandbox} does not exist. | Create it with sbx env create in the agent's folder, or correct the agent's command in Settings. |
| `UnsupportedRuntime` | the agent's runtime is `local` (or absent) or `container` | This agent uses the runtime {runtime}, which Sidekicks does not run: only agents in Docker sandboxes are supported. | Describe the agent with an sbxenv.yaml and set runtime: type: sbx in Settings. Its entry is kept as written meanwhile. |
| `ProgramNotFound` | the agent's program does not exist (`No such file`, `not found`) | The program {program} cannot be found. | Install it, or write its full path in the agent's command in Settings, then start the agent again. |
| `ProgramNotExecutable` | the agent's program is not executable (`Permission denied`) | The program {program} cannot be run: it is not executable. | In a terminal, run chmod +x on it, then start the agent again. |
| `StartFailed` | the agent's program could not be started, for another reason | Sidekicks could not start the program {program}. | Check that it is installed and starts in a terminal, then start the agent again; the technical details say more. |
| `NoAnswer` | the agent did not finish its start within `START_TIMEOUT` | The agent did not answer within {seconds} seconds of its start. | Check that its sandbox exists and that its program speaks ACP (its log, in the Logs panel, tells more), then start it again. |
| `ProtocolRefused` | the agent answers another version of ACP than 1 | This agent speaks a version of the Agent Client Protocol that Sidekicks does not know. | Update the agent or Sidekicks, and check that the agent's command starts it in ACP mode. |
| `AuthRequired` | the agent answers `Authentication required` | The agent is not signed in: it has no API key, and nobody signed in with an account yet. | Give it its key as a secret of its sandbox (sbx secret set), or sign in in its sandbox, then start it again. |
| `Unreachable` | `connection refused`, `ECONNREFUSED`, `could not connect`, or an agent's error that points at the sandbox's network policy | The agent cannot reach a service it needs, such as its model server. | Check that the service runs; from a sandbox, sbx policy log shows whether its network policy blocks it. Then try again. |
| `AgentStopped` | the agent's process ended on its own (a crash, a kill from outside) | The agent stopped unexpectedly. | Its log, in the Logs panel, tells why. Start it again from the Agents panel. |
| `AgentReported` | the agent answered a request with an error of its own | The agent could not do what was asked. | Try again, perhaps in other words; the technical details give the agent's own message. |
| `StoppedWhileStarting` | the agent was stopped during its start | The agent was stopped while it was starting. | Start it again if you still need it. |
| `UnknownAgent` | no agent of the configuration has this name | The agent {agent} is not in the configuration. | Add it back in Settings, or talk to another agent. |
| `LimitReached` | `limits.maxRunningAgents` agents run and all are busy | Already {limit} agents are working, the most allowed at once. | Wait for one to finish, stop one in the Agents panel, or raise limits.maxRunningAgents in Settings. |
| `ShuttingDown` | Sidekicks is quitting | Sidekicks is quitting: no agent is started any more. | Open Sidekicks again to go on. |
| `ConfigInvalid` | the configuration has mistakes (Save, adding or removing an agent) | The configuration has mistakes: Sidekicks did not write it. | Fix the problems listed, each says what to change on its line, then try again. |
| `ConfigUnreadable` | a configuration file cannot be read (Open…) | Sidekicks cannot read the configuration file {file}. | Check that the file exists and that you may read it, or open another configuration. |
| `ConfigUnwritable` | the configuration file cannot be written (Save) | Sidekicks cannot write the configuration file {file}. | Check that its folder exists and that you may write in it (the file may be read-only), then save again. |
| `Unknown` | anything else | the error's own text, as it is | — |

The rules are tried in this order; the first that recognises the error wins, so an agent that stopped because its sandbox does not exist is `SandboxMissing`, not `AgentStopped`.

## For developers

| Item | Where | Role |
| --- | --- | --- |
| `ErrorKind` | `sidekicks_app::errors` | The entries of the catalogue, and the names of their values (`variables()`). |
| `Explanation` | `sidekicks_app::errors` | An entry, its values and the technical text (`detail()`). `Explanation::from(&error)` for an `AgentError`, a `ManagerError`, a `ConfigError` or an `EditError`. |
| `explain(text)` | `sidekicks_app::errors` | Recognises an error from its text (an agent's error state, the error of a turn); `ErrorKind::Unknown` otherwise. |
| `texts(kind)`, `message`, `action` | `sidekicks_ui::errors` | The message and the action of an entry, in a language (`Text::Error…` keys of the [interface language](interface-language.md)). |
| `ErrorText(error, alert)` | `sidekicks_ui::errors` | The component: `error` is a `Signal<Option<Explanation>>` (nothing is shown while it is `None`); `alert` makes it an alert rather than a group. |

Adding an entry: a variant of `ErrorKind` (with its values in `variables()`), a rule in `sidekicks-app/src/errors/rules.rs` (or a case of the typed conversions), its two texts `Error<Entry>` and `Error<Entry>Action` in both languages, its case in `texts`, a test in `crates/sidekicks-app/tests/errors.rs`, and a row in this page and its French twin. The test of `sidekicks_ui::errors` fails when a text uses a value its entry does not have.
