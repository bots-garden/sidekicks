# Architecture reference

## Retained pipeline

```text
components + signals
  -> retained document
  -> style cascade
  -> retained box tree + Cephal layout + Parley text
  -> fragments + hit testing + damage
  -> retained paint operations
  -> typed scene primitives
  -> renderer + persistent target
```

Components construct persistent document nodes. Reactive closures mutate the affected retained data. Style invalidation maps changed inputs to restyle, layout, text, paint, or composite work. Layout and text reuse cached measurements. Paint reuses fragment operations. The renderer consumes typed scene primitives and preserves pixels outside damage.

Use this model when diagnosing work:

- Text or property change: inspect the binding and its equality suppression.
- Class, attribute, state, or custom property change: inspect selector invalidation and computed-property damage classification.
- Size or formatting change: inspect box-tree rebuild and layout cache keys.
- Text appearance or width change: distinguish reshape from rebreak.
- Visual-only change: inspect paint damage and retained display operations.
- Transform or opacity change: inspect composite behavior and stacking context effects.
- Surface or vector change: inspect producer invalidation and renderer resource lifetime.

## Layering

The workspace enforces directed crate layers. Read `docs/guide/layering.md`, each affected manifest, and the current `xtask` checks before adding a dependency. Consult the separate documentation site's `architecture/crate-map.mdx` only when it matches the source revision.

Public application boundary:

- `zgui`: umbrella crate and default application surface.
- `zgui::reactive`, `view`, `elements`, `runtime`, `canvas`, `shader`, `custom`, `surface`, `platform`, `render`, `scene`, `text`, and related re-exports: public seams.
- Component-library crates: product-layer consumers of `zgui`; use the `zgui-ui` skill.

Engine ownership:

- CSS and selector integration belongs in style/document crates.
- Layout backend integration belongs in `zgui-layout`.
- Text shaping and rasterization seams belong in text crates.
- Paint operation retention belongs in `zgui-paint`.
- Scene vocabulary remains renderer-independent.
- GPU implementation belongs below the render seam.
- Window and input integration belongs below the platform seam.

Avoid cross-layer convenience dependencies. Add a public seam or move shared vocabulary downward when the architecture requires communication.

## Invalidation discipline

For each mutation, identify:

1. The retained value that changed.
2. The cache keys affected by that value.
3. The narrowest valid dirty flag or damage region.
4. The wake required to schedule a frame.
5. The equality check that suppresses repeated work.
6. The test counter or transcript operation that proves the scope.

Preserve correctness before narrowing invalidation. A cache must include every input used to produce its value. Resource eviction must preserve identifiers that remain observable during the frame.

## Backend replacement

Application component code should remain unchanged when replacing supported seams:

- `App::run_on`: platform/runtime selection.
- `App::with_renderer`: renderer selection.
- `App::with_fonts`: font system selection.
- `SurfaceRenderer` and `SurfaceHandle`: embedded producer or custom GPU surface.
- `shader!`, `ShaderEffect`, and `ShaderHandle`: compile-checked application paint, coverage, and filter effects.
- `CustomElement`: retained application-defined element using framework layout and paint contracts.

Inspect the trait definition and all in-tree implementations before implementing a seam. Derive lifecycle, damage, scale-factor, visibility, and error semantics from the complete contract.

## Custom elements

Use composition first. Implement `CustomElement` when a retained domain object needs specialized measurement, layout, input state, or scene emission.

For a custom element:

- Keep persistent state in the element instance.
- Return intrinsic measurements in the declared coordinate space.
- Emit renderer-independent scene content through the paint context.
- Invalidate layout when measurement inputs change.
- Invalidate paint when visual inputs change.
- Expose a typed handle for mounted imperative operations when needed.
- Add headless layout tests and scene tests for the contract.

## Performance evidence

Use Zgui counters and deterministic tests. Prefer counts and damage regions to elapsed time for regression assertions. Inspect devtools or `zgui-profile` for the current counter table. Common signals include elements restyled, selector matches, nodes visited, boxes rebuilt, nodes relaid out, text reshaped, paint operations replayed, primitives emitted, batches, and damage area.
