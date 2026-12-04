# Runtime and testing reference

## Execution boundaries

| API | Execution | State access | Lifetime |
|---|---|---|---|
| `spawn` | UI thread | `Send` reactive/view values | Current scope; explicit `Task::cancel` available |
| `spawn_local` | UI thread | Local reactive/view values | Current scope; explicit `Task::cancel` available |
| `background` | Async worker executor | Plain `Send + 'static` data | Caller can discard result |
| `blocking` | Blocking worker | Plain `Send + 'static` data | Caller can discard result |
| `ui().post` | Next UI flush | Captured `Send` closure | Posted operation |
| `ui().run` | UI thread with returned result | Captured `Send` closure | Awaited operation |

Both `spawn` and `spawn_local` poll on the UI thread. A `Send` bound does not select a worker. Read reactive inputs on the UI thread, move plain data into worker work, then update signals after the await.

Worker cancellation discards the result; it does not stop work already running. Compare request identity after an await when a later request can supersede the result.

Use `spawn_stream` for UI-thread consumption of stream items and `signal_from_stream` for the latest item. Use the optional `zgui::tokio` integration for Tokio runtime services and receiver adapters.

## Timing and animation

```rust
let _timeout = RwSignal::new_local(set_timeout(
    Duration::from_millis(500),
    move || open.set(true),
));
let _interval = RwSignal::new_local(set_interval(
    Duration::from_secs(1),
    move || tick.update(|n| *n += 1),
));
```

- Timer callbacks run at the start of a frame.
- Dropping the handle cancels the timer.
- Store the handle in component-owned local storage when it must survive the constructor.
- A listener has no current component window scope. Capture `Timers::current()` in the component body and use that handle inside the listener.
- Use timers for delays, debouncing, periodic data refresh, and other time-based behavior. Do not use `set_interval` or a chain of timeouts to pace visual animation.

CSS transitions and keyframes are the default animation system. The style/runtime engine samples them, emits lifecycle events, and keeps the frame loop alive only while motion advances.

For custom animation, `request_frame` schedules one callback for the next display-paced frame and supplies its timestamp. Retain its `FrameHandle`, re-request from the callback while active, and stop by not requesting again. Capture `Timers::current()` and call `Timers::request_frame` when scheduling from a listener. An animating `SurfaceRenderer` instead calls `SurfaceRenderCx::request_animation_frame` from `render`.

## Windows

- Use `app()` for primary application configuration.
- Use `use_window`/`try_use_window` for the current window.
- Use `use_windows`/`try_use_windows` for the window registry and opening additional windows.
- Configure new windows with `WindowOptions`.
- Share state through signals or context at an owner that outlives the target windows.
- Handle close requests with `on_close_request` and choose the application `ExitPolicy` explicitly when multi-window behavior matters.
- Treat unsupported platform window commands as no-ops according to the public window contract.

Inspect `zgui-runtime::windows` and current examples `windows.rs` and `csd.rs` for exact APIs.

## Errors

- `Result<T, E>` can be a view when the error is convertible to the view error model.
- Use `ErrorBoundary` for view-build and reactive-hole errors within its owned subtree.
- Use `report_error` for explicit propagation to the nearest boundary.
- Represent recoverable task errors in reactive state or report them on the UI thread.
- Return startup errors from `main() -> Result<(), zgui::Error>`.
- Inspect diagnostics for invalid CSS. Unsupported declarations can be dropped while the application continues.

## Test layers

| Crate | Scope | Use |
|---|---|---|
| `zgui-testkit-view` | View, event dispatch, timers; no style/layout/window | Component structure and behavior |
| `zgui-platform-headless` | Complete app pipeline without desktop/GPU | Layout, accessibility, application loop |
| `zgui-testkit-scene` | Driven frame loop and scene transcript | Painting, damage, frame counters, goldens |

Declare testkits from the same source and revision as `zgui`.

Component-test sequence:

1. Open `zgui_testkit_view::Window`.
2. Build and mount the view under the root.
3. Retain the returned anchor. Dropping it unmounts the view.
4. Call `window.frame()` after mount, interactions, or direct signal writes.
5. Inspect `window.dom.tree()` or the transcript.
6. Place target geometry before hit-tested pointer input.
7. Use the virtual clock through `advance()` for timers.

Useful tree queries include `children`, `text_content`, `classes`, `attribute`, `style_property`, `ui_state`, `semantics`, `property`, `node_count`, and `listener_count`.

Test behavior through public semantics:

- Assert accessible role, name, state, relations, and keyboard operation for controls.
- Assert stable node identity where reactive updates must retain nodes.
- Assert transcript operations when redundant writes or invalidation cost matters.
- Use headless geometry for layout claims.
- Use scene output and counters for paint, damage, and cache claims.

## Repository checks

Use narrow commands first:

```bash
cargo check -p zgui
cargo test -p zgui-testkit-view
cargo test -p <changed-crate> <test-name>
cargo fmt --check
cargo clippy -p <changed-crate> --all-targets
```

Inspect `xtask` before changing dependency layers, generated parity data, conformance fixtures, or release artifacts. Use repository-provided commands for generated files.
