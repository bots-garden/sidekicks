---
name: zgui
description: Build, modify, debug, test, and review native Rust applications and framework code using Zgui. Use for code that imports `zgui`, uses `view!`, `#[component]`, signals, reactive holes, CSS, animation, native elements, events, tasks, windows, canvas, application shaders, custom elements, surfaces, render backends, or Zgui testkits. Also use for work inside the Zgui workspace or its documentation. Use `zgui-ui` additionally when code imports `zgui_ui`, `zgui_ui_tokens`, `zgui_ui_icons`, or `zgui_ui_primitives`.
---

# Zgui

Implement against the retained Zgui framework and its public Rust API.

## Establish the API surface

1. Find the applicable workspace instructions.
2. Determine the Zgui revision from `Cargo.lock`, the git dependency, or the local path dependency.
3. Treat source and generated rustdoc at that revision as authoritative. Zgui is pre-1.0 and changes frequently.
4. Use these sources, in this order of preference:
   - A local checkout of the framework (https://github.com/zortax/zgui) — in this project, clone it
     outside the repository (for example `git clone https://github.com/zortax/zgui ~/src/zgui`) or
     read the checkout Cargo already fetched under `~/.cargo/git/checkouts/`.
   - The component gallery for working examples: https://github.com/zortax/zgui-gallery
   - The online documentation: https://zgui.zortax.de/
5. Inspect `crates/zgui/src/prelude.rs`, the relevant crate `lib.rs`, and nearby tests before using an unfamiliar name or signature.
6. Read only the task-specific reference files listed below.

## Framework model

- Build each component once. Treat `#[component] fn Name(...) -> impl IntoView` as a document constructor.
- Store mutable state in signals. Update the retained document through tracked closures and reactive values.
- Use `move || ...` for changing children, attributes, and derived values. A signal read outside a tracked closure is a snapshot.
- Expect writes to coalesce until the reactive flush. Do not depend on synchronous observer execution.
- Use view `if` and keyed `for` for reactive structure. Preserve stable row identity with domain keys.
- Style through the cascade. Use `css!` for application sheets, `style!` for scoped component sheets, and `variants!` for finite visual axes.
- Design document structure and layout with the web model: semantic elements, cascade, inheritance, box model, flexbox, grid, intrinsic sizing, overflow, positioning, and stacking contexts. Translate the result to Zgui elements and confirm CSS parity.
- Use the semantic element vocabulary and `a11y:` data. Use engine-owned interaction states for hover, focus, active, disabled, checked, and related selectors.
- Prefer engine-driven CSS transitions and keyframes for visual motion. Use `request_frame` for custom per-frame animation and `SurfaceRenderCx::request_animation_frame` for an animating surface; do not drive visual animation with timer intervals.
- Keep UI-thread work short. Use `background` for async worker work, `blocking` for synchronous worker work, and `Ui` to return to the UI thread.
- Use public canvas, shader, custom-element, surface, platform, renderer, and text seams. Avoid reaching into lower layers from application code.

## Implementation workflow

1. Search existing components, examples, tests, and neighboring modules with `rg`.
2. Select the highest public abstraction that provides the required behavior.
3. Keep Rust modules and source files small. Prefer one UI component per `.rs` file.
4. Keep components small, reusable, and focused on one semantic responsibility. Extract independent behavior and presentation into named components or helpers.
5. Make reactive dependencies explicit and narrow.
6. Preserve owner, component, branch, row, task, timer, and window lifetimes.
7. Forward element customization through `#[prop(attrs)] Attrs` and `class` where the component is intended for reuse.
8. Add accessibility roles, names, relations, focus behavior, and keyboard behavior with the interaction.
9. Validate CSS support before depending on a property or selector. Use the parity data or source registry for exact support.
10. For substantial CSS or WGSL, prefer separate source files embedded with `include_str!` (or the API's tracked file form, such as `shader! { path: ... }`). Follow the user's preference and the target project's established organization; do not refactor inline sources solely to impose this convention.
11. Test observable behavior at the lowest sufficient layer. Run focused tests before workspace-wide checks.

## Invariants

- Import `zgui::prelude::*` for application authoring unless explicit imports improve a library boundary.
- Use uppercase component names and lowercase element names in `view!`.
- Use `Signal<T>` or an equivalent reactive input for values that must change after construction.
- Store a `RenderEffect` handle for its required lifetime. Use `on_cleanup_local` for local cleanup.
- Hold timer handles when cancellation or component ownership is required. Dropping a timer handle cancels it; dropping a `Task` does not cancel it.
- Hold each pending `FrameHandle`; dropping it cancels the callback. A custom animation re-requests from its callback, advances from the supplied timestamp, and stops by not requesting another frame.
- Keep node, document, and local reactive values on the UI thread.
- Read reactive inputs before moving plain data into worker work.
- Keep testkit crates at the same revision as `zgui` to avoid duplicate framework types.
- Preserve the workspace crate-layer rules and dependency ledger when editing framework crates.

## Verification

Use the repository toolchain and existing commands. Prefer:

```bash
cargo fmt --check
cargo check -p <affected-crate>
cargo test -p <affected-crate> <focused-test>
```

Run broader checks when shared macros, public seams, style/layout engines, or workspace dependency rules change. Do not launch a graphical example as the only verification. Use headless or component testkits where practical.

## References

| File | Read for |
|---|---|
| [authoring.md](references/authoring.md) | `view!`, components, state, attributes, styling, animation, drawing |
| [runtime-and-testing.md](references/runtime-and-testing.md) | tasks, timers, frame callbacks, windows, errors, testkits |
| [architecture.md](references/architecture.md) | retained pipeline, crate layers, invalidation, backends and extension seams |

For component-library work, apply the `zgui-ui` skill after this skill.
