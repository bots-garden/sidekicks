// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The harness of the interface tests (issue #29): mount a view in zgui's headless testkit, find
//! an element the way a person or a screen reader does (its accessible name, its role, its text),
//! click it, press a key on it, and read the text shown.
//!
//! There is no layout in the testkit, so an element has no size until a test gives it one:
//! [`Harness::click`] places the element in a free spot of its own before clicking there.
//!
//! Each test file that needs it says `mod support;` (cargo does not compile this folder as a
//! test of its own).

// Each test file that uses the harness is its own crate and uses a part of it: the rest is dead
// there.
#![allow(dead_code)]

use std::cell::Cell;

use zgui::prelude::*;
use zgui::vocab::Role;
use zgui_testkit_view::Window;

/// The identity of an element of the recorded tree.
pub(crate) type Node = zgui::view::NodeId;

/// A view mounted in a headless window, 1200 × 800.
pub(crate) struct Harness {
    /// The testkit's window, for what the harness does not wrap.
    pub(crate) window: Window,
    next_spot: Cell<f32>,
}

impl Harness {
    /// Mounts what `build` returns and runs a first frame.
    pub(crate) fn mount<V: IntoView + 'static>(build: impl FnOnce() -> V) -> Self {
        let window = Window::open();
        window.place(window.root, 0.0, 0.0, 1200.0, 800.0);
        let mut mounted = window
            .scope
            .with(|| build().into_view().build(&mut window.cx.cx()));
        mounted.mount(&window.dom_handle, window.root, None);
        // The view lives as long as the window: the testkit owns no handle to drop it with.
        core::mem::forget(mounted);
        let harness = Self {
            window,
            next_spot: Cell::new(0.0),
        };
        harness.window.frame();
        harness
    }

    /// Runs a frame, so what handlers and signals changed reaches the tree.
    pub(crate) fn frame(&self) {
        self.window.frame();
    }

    /// All the text shown, after a frame.
    pub(crate) fn text(&self) -> String {
        self.frame();
        self.window.dom.tree().text_content(self.window.root)
    }

    /// Every element, in document order.
    pub(crate) fn nodes(&self) -> Vec<Node> {
        let tree = self.window.dom.tree();
        let mut found = Vec::new();
        let mut stack = vec![self.window.root];
        while let Some(node) = stack.pop() {
            found.push(node);
            stack.extend(tree.children(node).into_iter().rev());
        }
        found
    }

    /// The first element whose accessible name is `label`.
    pub(crate) fn by_label(&self, label: &str) -> Option<Node> {
        let tree = self.window.dom.tree();
        self.nodes().into_iter().find(|&node| {
            tree.semantics(node)
                .and_then(|semantics| semantics.label)
                .is_some_and(|name| name.as_ref() == label)
        })
    }

    /// The elements whose role is `role`, in document order.
    pub(crate) fn by_role(&self, role: Role) -> Vec<Node> {
        let tree = self.window.dom.tree();
        self.nodes()
            .into_iter()
            .filter(|&node| {
                tree.semantics(node)
                    .is_some_and(|semantics| semantics.role == role)
            })
            .collect()
    }

    /// Whether the element named `label` is expanded (a fold, a disclosure); `None` when it has
    /// no such state or there is no such element.
    pub(crate) fn expanded(&self, label: &str) -> Option<bool> {
        let node = self.by_label(label)?;
        self.window
            .dom
            .tree()
            .semantics(node)
            .and_then(|semantics| semantics.expanded)
    }

    /// Clicks `node` (placed first in a free 40 × 40 spot below the window's content) and runs a
    /// frame. Answers whether a handler received the click.
    pub(crate) fn click(&self, node: Node) -> bool {
        let y = 1000.0 + self.next_spot.get();
        self.next_spot.set(self.next_spot.get() + 50.0);
        self.window.place(node, 0.0, y, 40.0, 40.0);
        let delivered = self.window.click(20.0, y + 20.0);
        self.frame();
        delivered.reached_anything()
    }

    /// Clicks the element named `label`.
    ///
    /// # Panics
    ///
    /// When no element has that name: the test names the element a person would look for.
    pub(crate) fn click_label(&self, label: &str) -> bool {
        let node = self
            .by_label(label)
            .unwrap_or_else(|| panic!("no element named {label:?}"));
        self.click(node)
    }

    /// Presses `key` on `node` and runs a frame.
    pub(crate) fn press(&self, node: Node, key: NamedKey) {
        self.window.dispatcher().key(node, Key::Named(key));
        self.frame();
    }
}
