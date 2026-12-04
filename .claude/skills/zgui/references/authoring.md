# Authoring reference

## Minimal application

```rust
use zgui::prelude::*;

#[component]
fn Counter() -> impl IntoView {
    let count = RwSignal::new(0);

    view! {
        column(class = "counter") {
            text {{move || count.get().to_string()}}
            control(on:click = move |_| count.update(|n| *n += 1)) {"Increment"}
        }
    }
}

const SHEET: &str = css!(
    ":root { display: flex; align-items: center; justify-content: center; }
     .counter { gap: 12px; }"
);

fn main() -> Result<(), zgui::Error> {
    app()
        .with_title("Counter")
        .with_size(360.0, 240.0)
        .with_stylesheet(SHEET)
        .run(|| view! { Counter() })
}
```

## View grammar

- Call: `column(class = "panel") { ... }`
- Text child: `"literal"`
- Expression child: `{expression}`
- Reactive child: `{move || expression}`; inside an element children block this appears as `{{move || ...}}`.
- Children are adjacent and have no separators.
- A call requires parentheses, a children block, or both.
- Lowercase names resolve to intrinsic elements. Upper-camel-case names resolve to components.
- Tuples, `Option`, strings, numbers, elements, closures, and component results implement `IntoView` where applicable.

View control flow:

```rust
view! {
    if move || open.get() {
        box {"Open"}
    } else {
        box {"Closed"}
    }

    for item in move || items.get(), key = |item: &Item| item.id {
        row {{item.label.clone()}}
    }
}
```

The `if` condition and `for` collection must be closures. A `for` key must implement `Eq + Hash + Clone`. Use stable domain identity.

## Components and props

```rust
#[component]
fn Stat(
    #[prop(into)] label: String,
    value: Signal<i32>,
    #[prop(default = false)] emphasized: bool,
    #[prop(attrs)] attrs: Attrs,
    children: Children,
) -> impl IntoView {
    view! {
        row(class = "stat", class:emphasized = emphasized, {..attrs}) {
            label {{label}}
            text {{move || value.get().to_string()}}
            {children.into_view_once()}
        }
    }
}
```

Component rules:

- Use a free upper-camel-case function with an explicit return type.
- Treat props as named constructor inputs. A plain prop is required.
- `#[prop(into)]`: accept `Into<T>`.
- `#[prop(optional)]`: default with `T::default()`.
- `#[prop(default = expr)]`: use the specified default.
- `#[prop(name = "type")]`: expose another call-site name.
- `#[prop(attrs)]`: receive one forwarded `Attrs` bundle.
- Pass `T` directly to an optional `Option<T>` prop.
- Use `Children` once. Use `ChildrenFn` when content must be rebuilt after unmount.
- Put caller attributes after internal attributes when caller override is part of the component contract.

Component bodies run once per mount. Plain props are construction-time values. Use `Signal<T>`, `ReactiveValue<T>`, a memo, or a closure for changing inputs.

## Reactivity

- `signal(value)` returns read and write handles.
- `RwSignal::new(value)` provides one read-write handle.
- Use local storage constructors for non-`Send` values, such as `RwSignal::new_local`.
- `get()` tracks. `get_untracked()` reads without subscribing.
- `set(value)` replaces. `update(|value| ...)` mutates.
- `Memo::new` caches shared derived work.
- Signal writes mark observers. The flush runs each marked observer at most once per round.
- The first run of a reactive hole or `RenderEffect` is synchronous.

Typical failure:

```rust
text {{count.get().to_string()}}          // construction-time snapshot
text {{move || count.get().to_string()}}  // tracked value
```

Use `RenderEffect` for imperative side effects. Retain its handle. Move it into `on_cleanup_local` when its lifetime must match a component. Use reactive holes for document output.

Owners scope signals, contexts, tasks, branches, and cleanup. Disposal occurs synchronously on unmount. Use `provide_context`/`use_context` for scoped dependency injection and local-context variants for non-`Send` values.

## State design

Apply fine-grained reactive state patterns used by Solid-style systems:

- Place state in the narrowest owner shared by all consumers. Let component, branch, and keyed-row disposal release it.
- Store canonical inputs. Compute display and validation state with closures or memos.
- Use a plain closure for cheap derived work with few readers. Use `Memo` for expensive shared work or when result equality should stop downstream propagation.
- Use separate signals for a small set of independent values.
- Use `create_slice` for one isolated field of a signal-held struct.
- Use `Store` for schema-shaped state with many fields and independent readers. Read field handles in reactive code; a root-store read subscribes to all descendant writes.
- Use keyed store fields for collections whose items mutate independently. Use stable domain keys.
- Use `Selector<K>` when many consumers compare one reactive key, such as selected-row state. A selection change then wakes the affected keys.
- Pass `Signal<T>` to read-only consumers. Expose a `SignalSetter<T>`, callback, writable signal, or `Binding<T>` only at an intended mutation boundary.
- Use scoped context for cross-cutting state and services. Use newtypes as context keys. Put application-lifetime or multi-window state in the application-root context.
- Model mutually exclusive modes with an enum. Reserve independent boolean signals for independent facts.
- Keep row-local state inside keyed rows. Keep collection membership in the keyed collection source.
- Treat async results as proposals against the request that started them. Reject stale results before writing current state.
- Rely on flush coalescing for multiple writes from one event. Zgui requires no explicit batch.

