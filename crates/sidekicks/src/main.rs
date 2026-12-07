// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Sidekicks: a desktop application to talk with AI agents in channels.
//!
//! The binary owns the tokio runtime (ADR 0006), opens the zgui window (ADR 0002) with the
//! shell, and saves the layout of the window next to the preferences. It holds no logic: it puts
//! together the application of `sidekicks-app` (the configuration and the agent manager) and the
//! views of `sidekicks-ui`, joined by the event bus, and stops the agents when the window
//! closes.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use sidekicks_app::application::{AcpLauncher, Application, Spawn, Wiring, acp_launcher};
use sidekicks_app::config::{ConfigService, Language as FileLanguage};
use sidekicks_app::conversation::{ChannelEvent, demo};
use sidekicks_app::events::{CoreEvent, EventReceiver, channel};
use sidekicks_config::{
    Environment, PreferencesStore, Source, default_path, ensure_default, locate,
};
use sidekicks_ui::agents::{Agents, status_line};
use sidekicks_ui::bridge::drain_events;
use sidekicks_ui::conversation::ConversationViewProps;
use sidekicks_ui::i18n::{Language, provide_language};
use sidekicks_ui::settings::{SETTINGS_CSS, Settings, provide_settings};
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
/// #68), the welcome text otherwise. Its tasks go through `spawn`, as the application's do.
fn centre(spawn: &Spawn) -> AnyView {
    if std::env::var("SIDEKICKS_DEMO").as_deref() != Ok("1") {
        return AnyView::new(view! {
            column(class = "sk-welcome") {
                text {{t!(Welcome)}}
                text {{t!(WelcomeNext)}}
            }
        });
    }
    let (emitter, receiver) = channel::<ChannelEvent>();
    let spawn = spawn.clone();
    let service = demo::demo(Arc::new(emitter), Arc::new(move |task| spawn(task)));
    AnyView::new(view! {
        ConversationView(
            channel = "demo".to_owned(),
            agent = demo::AGENT.to_owned(),
            service = Rc::new(service),
            events = receiver,
        )
    })
}

/// The application: the configuration in use (`SIDEKICKS_CONFIG` > last opened > the default
/// file, created if missing), watched, and its agents, started with the login shell's `PATH`
/// (#46); `None` when no file can be chosen. Its events go to `emitter`.
fn application(
    emitter: Arc<dyn sidekicks_app::events::Emitter<CoreEvent>>,
    spawn: Spawn,
) -> Option<Application<AcpLauncher>> {
    let environment = Environment::from_system().with_login_path();
    let preferences = PreferencesStore::default_path(&environment).map(PreferencesStore::new);
    let last_opened = preferences
        .as_ref()
        .and_then(|preferences| preferences.load().last_opened);
    let location = locate(None, last_opened.as_deref(), &environment).ok()?;
    if location.source == Source::Default {
        // A file that cannot be created shows as a problem in the Settings panel.
        let _ = ensure_default(&location.path);
    }
    let wiring = Wiring {
        launcher: acp_launcher(spawn.clone()),
        emitter,
        spawn,
    };
    Some(Application::start(
        location,
        environment,
        preferences,
        wiring,
    ))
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

/// Provides the configuration and the agents of `application` to the views, and drains its
/// events into them; returns the Settings state, for the status bar.
fn provide_application(
    application: Option<&Application<AcpLauncher>>,
    receiver: EventReceiver<CoreEvent>,
) -> Option<Settings> {
    let application = application?;
    let settings = provide_settings(application.config().clone());
    let agents = Agents::new(application.agents()).provide();
    drain_events(receiver, move |batch| {
        agents.apply(&batch);
        settings.apply(&batch);
    });
    Some(settings)
}

/// The window's content: the theme, the shell, and the effect that saves the layout.
///
/// `application` and its events (`receiver`, taken by the first build) come from [`main`].
fn root(
    application: Option<&Application<AcpLauncher>>,
    receiver: Option<EventReceiver<CoreEvent>>,
    spawn: &Spawn,
) -> impl IntoView + use<> {
    let config = application.map(Application::config);
    provide_language(RwSignal::new(interface_language(config.map(AsRef::as_ref))));
    let settings = receiver.and_then(|receiver| provide_application(application, receiver));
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
    let spawn = spawn.clone();
    view! {
        SidekicksTheme {
            Shell(
                registry = default_panels(),
                layout = layout,
                status = Signal::derive(status_line(move || settings.and_then(|settings| settings.file()))),
            ) {
                {centre(&spawn)}
            }
        }
    }
}

/// How every task of the binary is started: through the runtime's handle, never `tokio::spawn`.
/// The UI thread is not inside the runtime (`install_handle` does not enter it), and the
/// configuration watcher calls from its own thread: `tokio::spawn` panics in both (#185).
fn spawner(handle: tokio::runtime::Handle) -> Spawn {
    Arc::new(move |task| {
        handle.spawn(task);
    })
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
    let spawn = spawner(runtime.handle().clone());
    let (emitter, receiver) = channel::<CoreEvent>();
    let application = Rc::new(application(Arc::new(emitter), spawn.clone()));
    let mut receiver = Some(receiver);
    let mut window = app()
        .with_title("Sidekicks")
        .with_size(1200.0, 800.0)
        .with_min_size(720.0, 480.0)
        .with_stylesheet(SHELL_CSS)
        .with_stylesheet(SETTINGS_CSS);
    if cfg!(target_os = "macos") {
        // The content runs under the window buttons; the shell leaves them room.
        window = window.with_decorations(zgui::platform::Decorations::NoTitleBar);
    }
    let shown = application.clone();
    let result = window.run(move || root(shown.as_ref().as_ref(), receiver.take(), &spawn));
    // The window is closed: the agents stop before the runtime goes (ADR 0006).
    if let Some(application) = application.as_ref() {
        runtime.block_on(application.shutdown());
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #185: a task started from a thread outside the runtime (the UI thread) runs, where
    /// `tokio::spawn` panicked with "there is no reactor running".
    #[test]
    fn the_spawner_starts_tasks_from_outside_the_runtime() {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .expect("a runtime for the test");
        let spawn = spawner(runtime.handle().clone());
        let (sender, receiver) = std::sync::mpsc::channel();
        assert!(
            tokio::runtime::Handle::try_current().is_err(),
            "the test thread is outside"
        );
        spawn(Box::pin(async move {
            sender.send(()).expect("the test waits");
        }));
        receiver
            .recv_timeout(std::time::Duration::from_secs(5))
            .expect("the task ran on the runtime");
    }
}
