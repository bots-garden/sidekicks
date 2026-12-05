# Composition reference

## Stack

| Crate | Function |
|---|---|
| `zgui-ui-tokens` | Typed token groups, presets, color scheme, `ThemeProvider` |
| `zgui-ui-icons` | `IconData`, icon constants, `Icon` component |
| `zgui-ui-primitives` | Headless state, collection, focus, dismissal, placement, and presence behavior |
| `zgui-ui` | Styled accessible components composed from the other crates and public `zgui` APIs |

The first three depend on `zgui`. `zgui-ui` joins them. Application code must declare every crate it imports directly.

## State ownership

Value-bearing components generally expose a value prop, a `default_*` prop, and an observer callback.

| Call-site input | Ownership |
|---|---|
| Omit value binding | Component owns state initialized from `default_*` |
| `RwSignal<T, LocalStorage>` | Shared writable state; component reads and writes it |
| `Binding::controlled(read, write)` | Caller owns state; writer decides whether the value changes |

A read-only `Signal<T>` cannot satisfy a two-way binding. Observer callbacks report the proposed change after the binding receives it.

```rust
let open = RwSignal::new_local(false);

view! {
    Dialog(
        open = open,
        on_open_change = zgui::reactive::UnsyncCallback::new(move |next: bool| trace(next)),
    ) {
        DialogTrigger {"Edit"}
        DialogContent {
            DialogHeader {
                DialogTitle {"Edit profile"}
                DialogDescription {"Update the visible fields."}
            }
            DialogFooter { DialogClose {"Done"} }
        }
    }
}
```

Confirm current callback argument types and content-function requirements in the component source.

## Compound components

Compound controls communicate through scoped context and node registration. Retain documented ancestry:

- Disclosure: root -> item when applicable -> trigger + content.
- Modal surface: root -> trigger + content -> title/description/actions.
- Anchored surface: root -> trigger + content.
- Menu/listbox: root -> trigger/input + content -> groups/items.
- Tabs: root -> list -> triggers; root -> content panels.
- Form: form -> field -> item/label/control/description/message.
- Sidebar: provider -> sidebar/inset -> groups and menu parts.

Portalled content is owned by the compound root even when mounted under an overlay band. Keep root context alive for the full presence lifetime.

## Overlay behavior

Modal and anchored surfaces compose reusable primitives for:

- portal band selection;
- presence during enter and exit animation;
- top-layer outside-press dismissal;
- Escape dismissal;
- focus containment and focus return;
- trigger/content relationship;
- anchor placement, offset, flipping, shifting, and collision bounds;
- scroll locking where required.

Use the existing dialog, sheet, drawer, popover, tooltip, hover-card, menu, select, combobox, command, and date-picker compositions when applicable. Use `zgui_ui::overlay` for a new surface protocol. Use `zgui_ui_primitives` when creating a new design system without styled components.

## Styling and variants

Each styled component should expose:

- a stable public class;
- a generated scoped style class;
- enum-driven variant/size axes;
- one `data-*` attribute per axis;
- token-based declarations;
- caller classes and forwarded attributes at the defined precedence position.

Use `variants!` to generate finite axes and `style!` for scoped rules. Install the component sheet once per window. Select engine state with pseudo-classes. Use custom state only for domain state without a standard pseudo-class.

Override at the narrowest level:

1. Choose a component variant or size.
2. Set a local token custom property.
3. Add an application class and scoped rule.
4. Replace the token preset or theme for broad changes.
5. Implement a new styled composition when semantics or behavior differ.

## Motion

- Use motion tokens in CSS transitions and keyframes; the engine owns their cadence.
- Use transitions for state changes and keyframes for entrance or repeating motion. Prefer `transform` and `opacity` when the design permits.
- Keep exiting content mounted with `Presence`, which follows animation/transition end and cancel events rather than a duplicated Rust duration.
- Reserve `request_frame` for genuinely custom per-frame motion. Do not use intervals or timeout chains as an animation loop.
- Prefer external `.css` and `.wgsl` files for substantial sources, embedded with `include_str!` or a file-aware macro form, unless the user or existing project convention favors inline source.

## Themes and tokens

`ThemeProvider` installs token custom properties for a subtree and selects a color scheme. Use `ColorScheme::System` unless the application owns the choice.

Token categories include color, spacing, scale, radius, shadow, typography, motion, and control metrics. Inspect `zgui-ui-tokens/src/token` and preset source for current names and types. Use CSS `var(--zui-...)` values in component sheets. Preserve literal fallbacks where components must render without a provider.

Theme switching is a style invalidation. Keep token overrides high enough in the tree to match their intended scope and low enough to avoid unrelated subtree restyles.

## Icons

Import icon view types from `zgui_ui_icons::prelude::*` and constants from `zgui_ui_icons::set::<group>`.

```rust
use zgui_ui_icons::prelude::*;
use zgui_ui_icons::set::mark::CHECK;

view! { Icon(icon = CHECK, label = "Complete") }
```

An icon with adjacent visible text should normally remain accessibility-hidden. Give `label` to a standalone semantic icon. Use a reactive `IconData` value to change the glyph while retaining the mounted vector node.

## Extension protocol

For a new styled component:

1. Select intrinsic elements and accessibility semantics.
2. Define controlled/uncontrolled state through `Binding` or `Controllable` when the component changes a value.
3. Reuse collection, focus, dismissal, presence, and placement primitives.
4. Define visual axes with enums and `variants!`.
5. Declare a scoped `style!` sheet using tokens.
6. Install the sheet in the component.
7. Apply internal classes, states, relations, and attributes.
8. Apply caller forwarding at the contract-defined precedence.
9. Add view tests for state and semantics; add headless tests for layout or paint.

Inspect adjacent components with the same interaction model. Copy protocols and test matrices, then adapt semantics and public props.
