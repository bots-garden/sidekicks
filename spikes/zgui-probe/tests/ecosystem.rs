use zgui::prelude::*;
use zgui::view;
use zgui_editor::EditorProps;
use zgui_terminal::transport::Pty;
use zgui_terminal::TerminalProps;
use zgui_testkit_view::Window;

fn mount<V: IntoView + 'static>(window: &Window, v: impl FnOnce() -> V) {
    let mut built = window.scope.with(|| v().into_view().build(&mut window.cx.cx()));
    built.mount(&window.dom_handle, window.root, None);
    core::mem::forget(built);
    window.frame();
}

#[test]
fn the_editor_mounts_with_a_language() {
    let window = Window::open();
    window.place(window.root, 0.0, 0.0, 800.0, 600.0);
    mount(&window, || view! { Editor(class = "cfg", text = "version: 1\nagents: []\n", language = "yaml") });
    println!("editor nodes: {}", window.dom.tree().node_count());
    assert!(window.dom.tree().node_count() > 1);
}

#[test]
fn the_terminal_mounts_over_a_local_pty() {
    let window = Window::open();
    window.place(window.root, 0.0, 0.0, 800.0, 600.0);
    mount(&window, || {
        let transport = Pty::spawn(portable_pty::CommandBuilder::new("/bin/sh")).expect("a shell");
        view! { Terminal(transport = transport) }
    });
    println!("terminal nodes: {}", window.dom.tree().node_count());
    assert!(window.dom.tree().node_count() > 1);
}