Use `RenderEffect` for external effects: persistence, imperative node operations, device calls, and subscriptions outside the reactive graph. Derived state belongs in closures, memos, slices, stores, or selectors.

Store-specific requirements:

- Import `zgui::reactive::store::reactive_stores` in each module that derives `Store`.
- Derive `Patch` and use `store.patch(value)` when a complete value arrives from I/O or undo and field-level notification is required.
- Use `Field<T>` props to accept a specific store field without exposing the store schema.
- Use bounded key domains in stores. Store trigger maps are monotonic.
- Create arena-backed state under an owner. Use application-root context for global state; avoid static arena handles.

## Attributes

| Form | Function | Reactive |
|---|---|---|
| `name = value` | Typed element attribute or component prop | Type-dependent |
| `class = value` | Merge fixed classes | No |
| `class:name = value` | Toggle one class | Yes |
| `style = value` | Replace inline declarations | Yes |
| `style:property = value` | Set one declaration | Yes |
| `var:--name = value` | Set one custom property | Yes |
| `attr:name = value` | Set selector-visible text attribute | Yes |
| `prop:name = value` | Set typed element property | Yes |
| `state:name = value` | Assert an allowed UI state | Yes |
| `custom_state:name = value` | Set custom state for `:state(name)` | Yes |
| `on:event = handler` | Attach one listener | No |
| `a11y:name = value` | Set accessibility data | Yes |
| `node_ref = handle` | Populate a `NodeRef` | No |
| `tabindex = focus` | Configure focus participation | Yes |
| `{..bundle}` | Replay forwarded attributes | Per entry |

Reactive `style:`, `var:`, and `attr:` closures return `Option<String>`; `None` removes the value. Reactive `prop:` closures return `PropValue`. Event listeners attach once. Callback props such as `on_change` are ordinary props and use no `on:` namespace.

## Styling

- Start from the same structural and layout decisions used for an HTML/CSS interface. Map generic web containers to `box`, axis containers to `row` or `column`, text to `text` or `label`, controls to the semantic Zgui interaction elements, and ARIA intent to `a11y:` attributes.
- Apply standard web layout diagnostics: inspect containing blocks, formatting contexts, intrinsic minimums, overflow, and stacking contexts. Set `min-width: 0` or `min-height: 0` where a flex or grid item must shrink. Use `box-sizing: border-box` deliberately.
- `css!` performs structural compile-time checks and returns a static sheet string. Runtime parsing decides supported properties and values.
- `style!` declares a scoped component sheet and generated scope class.
- `variants!` defines typed axes, classes, and `data-*` attributes.
- `install_stylesheet(name, css)` installs a runtime sheet once per window.
- Use `:root` for application inheritance and tokens. Use `:scope` in component sheets.
- Prefer selectors and engine-computed pseudo-classes to reactive Rust state for interaction appearance.
- Use CSS custom properties for values shared across component boundaries and themes.
- Confirm support in the style registry or generated parity data. Web familiarity guides design; the active Zgui parity data defines available behavior.

### Motion

- Prefer CSS transitions for computed-value changes caused by classes, attributes, custom properties, inline styles, or pseudo-classes. The engine samples them and schedules their frames without reactive or timer work.
- Use `@keyframes` for entrance and repeating animations. A newly mounted element has no previous computed style, so it cannot transition on its first frame.
- Prefer `transform` and `opacity` for motion that does not need layout. Animating dimensions or inherited/custom properties takes the cascade path and can trigger broader work.
- Listen to `animation_*` and `transition_*` events when behavior depends on completion. For exit motion, keep content mounted with the `zgui-ui-primitives` `Presence` protocol or an equivalent lifecycle-event design; do not duplicate a CSS duration in a Rust timer.
- Use `request_frame` only when the motion cannot be expressed in CSS, such as simulation-driven canvas or custom-element animation. Advance from its supplied timestamp and re-request only while active. Timer intervals are for periodic behavior, not frame cadence.

### Source organization

For nontrivial standalone styles and shaders, prefer `.css` and `.wgsl` files embedded at compile time with `include_str!`. Use an API's file-aware equivalent when available (`shader! { path: "..." }` reads and tracks external WGSL). This is a recommendation, not a format requirement: honor the user's preference and follow the existing project's layout. Inline `css!`, `style!`, or shader source remains appropriate when it is small or when macro validation/scoping is useful.

## Element vocabulary

Core elements include containers (`box`, `row`, `column`, `stack`, `spacer`), text (`text`, `label`), media/drawing (`image`, `vector`, `canvas`), interaction (`control`, `field`, `editor`), scrolling and integration (`scroll`, `surface`, `overlay_root`). Inspect `zgui-elements` for the current complete vocabulary and typed attribute matrix.

Use `NodeRef` for mounted identity, geometry from the completed frame, focus, scroll, and selection commands. Treat geometry as frame output. Use geometry observation when it must feed reactive state.

Choose the narrowest drawing seam: retained `vector` data for SVG-like content, reactive `canvas().draw(...)` for imperative vector scenes, `shader!` for compile-checked paint, coverage, or filter effects, `CustomElement` for specialized retained layout/paint behavior, and `surface` for an application-owned wgpu producer.
