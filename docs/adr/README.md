# Architecture decision records

English only. Each record says what was decided, why, and what was rejected; the explanation pages of `docs/en` and `docs/fr` link here.

| ADR | Decision | Status |
| --- | --- | --- |
| [0001](0001-talking-to-agents.md) | Talking to agents with ACP: protocol 1, one session per (channel, agent), what is used | accepted |
| [0002](0002-ui-stack.md) | UI stack: zgui, zgui-ui, zgui-editor, zgui-terminal | accepted (macOS) |
| [0003](0003-acp-client-library.md) | ACP client library: `agent-client-protocol` 5.x | accepted |
| [0004](0004-configuration-yaml.md) | Configuration YAML: lossless editing, schema validation, strict model | accepted |
| [0005](0005-history-store.md) | History store: redb | accepted |
| [0006](0006-async-runtime.md) | Async runtime: tokio owned by the binary, UI bridge by channel | accepted |
| [0007](0007-architecture.md) | Architecture: crates, data model, events | accepted |
| [0008](0008-conversations.md) | Conversations: sessions, turns, messages, permissions | accepted |
| [0009](0009-channels.md) | Channels and multi-agent conversations | accepted |
| [0010](0010-agent-workspaces.md) | Agent workspaces: files and terminals (sbx only) | accepted |
| [0011](0011-interface-language.md) | Interface language: English default, French, one catalogue | accepted |
| [0012](0012-ci-and-release-flow.md) | CI and release flow: checks on the Mac reported as the `ci/macos` status, releases from the Mac with one command | accepted |
