# How to write an interface test

This guide is for people who develop Sidekicks. Interface tests run without a display (in the sandbox and in CI) with zgui's headless testkit; a screenshot is never the only check. It assumes you know the view you test.

## Steps

1. Create `crates/sidekicks-ui/tests/<view>.rs` and start it with `mod support;`: it brings `support::Harness` (`crates/sidekicks-ui/tests/support/mod.rs`).
2. Mount the view inside `SidekicksTheme`, keeping the signals you want to check:

   ```rust
   let harness = Harness::mount(|| view! { SidekicksTheme { MyView(state = state) } });
   ```

3. Find elements as a person or a screen reader would — by accessible name (`harness.by_label("Logs")`), by role (`harness.by_role(Role::Status)`) — never by position. If an element has no name, give it one with `a11y:label`: the test has found an accessibility gap.
4. Act: `harness.click_label("Logs")` (or `harness.click(node)`), `harness.press(node, NamedKey::Enter)`. Each runs a frame afterwards.
5. Assert on what is shown (`harness.text()`) and on the signals the view writes.
6. Run it: `cargo test -p sidekicks-ui --test <view>`.

`tests/shell_interaction.rs` is the example: dock buttons named after their panel, a click that shows a panel and saves the choice, folding with a click and with Enter, the status line announced as a status.

## Variants

- **Time** (a tooltip, a delay): `harness.window.advance(Duration::from_millis(…))` moves the testkit's clock and runs a frame.
- **Events from the domain**: create a bus with `sidekicks_app::events::channel()`, drain it in the view with `sidekicks_ui::bridge::drain_events`, emit, then `harness.frame()` (see `tests/bridge.rs`).
- **No layout in the testkit**: an element has no size until a test gives one; `click` places the element in a spot of its own first. Do not assert on positions or sizes here; that needs a real window (a test guide for the owner's Mac).

## See also

- [How to run the tests](run-the-tests.md)
- [The window](../reference/the-window.md)
