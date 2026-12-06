// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Sidekicks: a desktop application to talk with AI agents in channels.
//!
//! The binary owns the tokio runtime (ADR 0006), opens the zgui window (ADR 0002) with the
//! shell, and saves the layout of the window next to the preferences. It holds no logic: what
//! it shows comes from `sidekicks-ui` and, as features land, from `sidekicks-app`.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use sidekicks_app::conversation::{ChannelEvent, demo};
use sidekicks_app::events::channel;
use sidekicks_ui::conversation::ConversationViewProps;

use sidekicks_config::{Environment, default_path};
use sidekicks_ui::i18n::{Language, provide_language};
use sidekicks_ui::shell::{Layout, SHELL_CSS, ShellProps, default_panels};
use sidekicks_ui::t;
use sidekicks_ui::theme::SidekicksThemeProps;
use zgui::prelude::*;
use zgui::reactive::RenderEffect;

/// Where the layout is saved: `layout.json` next to the default configuration file, in the
/// user's configuration folder (`~/Library/Application Support/sidekicks/` on macOS).
fn layout_path() -> Option<PathBuf> {
    default_path(&Environment::from_system())
        .and_then(|config| config.parent().map(|folder| folder.join("layout.json")))
}

/// The centre of the window: the conversation with the demonstration agent when
/// `SIDEKICKS_DEMO=1` (to check the conversation view before the channels reach real agents,
/// #68), the welcome text otherwise.
fn centre() -> AnyView {
    if std::env::var("SIDEKICKS_DEMO").as_deref() != Ok("1") {
        return AnyView::new(view! {
            column(class = "sk-welcome") {
                text {{t!(Welcome)}}
                text {{t!(WelcomeNext)}}
            }
        });
    }
    let (emitter, receiver) = channel::<ChannelEvent>();
    let service = demo::demo(
        Arc::new(emitter),
        Arc::new(|task| {
            tokio::spawn(task);
        }),
    );
    AnyView::new(view! {
        ConversationView(
            channel = "demo".to_owned(),
            agent = demo::AGENT.to_owned(),
            service = Rc::new(service),
            events = receiver,
        )
    })
}

/// The window's content: the theme, the shell, and the effect that saves the layout.
#[component]
fn Root() -> impl IntoView {
    // English until `ui.language` of the configuration is read here (#36/#45 wire it).
    provide_language(RwSignal::new(Language::English));
    let path = layout_path();
    let layout = RwSignal::new(path.as_deref().map(Layout::load).unwrap_or_default());
    let saving = RenderEffect::new(move |_| {
        let current = layout.get();
        if let Some(path) = &path {
            // A layout that cannot be saved is not worth interrupting the person for.
            let _ = current.save(path);
        }
    });
    on_cleanup_local(move || drop(saving));
    view! {
        SidekicksTheme {
            Shell(
                registry = default_panels(),
                layout = layout,
                status = "Sidekicks".to_owned(),
            ) {
                {centre()}
            }
        }
    }
}

fn main() -> Result<(), zgui::Error> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("the system lets Sidekicks start its threads");
    // Our runtime, not `install()`'s: its guard would drop the runtime with
    // `shutdown_background`, abandoning agents still being stopped (ADR 0006).
    let _background = zgui::tokio::install_handle(runtime.handle().clone())
        .expect("the runtime is installed once");
    let mut application = app()
        .with_title("Sidekicks")
        .with_size(1200.0, 800.0)
        .with_min_size(720.0, 480.0)
        .with_stylesheet(SHELL_CSS);
    if cfg!(target_os = "macos") {
        // The content runs under the window buttons; the shell leaves them room.
        application = application.with_decorations(zgui::platform::Decorations::NoTitleBar);
    }
    application.run(|| view! { Root() })
}
