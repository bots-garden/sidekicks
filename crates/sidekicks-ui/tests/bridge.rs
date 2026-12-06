// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! `drain_events` in a headless window: a burst reaches the view as one merged batch per frame,
//! and closing the view closes the bus.

use std::cell::RefCell;
use std::rc::Rc;

use sidekicks_app::events::{
    AgentLog, ChannelEmitter, CoreEvent, Emitter, TerminalOutput, channel,
};
use sidekicks_ui::bridge::drain_events;
use zgui_testkit_view::Window;

type Batches = Rc<RefCell<Vec<Vec<CoreEvent>>>>;

fn output(data: &str) -> CoreEvent {
    CoreEvent::TerminalOutput(TerminalOutput {
        terminal: "t1".into(),
        data: data.into(),
    })
}

fn attached() -> (Window, ChannelEmitter<CoreEvent>, Batches) {
    let window = Window::open();
    let (emitter, receiver) = channel::<CoreEvent>();
    let batches: Batches = Rc::default();
    let seen = batches.clone();
    window
        .scope
        .with(|| drain_events(receiver, move |batch| seen.borrow_mut().push(batch)));
    window.frame();
    (window, emitter, batches)
}

#[test]
fn a_burst_arrives_as_one_merged_batch() {
    let (window, emitter, batches) = attached();
    for _ in 0..500 {
        emitter.emit(output("x"));
    }
    window.frame();
    assert_eq!(*batches.borrow(), [vec![output(&"x".repeat(500))]]);
}

#[test]
fn events_emitted_between_frames_come_in_order_one_batch_per_frame() {
    let (window, emitter, batches) = attached();
    emitter.emit(output("a"));
    emitter.emit(CoreEvent::AgentLog(AgentLog::new("alice", "ready")));
    window.frame();
    emitter.emit(output("b"));
    window.frame();
    assert_eq!(
        *batches.borrow(),
        [
            vec![
                output("a"),
                CoreEvent::AgentLog(AgentLog::new("alice", "ready"))
            ],
            vec![output("b")],
        ]
    );
}

#[test]
fn nothing_emitted_means_nothing_applied() {
    let (window, _emitter, batches) = attached();
    window.frame();
    window.frame();
    assert!(batches.borrow().is_empty());
}

#[test]
fn closing_the_view_closes_the_bus() {
    let (window, emitter, batches) = attached();
    emitter.emit(output("before"));
    window.frame();
    assert!(!emitter.is_closed());

    window.scope.unmount();
    assert!(
        emitter.is_closed(),
        "the receiver should be dropped with its view"
    );
    emitter.emit(output("after"));
    assert_eq!(*batches.borrow(), [vec![output("before")]]);
}
