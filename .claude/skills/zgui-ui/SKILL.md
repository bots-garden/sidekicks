---
name: zgui-ui
description: "Build, modify, debug, test, and review component-based interfaces using the Zgui component-library crates: `zgui-ui`, `zgui-ui-tokens`, `zgui-ui-icons`, and `zgui-ui-primitives`. Use when selecting or composing Zgui controls, forms, menus, dialogs, overlays, navigation, settings, data views, themes, icons, controlled or uncontrolled component state, or when implementing components inside those crates. Apply the `zgui` skill for the underlying framework model."
---

# Zgui UI

Compose accessible native interfaces from the optional Zgui component stack.

## Establish the API surface

1. Apply the `zgui` skill for framework behavior.
2. Determine the exact dependency revision.
3. Inspect the current module, props type, rustdoc, tests, and `crates/zgui-ui/src/prelude.rs`. Treat source as authoritative.
4. Use a local checkout of https://github.com/zortax/zgui (see the `zgui` skill), the ready-to-use examples in https://github.com/zortax/zgui-gallery, and the component documentation at https://zgui.zortax.de/ when present or reachable.
5. Search the catalogue before implementing a reusable control or behavior.

## Dependency contract

Add each crate named directly by application code:

```toml
[dependencies]
zgui = { path = "../zgui/crates/zgui" }
zgui-ui = { path = "../zgui/crates/zgui-ui" }
zgui-ui-tokens = { path = "../zgui/crates/zgui-ui-tokens" }
zgui-ui-icons = { path = "../zgui/crates/zgui-ui-icons" } # when named directly
```

```rust
use zgui::prelude::*;
use zgui_ui::prelude::*;
use zgui_ui_tokens::prelude::*;
```

Wrap the component subtree in `ThemeProvider`, or define the complete required `--zui-*` token set. Component sheets require a separately installed token theme.

```rust
view! {
    ThemeProvider(scheme = ColorScheme::System) {
        Card {
            CardHeader { CardTitle {"Settings"} }
            CardContent { Button {"Save"} }
        }
    }
}
```

## Composition rules

- Use shipped components and primitives for their intended semantics.
- Compose compound controls with their documented root, trigger, content, item, label, and separator parts.
- Preserve required nesting because context, registration, focus, and overlay state flow through component ownership.
- Use `Binding<T>` for values owned or written through the component.
- Pass a writable `RwSignal<T, LocalStorage>` for shared two-way state.
- Use `Binding::controlled(read, write)` for caller-owned state.
- Use `default_*` for component-owned initial state.
- Treat `on_change`, `on_open_change`, and `on_select` as observer props. Write them without `on:`.
- Use `ChildrenFn`-backed surface content as required by the API; it can rebuild after unmount.
- Provide accessible labels and relations for icon-only or externally labelled controls.
- Follow the corresponding web component and WAI-ARIA interaction pattern for semantics, keyboard behavior, focus, and compound-part structure. Express layout and appearance with the CSS box, flex, grid, overflow, and stacking models.
- Use component variant and size enums for supported visual axes. Use `class`, forwarded attributes, scoped CSS, and tokens for application-specific extension.
- Prefer CSS transitions and keyframes with motion tokens for visual motion. Use `Presence` for exit lifetimes and Zgui frame callbacks only for motion that CSS cannot express; do not add timer-driven animation loops.

## Library implementation rules

- Keep one UI component per Rust source file. Organize compound components as a directory module with one file per public part; keep `mod.rs` focused on declarations and re-exports.
- Keep each component small, reusable, and responsible for one semantic or interaction concern. Compose larger interfaces from focused parts.
- Keep `zgui-ui`, tokens, icons, and primitives on the public `zgui` API boundary.
- Implement appearance with `variants!`, `style!`, token variables, and selector-visible `data-*` axes.
- Use style-engine pseudo-classes for interaction appearance.
- Forward `class` and `#[prop(attrs)] Attrs` after internal attributes where caller override is the contract.
- Put reusable headless behavior in `zgui-ui-primitives`.
- Put design values in `zgui-ui-tokens`.
- Put vector icon data and the `Icon` view in `zgui-ui-icons`.
- Keep styled compositions in `zgui-ui`.
- For substantial CSS or WGSL, prefer separate files embedded with `include_str!` or the API's tracked file form, while honoring user preference and existing project conventions. Do not reorganize established inline `style!` sheets merely to enforce this preference.
- Preserve keyboard behavior, focus movement and return, dismissal ordering, portal band, presence/exit timing, and accessibility semantics when changing compound controls.

## Verification

Test the observable contract:

- controlled, writable-signal, and uncontrolled state paths;
- callback order and values;
- keyboard navigation and disabled-item handling;
- role, name, state, and relationships;
- focus containment and return;
- outside-press and Escape dismissal;
- stable mounted identity during reactive updates;
- classes, `data-*` axes, token resolution, and caller forwarding;
- presence through exit animation;
- placement and collision behavior for anchored surfaces.

Run focused crate tests and formatting. Use headless rendering only when style, layout, paint, or pixel output is part of the contract.

## References

| File | Read for |
|---|---|
| [composition.md](references/composition.md) | state ownership, themes, variants, overlays, primitives, icons, extension |
| [catalogue.md](references/catalogue.md) | current component families and source lookup routes |

Confirm exact props in source. The catalogue is a selection index, not a signature reference.
