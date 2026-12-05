# ADR 0010 — Agent workspaces: files and terminals

- **Status**: accepted (2026-12-05) — port of the Go version's [ADR 0007](https://git.rickub.com/bots-garden/sidekicks/src/branch/main/docs/adr/0007-agent-workspaces.md), reduced to `sbx` sandboxes (CLAUDE.md rule 9, decided 2026-12-04)
- **Issue**: [#24](https://github.com/bots-garden/sidekicks/issues/24)

## Context

In the Go version an agent ran locally, in a Docker container or in an sbx sandbox, and its workspace had three implementations. The port handles only agents in `sbx` sandboxes. sbx mounts the agent's host folder at the same path inside the sandbox, so the files are read and written on the host, and only the terminal goes through the sandbox.

## Decisions

### 1. One trait, one implementation for files

`sidekicks-workspace` defines a `Workspace` trait (location, list, read, write, remove, changes, shell) and one implementation over the host folder (#74). Paths are relative to the agent's folder, with `/`; a path leaving it (`..`, an absolute path, a symbolic link pointing out) is refused. A Go-era configuration with a `local` or `container` agent still loads, but that agent has no workspace: it is shown in the error state.

### 2. Editing safely next to a working agent

Reading returns the content and a version (a hash); writing replaces the file only if it still has that version, otherwise it reports a conflict, and writes through a temporary file renamed over the original, so the agent never reads half a file. The view offers "Take their version" or "Keep mine". Only text files are edited.

### 3. Deleting

A deletion moves the file to the system trash, so it can be put back; when the trash is on another disk, the file is deleted for good and the confirmation says so. The folder itself can never be deleted.

### 4. Following changes

Only the workspace shown is followed: the host folder is watched (except `.git` and `node_modules`), and one `workspace:changed` event is sent half a second after the last change.

### 5. Terminals

A shell runs behind a pseudo-terminal through `sbx env exec -it <folder> -- <shell>` (#82), with `zgui-terminal` in the view ([ADR 0002](0002-ui-stack.md)); full-screen programs work and the size follows the panel. Output is sent as `terminal:output` events merged per frame, never cutting a UTF-8 character. Closing the view ends the shell and everything it started.

### 6. The view

Clicking an agent opens its direct conversation; a folder button on its row opens its workspace in the centre, with the tabs Files, Terminal and Log, kept alive when another is shown.
