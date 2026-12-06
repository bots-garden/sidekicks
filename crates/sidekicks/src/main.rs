// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Sidekicks: a desktop application to talk with AI agents in channels.
//!
//! The binary owns the tokio runtime (ADR 0006), opens the zgui window (ADR 0002) with the
//! shell, and saves the layout of the window next to the preferences. It holds no logic: what
//! it shows comes from `sidekicks-ui` and, as features land, from `sidekicks-app`.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use sidekicks_app::config::{ConfigOptions, ConfigService, Language as FileLanguage};
use sidekicks_app::conversation::{ChannelEvent, demo};
use sidekicks_app::events::{Discard, channel};
use sidekicks_config::{
    Environment, PreferencesStore, Source, default_path, ensure_default, locate,
};
use sidekicks_ui::agents::status_line;
use sidekicks_ui::conversation::ConversationViewProps;
use sidekicks_ui::i18n::{Language, provide_language};
use sidekicks_ui::settings::{SETTINGS_CSS, provide_settings};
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

/// The configuration in use (`SIDEKICKS_CONFIG` > last opened > the default file, created if
/// missing), watched; `None` when no file can be chosen.
fn config_service() -> Option<Arc<ConfigService>> {
    let environment = Environment::from_system();
    let preferences = PreferencesStore::default_path(&environment).map(PreferencesStore::new);
    let last_opened = preferences
        .as_ref()
        .and_then(|preferences| preferences.load().last_opened);
    let location = locate(None, last_opened.as_deref(), &environment).ok()?;
    if location.source == Source::Default {
        // A file that cannot be created shows as a problem in the Settings panel.
        let _ = ensure_default(&location.path);
    }
    let options = ConfigOptions {
        preferences,
        ..ConfigOptions::default()
    };
    // Nothing listens to the events yet: the status bar and the Agents panel will (#50, #51).
    let service = ConfigService::new(location, environment, Arc::new(Discard), options);
    // Not watched: the file is still read at each launch and by Revert.
    let _ = service.watch();
    Some(service)
}

/// The language of `ui.language`, English when the file never loaded.
fn interface_language(service: Option<&ConfigService>) -> Language {
    match service
        .and_then(ConfigService::config)
        .map(|config| config.ui.language)
    {
        Some(FileLanguage::Fr) => Language::French,
        _ => Language::English,
    }
}

/// The window's content: the theme, the shell, and the effect that saves the layout.
#[component]
fn Root() -> impl IntoView {
    let service = config_service();
    provide_language(RwSignal::new(interface_language(service.as_deref())));
    if let Some(service) = service {
        provide_settings(service);
    }
    let path = layout_path();
    // Never on the Settings panel at launch: it opens when asked for (#36).
    let layout = RwSignal::new(
        path.as_deref()
            .map(Layout::load)
            .unwrap_or_default()
            .at_launch(),
    );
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
                status = Signal::derive(status_line(None)),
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
        .with_stylesheet(SHELL_CSS)
        .with_stylesheet(SETTINGS_CSS);
    if cfg!(target_os = "macos") {
        // The content runs under the window buttons; the shell leaves them room.
        application = application.with_decorations(zgui::platform::Decorations::NoTitleBar);
    }
    application.run(|| view! { Root() })
}
