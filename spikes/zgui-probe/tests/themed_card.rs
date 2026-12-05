use zgui::prelude::*;
use zgui::view;
use zgui_testkit_view::Window;
use zgui_ui::prelude::*;
use zgui_ui_tokens::prelude::*;

#[test]
fn a_themed_card_with_a_button_builds_and_can_be_inspected() {
    let window = Window::open();
    window.place(window.root, 0.0, 0.0, 1000.0, 1000.0);
    let mut built = window.scope.with(|| {
        view! {
            ThemeProvider(scheme = ColorScheme::Dark) {
                Card {
                    CardHeader { CardTitle {"Settings"} }
                    CardContent { Button {"Save"} }
                }
            }
        }
        .into_view()
        .build(&mut window.cx.cx())
    });
    built.mount(&window.dom_handle, window.root, None);
    core::mem::forget(built);
    window.frame();

    let tree = window.dom.tree();
    let text = tree.text_content(window.root);
    assert!(text.contains("Settings"), "title in {text:?}");
    assert!(text.contains("Save"), "button label in {text:?}");
    println!("nodes: {}, text: {text:?}", tree.node_count());
}
