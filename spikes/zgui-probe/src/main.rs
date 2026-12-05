//! Opens one window with the pieces Sidekicks needs: a themed card with a button, a YAML editor
//! and a terminal on a local shell. Run it with `cargo run` on each platform and report what you see
//! in issue #18. On Linux under a compositor-less X session, set `ZGUI_PLATFORM=winit`.
//!
//! The text of the editor and of the terminal is the CSS `color` of the element and the editor's
//! background is its `background`: with none set they draw black text (first macOS run, #18), so
//! the probe takes them from the theme tokens.
//!
//! Two variables, to find out who decides the colours (issue #18, macOS: dark text on a dark
//! background and no reaction to the system appearance):
//!
//! * `PROBE_SCHEME=system|light|dark`: the scheme the `ThemeProvider` presents (default `system`);
//! * `PROBE_WINDOW=light|dark`: asks the window itself for a theme (default: the desktop's).

use portable_pty::CommandBuilder;
use zgui::prelude::*;
use zgui_editor::EditorProps;
use zgui_terminal::transport::Pty;
use zgui_terminal::TerminalProps;
use zgui_ui::prelude::*;
use zgui_ui_tokens::prelude::*;

const SAMPLE: &str = "version: 1\nagents:\n  - name: alice\n    command: mm\n";

#[cfg(windows)]
const SHELL: &str = "cmd.exe";
#[cfg(not(windows))]
const SHELL: &str = "/bin/sh";

#[component]
fn Probe() -> impl IntoView {
    let presses = RwSignal::new(0);
    let transport = Pty::spawn(CommandBuilder::new(SHELL)).expect("a shell");

    view! {
        ThemeProvider(scheme = scheme()) {
            column(class = "probe") {
                Card {
                    CardHeader { CardTitle {"Sidekicks probe"} }
                    CardContent {
                        Button(on:click = move |_| presses.update(|n| *n += 1)) {
                            {move || format!("Pressed {} times", presses.get())}
                        }
                    }
                }
                Editor(class = "probe-editor", text = SAMPLE, language = "yaml")
                Terminal(class = "probe-terminal", transport = transport)
            }
        }
    }
}

const STYLE: &str = css!(
    ".probe { gap: 12px; padding: 12px; height: 100%;
        background: var(--zui-color-background); color: var(--zui-color-foreground); }
    .probe-editor { height: 160px; min-height: 160px; flex-shrink: 0; background: var(--zui-color-card); }
    .probe-terminal { flex: 1; min-height: 0; background: var(--zui-color-card); --terminal-background: var(--zui-color-card); }"
);

/// The scheme named by `PROBE_SCHEME`; anything else is `system`.
fn scheme() -> ColorScheme {
    match std::env::var("PROBE_SCHEME").as_deref() {
        Ok("light") => ColorScheme::Light,
        Ok("dark") => ColorScheme::Dark,
        _ => ColorScheme::System,
    }
}

fn main() -> Result<(), zgui::Error> {
    let mut application = app()
        .with_title("Sidekicks — zgui probe")
        .with_stylesheet(STYLE);
    match std::env::var("PROBE_WINDOW").as_deref() {
        Ok("light") => application = application.with_theme(zgui::platform::ColorScheme::Light),
        Ok("dark") => application = application.with_theme(zgui::platform::ColorScheme::Dark),
        _ => {}
    }
    application.run(|| view! { Probe() })
}
