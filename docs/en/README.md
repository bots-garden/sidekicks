# Sidekicks documentation (English)

Organised with the [Diátaxis](https://diataxis.fr) method, in four kinds of pages: **tutorials** teach by doing, **how-to guides** solve one task, **reference** pages describe exactly, **explanation** pages say why. Pages are added as features land, in English and in French at the same time (`make lint-docs` checks that both languages have the same pages); this index lists what exists. Tutorials will come with the first version people can use.

## How-to guides

For people who use Sidekicks:

- [How to edit or switch the configuration](how-to/edit-or-switch-the-configuration.md): the Settings panel, its checked editor, Save, Revert, Open… and the recent files.

For people who develop Sidekicks:

- [What the owner checks before v0.2.0 (test guide, 2026-12-06)](how-to/test-2026-12-06-2200-what-the-owner-checks-before-v0.2.0.md): **start here** — the conversation, tool and permission cards, panels and errors, VoiceOver, real agents, in one page.
- [How to re-check the ACP client with real agents (test guide, 2026-12-06)](how-to/test-2026-12-06-0048-how-to-recheck-the-acp-client-with-real-agents.md): replaces part 1 of the next entry (`--workdir`, a cancel that works with Claude).
- [What the owner checks before v0.1.0 (test guide, 2026-12-05)](how-to/test-2026-12-05-2324-what-the-owner-checks-before-v0.1.0.md): real agents (#39), the window (#48, #49), the development kit (#116), in one page.
- [How to run the tests](how-to/run-the-tests.md): `make check`, focused runs, and what to do when a check fails.
- [How to run the CI on the Mac](how-to/run-the-ci-on-the-mac.md): `make ci PR=<n>`, the `ci/macos` status a pull request needs before it is merged.
- [How to write an interface test](how-to/write-an-interface-test.md): mount a view without a display, find elements by name or role, click, press keys, assert.
- [How to check the window on the Mac (test guide, 2026-12-05)](how-to/test-2026-12-05-2132-how-to-check-the-window-on-the-mac.md): title bar, colours, resizing, panels and the saved layout (issues #48, #49).
- [How to check the ACP client with real agents (test guide, 2026-12-05)](how-to/test-2026-12-05-2036-how-to-check-the-acp-client-with-real-agents.md): the handshake, a turn and a cancel during a permission, against the demo agents on the Mac (issue #39).
- [How to set up the development sandbox](how-to/set-up-the-development-sandbox.md): the network hosts to allow, the secret to set, and the setup script.
- [How to test the spikes (test guide, 2026-12-04 16:50)](how-to/test-2026-12-04-1650-how-to-test-the-spikes.md): run the three probes, what you should see, and the checks only the owner can do on a real machine.
- [How to test the real agents (test guide, 2026-12-04 17:55)](how-to/test-2026-12-04-1755-how-to-test-the-real-agents.md): the ACP probe against Claude, Antigravity, Codex and mini-me, command by command (superseded by the next entry).
- [How to test the real agents with `sbx env` (test guide, 2026-12-04 18:20)](how-to/test-2026-12-04-1820-how-to-test-the-real-agents-with-sbx-env.md): the same, started from each agent's `sbxenv.yaml` with `sbx env create`, `exec` and `rm`.
- [How to test the async probe (test guide, 2026-12-04 19:00)](how-to/test-2026-12-04-1900-how-to-test-the-async-probe.md): the automated checks of issue #21 and the real-window checks only the owner can do on a Mac.

## Reference

- [The Agents panel](reference/agents-panel.md): the list of agents, their avatars, states and actions, and the direct conversation.
- [Agent states and transitions](reference/agent-states.md): when an agent starts and stops, the limit of running agents, unsupported runtimes, `afterStop`, quitting, logs and events.
- [The configuration file](reference/configuration.md): its keys, defaults, durations, unsupported runtimes, validation messages, where it is looked for.
- [The Makefile targets](reference/make-targets.md): every target, the configuration files, the lints and the licence header.
- [The events](reference/events.md): the event bus, the catalogue, which events merge, and the permission requests.
- [The status bar and the Logs panel](reference/status-bar-and-logs.md): the running agents and those in error, the log of an agent, streamed only while it is shown.
- [The theme and the logo](reference/theme-and-logo.md): `ui.theme`, the colours, the contrast rules, the logo and icon files.
- [The window](reference/the-window.md): the dock, the panels, the saved layout, the macOS title bar.
- [The language of the interface](reference/interface-language.md): the text table, `t!`, the live switch, the rules for adding texts.
- [Error messages](reference/error-messages.md): where errors are shown, and the catalogue of known failures with their message and what to do.
- [The conversation](reference/the-conversation.md): messages and their parts, the turn line, the queue, Stop, the stuck-agent banner, the message box, following the answer.

## Explanation

- [The architecture of the workspace](explanation/architecture.md): the crates, their layers, and how the rules are checked.
- [Permissions](explanation/permissions.md): why options are read by kind, why "never" comes before "reject once", and why Stop always ends the turn.

## Architecture decisions

[`../adr/`](../adr/) (English only).
