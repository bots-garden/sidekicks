# ADR 0002 — UI stack: zgui, zgui-ui and the zgui ecosystem

- **Status**: accepted (2026-12-05, by the owner) for macOS, the only target until 1.0.0 — verified headless on Linux (aarch64) and on macOS, real window on macOS (2026-12-04, findings in decision 7). Windows and a Linux desktop are checked after 1.0.0 in [#121](https://github.com/bots-garden/sidekicks/issues/121), which records its outcome here.
- **Date**: 2026-12-04
- **Issue**: [#18 — Spike: validate zgui on macOS and pin the toolchain](https://github.com/bots-garden/sidekicks/issues/18)
- **Replaces**: the UI stack of the Go version (Wails v3, Svelte 5, paneforge, markdown-it, Shiki, DOMPurify, CodeMirror 6, xterm.js)

## Context

The interface of the Rust port is built with [zgui](https://zgui.zortax.de), a native Rust UI framework with fine-grained reactivity, real CSS and a retained wgpu renderer; there is no webview. zgui is pre-1.0 and changes often. This spike builds a probe (`spikes/zgui-probe`) against it and answers: how does the project depend on it, which toolchain, which pieces exist for what Sidekicks needs, and how is the interface tested without a display.

## Decisions

### 1. Depend on zgui through its git source, with no `rev`, pinned by `Cargo.lock`

The core crates (`zgui`, `zgui-ui`, `zgui-ui-tokens`, the testkits) are on crates.io at 0.1.0, but `zgui-editor` and `zgui-terminal` are **git only**, and both depend on `zgui` from `git = "https://github.com/zortax/zgui"` (the default branch). Cargo treats a different source (a `rev`, a branch, crates.io) as a different package, so mixing them links **two copies of zgui whose types do not match** — the `zgui` skill's "keep testkit crates at the same revision" rule, applied to the whole tree. So:

- Every zgui crate is declared with `git = "https://github.com/zortax/zgui"` and nothing else (a `[workspace.dependencies]` entry, so it is written once).
- The revision is **pinned by `Cargo.lock`**, which is committed. The probe resolved `zgui` to `b985e192` (2026-11-29), `zgui-editor` to `4dc57486` (2026-10-17) and `zgui-terminal` to `874c8d2f` (2026-11-06), with a single `zgui` package in the lock file.
- **A bump is its own change**: `cargo update -p zgui` (and the ecosystem crates), `make check`, a run of the application on macOS (and on Windows and Linux once #121 has added them), then the commit — never as a side effect of another `cargo update`.
- Moving to crates.io becomes possible when `zgui-editor` and `zgui-terminal` are published; at that point every zgui crate moves together.

### 2. Stable Rust, edition 2024

zgui's own repository pins `nightly-2026-04-16`, but only for its development (miri, the experimental console stack): its published crates declare `rust-version = "1.90"`. The probe, with the editor and the terminal, builds and passes its tests on **stable 1.99.0**. Sidekicks therefore uses stable, edition 2024, with `rust-version = "1.90"` in the workspace manifest and the exact toolchain in `rust-toolchain.toml` (components `rustfmt`, `clippy`). No nightly, no `wasm32` target (the browser backend is out of scope).

### 3. What replaces each piece of the Go interface

| Need | Go version | Rust port | Status |
| --- | --- | --- | --- |
| Resizable panels, dock | paneforge | `zgui-ui` `Resizable`, `Sidebar`; gallery blocks `app_shell`, `docking_workspace` | exists, not yet exercised |
| Components (buttons, forms, dialogs, menus, tabs, toasts, command palette, lists) | hand-made Svelte | `zgui-ui`: `Button`, `Field`/`Form`, `Dialog`/`AlertDialog`, `Tabs`, `Toast`, `Command`, `VirtualList`, `Settings`… | exists |
| Themes, tokens | CSS variables | `ThemeProvider(scheme = ColorScheme::System\|Light\|Dark)` and `--zui-*` tokens | verified (the probe mounts one) |
| Code editor (Settings, files) | CodeMirror 6 | `zgui-editor`: tree-sitter highlighting, shared `Document` between views, marks for diagnostics; grammars behind features (`lang-yaml`, `lang-json`, `lang-markdown`, `lang-rust`, `lang-toml`, `lang-python`, `lang-bash`) | verified: mounts with a language |
| Terminal | xterm.js + creack/pty | `zgui-terminal` with a `Transport` trait: `Pty` (local, `portable-pty`), `ReadWrite`, `Channels` | verified: mounts over a real PTY; `docker exec`/`sbx exec` terminals go through a custom `Transport` or a `Pty` running the command |
| Markdown in answers | markdown-it + DOMPurify | **nothing ready-made**: build it with `pulldown-cmark` into zgui elements (issue #58) | built (`sidekicks_ui::markdown`) |
| Coloured code in answers | Shiki | `zgui-editor`'s one-shot tree-sitter highlighter (`highlight`), its bundled grammars plus `tree-sitter-go`, `-javascript`, `-typescript` (MIT); colours from the theme tokens (issue #59) | decided by measurement (2026-12-06, release build, Linux arm64, 300-line blocks): tree-sitter 6–44 ms to compile a grammar's query the first time, then about 2 ms per block; `syntect` (`default-fancy`) 40–73 ms per block; tree-sitter adds 9 crates, `syntect` 48 |
| Mermaid diagrams, SVG | Mermaid in the webview | `zgui-svg` (usvg) draws SVG; a Rust Mermaid renderer must produce it (issue #80) | to decide |
| Native file dialog | Wails dialog | **not in zgui**: a separate crate such as `rfd` | to verify |
| Drop of files | webview drop | window drop events exist in `zgui-platform-winit` / the event vocabulary | to verify |
| Several windows | Wails windows | `use_windows`, `WindowOptions`, example `windows.rs` | exists |

### 4. How the interface is tested

Three layers exist and work in the sandbox without a display or a GPU (the probe has three passing tests):

- `zgui-testkit-view`: mounts a view in a `Window`, runs frames, and exposes the tree (`text_content`, `classes`, `semantics`, `ui_state`, `node_count`), the transcript and a click/key dispatcher. This is the layer of most Sidekicks tests (issue #29).
- `zgui-platform-headless`: the complete application pipeline without desktop or GPU: layout, accessibility, the application loop.
- `zgui-testkit-scene`: the frame loop and a scene transcript, for painting and goldens.

A view is never verified only by launching a window.

### 5. Linux windowing

`zgui` picks `zgui-platform-wayland` when `WAYLAND_DISPLAY` is set and `zgui-platform-winit` (X11, macOS, Windows) otherwise; `ZGUI_PLATFORM=winit|wayland` overrides it, and `ZGUI_BACKENDS=vulkan|gl|none` restricts the GPU backends. Both X11 and Wayland sessions are therefore supported by the same binary. A Linux package declares both sets of libraries.

### 6. System libraries on Linux

`cargo check` of the probe needed, on Debian trixie: `build-essential pkg-config libfontconfig-dev libfreetype-dev libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-dev libx11-xcb-dev libxcb1-dev libxcursor-dev libxi-dev libxrandr-dev libvulkan-dev libegl-dev libudev-dev libssl-dev` (the full set is installed by `scripts/setup-dev-env.sh` and by the `sidekicks-dev` sbx kit). Running a window additionally needs a Vulkan or GL driver at run time.

**The minimal set (determined 2026-12-05, #116, at zgui `b985e192`, from the dependency graph for `x86_64-unknown-linux-gnu`):**

- **To build and to run the headless tests**: a C linker (gcc, from `rust-toolchain-kit`), `make` (the Makefile), `pkg-config`, `libxkbcommon-dev` (smithay-client-toolkit 0.20 finds `xkbcommon` through pkg-config in its build script, and `xkbcommon` 0.8 links it) and `libfontconfig-dev` (yeslogic-fontconfig-sys links fontconfig unless `RUST_FONTCONFIG_DLOPEN` is set; it brings `libfreetype-dev`). Nothing else is linked at build time.
- **To open a window**, loaded at run time with `dlopen`, never at build time: Wayland (`wayland-sys` with `dlopen`), X11 and xcb (`x11-dl`, `x11rb` with `dl-libxcb`), `libxkbcommon-x11` (`xkbcommon-dl`), the Vulkan loader (`ash`, `loaded`) or EGL (`khronos-egl`, `dynamic`), as the runtime packages of a desktop distribution.
- **Not needed at all**: `libudev-dev` and `libssl-dev` (no crate of the tree links udev or OpenSSL). They stay in the setup script and the kit until the list is trimmed in its own change, verified by a build in a sandbox that has only the minimal set (this sandbox's Docker has too little disk for a zgui build in a container).

### 7. Findings of the first window, on macOS (2026-12-04)

macOS 27.2, arm64, Rust 1.99.0, zgui `b985e192`. The window opens; the button, the terminal over a real PTY (typing, scrollback, a scroll bar) and the YAML editor (typing, line numbers) work.

- **Style the editor and the terminal from the theme tokens.** Both draw their text with the CSS `color` of the element (the editor also its background with `background`); the terminal keeps its own colours otherwise. A probe that set none drew black text, unreadable on a dark surface, whatever the scheme. The interface crates give them `color: var(--zui-color-foreground)` and a background from the tokens, and set the `--syntax-*` and `--terminal-*` custom properties for the syntax colours.
- **Give the editor an explicit, non-shrinking height** next to a terminal that fills the rest (`flex-shrink: 0`, `min-height`): in a column with a terminal it was laid out with no height.
- **`ColorScheme::System` is read when the window opens but did not follow a change of the macOS appearance made while it was open**, and `PROBE_WINDOW=light` (`App::with_theme`) left a dark window dark. The runtime does handle `SurfaceEvent::ColorSchemeChanged` (it is tested with injected events in zgui's `theme_flip` test), so the gap is between the platform and the runtime on this macOS, not established further. Until it is understood, Sidekicks offers an explicit light/dark choice next to "system" and treats "system" as "at start-up"; whether it follows live changes is followed in [#135](https://github.com/bots-garden/sidekicks/issues/135) (and re-checked on Windows and Linux in #121); a candidate report to zgui.
- **Open: the terminal draws small boxes next to the names of a column-formatted `ls`** (BSD `ls` pads with tabs); `ls -1` is fine. Cause not established; followed in [#136](https://github.com/bots-garden/sidekicks/issues/136).

## Not verified

- **A real window on Windows and on a Linux desktop** (macOS: see decision 7). In this sandbox a window cannot be shown: under Xvfb with `ZGUI_PLATFORM=winit`, zgui reaches the GPU step and fails with `GpuUnavailable`: the software Vulkan driver (lavapipe, `mesa-vulkan-drivers`) reports "Failed to detect any valid GPUs", and the GL adapter (llvmpipe) is rejected because the X11 surface is not compatible with it. This is a limit of the sandbox, not of zgui. Since 2026-12-05 this is no longer a condition of this decision: Windows and Linux come after 1.0.0 and are checked in #121 (run `spikes/zgui-probe`, or the application by then).
- Native file dialogs, drop of files, `Resizable` and `Command` in a Sidekicks-like layout, performance of a long streamed Markdown message.

## Consequences

- The workspace manifest declares the zgui crates once, from git with no `rev`, and commits `Cargo.lock`.
- `rust-toolchain.toml` pins stable; the sbxenv files and `scripts/setup-dev-env.sh` carry the system libraries.
- Markdown rendering (#58), Mermaid (#80) and the native file dialog are risks that get their own spikes inside their issues, early in their milestones.
- `spikes/zgui-probe` is kept as the seed of #29 (its three tests are the model for the headless UI tests) and deleted by #29. It reads `PROBE_SCHEME` (`system|light|dark`) and `PROBE_WINDOW` (`light|dark`) to reproduce the theme findings.
- A zgui upgrade is a deliberate change (decision 1), never silent.
