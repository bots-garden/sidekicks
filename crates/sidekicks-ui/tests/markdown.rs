// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Markdown in a headless window: what is drawn, links, raw HTML kept as text, an unclosed
//! fence, and a stream that rebuilds only the block being written.

use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;
use std::time::{Duration, Instant};

use sidekicks_app::conversation::demo::{ANSWER, CHUNKS_PER_SECOND};
use sidekicks_ui::markdown::MarkdownProps;
use zgui::prelude::*;
use zgui::reactive::UnsyncCallback;
use zgui::view;
use zgui::vocab::Role;
use zgui_testkit_view::{Op, Window};

type Followed = Rc<RefCell<Vec<String>>>;

/// A window showing the Markdown of `source`, and the links followed.
fn shown(text: &str) -> (Window, RwSignal<String>, Followed) {
    let window = Window::open();
    window.place(window.root, 0.0, 0.0, 1200.0, 800.0);
    let followed: Followed = Rc::default();
    let seen = followed.clone();
    let source = window.scope.with(|| RwSignal::new(text.to_owned()));
    let mut mounted = window.scope.with(|| {
        view! {
            Markdown(
                source = source,
                on_link = UnsyncCallback::new(move |target: String| seen.borrow_mut().push(target)),
            )
        }
        .into_view()
        .build(&mut window.cx.cx())
    });
    mounted.mount(&window.dom_handle, window.root, None);
    core::mem::forget(mounted);
    window.frame();
    (window, source, followed)
}

fn text_of(window: &Window) -> String {
    window.frame();
    window.dom.tree().text_content(window.root)
}

/// Every element under the root, in document order.
fn nodes(window: &Window) -> Vec<zgui::view::NodeId> {
    let tree = window.dom.tree();
    let mut found = Vec::new();
    let mut stack = vec![window.root];
    while let Some(node) = stack.pop() {
        found.push(node);
        stack.extend(tree.children(node).into_iter().rev());
    }
    found
}

fn with_class(window: &Window, class: &str) -> Vec<zgui::view::NodeId> {
    let tree = window.dom.tree();
    nodes(window)
        .into_iter()
        .filter(|&node| tree.classes(node).iter().any(|name| name.as_ref() == class))
        .collect()
}

#[test]
fn blocks_and_styles_are_drawn() {
    let (window, _source, _followed) = shown(
        "# Title\n\nSome **bold** and `code`.\n\n- one\n- two\n\n| a | b |\n| - | - |\n| 1 | 2 |\n\n```rust\nfn main() {}\n```",
    );
    let text = text_of(&window);
    for expected in [
        "Title",
        "Some bold and code.",
        "•one",
        "•two",
        "ab12",
        "rustfn main() {}",
    ] {
        assert!(text.contains(expected), "{expected:?} in {text:?}");
    }
    for class in [
        "sk-md-h",
        "sk-md-strong",
        "sk-md-code",
        "sk-md-list",
        "sk-md-table",
        "sk-md-codeblock",
    ] {
        assert_eq!(with_class(&window, class).len(), 1, "{class}");
    }
}

#[test]
fn raw_html_is_shown_as_text() {
    let (window, _source, _followed) = shown("<script>alert(1)</script>\n\nhi <b>there</b>");
    let text = text_of(&window);
    assert!(text.contains("<script>alert(1)</script>"), "{text}");
    assert!(text.contains("hi <b>there</b>"), "{text}");
}

#[test]
fn an_unclosed_fence_is_drawn_as_a_code_block() {
    let (window, source, _followed) = shown("Look:\n\n```python\ndef f(");
    assert_eq!(with_class(&window, "sk-md-codeblock").len(), 1);
    source.update(|text| text.push_str("):\n    pass\n```\n\nDone."));
    let text = text_of(&window);
    assert!(text.contains("def f():\n    pass"), "{text}");
    assert!(text.ends_with("Done."), "{text}");
}

#[test]
fn a_link_gives_its_target_when_clicked_or_entered() {
    let (window, _source, followed) = shown("See [the docs](https://example.com/docs).");
    let tree = window.dom.tree();
    let link = nodes(&window)
        .into_iter()
        .find(|&node| {
            tree.semantics(node)
                .is_some_and(|semantics| semantics.role == Role::Link)
        })
        .expect("a link");
    window.place(link, 0.0, 1000.0, 40.0, 20.0);
    window.click(20.0, 1010.0);
    window.dispatcher().key(link, Key::Named(NamedKey::Enter));
    window.frame();
    assert_eq!(
        *followed.borrow(),
        ["https://example.com/docs", "https://example.com/docs"]
    );
}

#[test]
fn a_growing_text_rebuilds_only_the_block_being_written() {
    let (window, source, _followed) = shown("First paragraph.\n\nSecond");
    let first = with_class(&window, "sk-md-p")[0];
    window.transcript.clear();
    source.update(|text| text.push_str(" grows"));
    window.frame();
    assert_eq!(
        with_class(&window, "sk-md-p")[0],
        first,
        "the first block keeps its element"
    );
    let created = window
        .transcript
        .ops()
        .iter()
        .filter(|op| matches!(op, Op::Create { .. }))
        .count();
    assert!(created <= 4, "{created} elements created for one paragraph");
    assert!(text_of(&window).ends_with("Second grows"));
}

/// Streams the demonstration answer at [`CHUNKS_PER_SECOND`] with a frame every 1/60 s, and
/// reports how long the frames took (parse, rebuild, flush; no layout or paint here).
///
/// `cargo test -p sidekicks-ui --release --test markdown -- --ignored --nocapture`
#[test]
#[ignore = "a measurement: run it in release and read its output"]
fn measure_a_stream_at_500_chunks_a_second() {
    let (window, source, _followed) = shown("");
    let per_frame = usize::try_from(CHUNKS_PER_SECOND / 60).unwrap_or(8).max(1);
    let answer = ANSWER.repeat(4);
    let chunks: Vec<String> = answer
        .chars()
        .collect::<Vec<_>>()
        .chunks(3)
        .map(|chunk| chunk.iter().collect())
        .collect();
    let mut frames: Vec<Duration> = Vec::new();
    for batch in chunks.chunks(per_frame) {
        let started = Instant::now();
        source.update(|text| batch.iter().for_each(|chunk| text.push_str(chunk)));
        window.frame();
        frames.push(started.elapsed());
    }
    frames.sort();
    let total: Duration = frames.iter().sum();
    let count = u32::try_from(frames.len()).unwrap_or(u32::MAX);
    // The report is what this test is for: written to the terminal, not asserted.
    writeln!(
        std::io::stdout(),
        "{} chunks, {} frames: mean {:?}, p50 {:?}, p99 {:?}, max {:?} (answer of {} bytes)",
        chunks.len(),
        frames.len(),
        total / count,
        frames[frames.len() / 2],
        frames[frames.len() * 99 / 100],
        frames[frames.len() - 1],
        answer.len()
    )
    .expect("the terminal takes the report");
    assert!(
        frames[frames.len() - 1] < Duration::from_millis(16),
        "a frame of the stream exceeds a 60 Hz frame"
    );
}

/// Frames until a node of `class` shows, for at most five seconds (the colours are computed on a
/// worker thread).
fn wait_for_class(window: &Window, class: &str) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        window.frame();
        if !with_class(window, class).is_empty() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}

#[test]
fn a_closed_block_is_plain_then_recoloured() {
    let (window, _source, _followed) = shown("```rust\nfn main() { let x = \"hi\"; }\n```\n");
    assert_eq!(with_class(&window, "sk-syn-keyword"), [], "plain first");
    assert!(
        wait_for_class(&window, "sk-syn-keyword"),
        "coloured once ready"
    );
    assert_ne!(with_class(&window, "sk-syn-string"), []);
    assert!(text_of(&window).contains("fn main() { let x = \"hi\"; }"));
}

#[test]
fn a_block_being_written_or_in_an_unknown_language_stays_plain() {
    let (window, _source, _followed) =
        shown("```cobol\nDISPLAY 'HI'.\n```\n\n```rust\nfn main() {");
    assert!(!wait_for_class(&window, "sk-syn-keyword"));
}
