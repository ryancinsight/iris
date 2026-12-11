# Browser plotting provider boundary

Status: implementation plan and source audit, not browser-runtime qualification.
Basis: Iris main 051dfbb9270cd4a5b8d25ab7321b3f5b8215c4b9 and
Métis main 542030d73c8fcead9cdd90a339e0c36de7bd4279.

## Reuse existing providers

Iris owns plot-domain interpretation, finite scalar ranges, display cell
boundaries, scientific colors, plot labels and sampling. It must remain
usable without a browser or a graphics context. The shared core compiles
with no default features and must not depend on a consumer renderer.

The Métis source already provides these integration seams:

- [metis-web CanvasFrame](https://github.com/ryancinsight/metis/blob/542030d73c8fcead9cdd90a339e0c36de7bd4279/crates/metis-web/src/canvas/frame.rs):
  borrowed row-major straight-alpha RGBA8, validated dimensions and
  optional physical display spacing.
- [metis-web CanvasSurface](https://github.com/ryancinsight/metis/blob/542030d73c8fcead9cdd90a339e0c36de7bd4279/crates/metis-web/src/canvas/surface.rs):
  presentation and bounded input through the shared browser provider.
- [Canvas input example](https://github.com/ryancinsight/metis/blob/542030d73c8fcead9cdd90a339e0c36de7bd4279/crates/metis-web/examples/canvas_input/browser.rs):
  Rust-owned application state, typed events, surface presentation and
  teardown through Moirai browser bindings.
- [metis-cli web builder](https://github.com/ryancinsight/metis/blob/542030d73c8fcead9cdd90a339e0c36de7bd4279/crates/metis-cli/src/build/web.rs):
  existing locked wasm-bindgen version selection and generated loader.
- [Métis gesture policy](https://github.com/ryancinsight/metis/blob/542030d73c8fcead9cdd90a339e0c36de7bd4279/crates/metis-web/src/browser/gesture_policy.rs):
  browser input normalization and bounded CSS pan/zoom. Scientific
  plot-coordinate transforms are distinct from this private CSS policy;
  do not copy the event state machine into Iris.

## Proposed dependency direction

A leaf plotting application or Métis consumer adapter may depend on
Iris and Métis. Do not add a Métis dependency to iris-viz: Métis already
consumes Iris. Avoid a second browser framework or independently authored
JavaScript numerical implementation. Use the existing Metis CLI and
Moirai DOM/event/transport facilities where suitable.

Maintain the standalone HTML output contract while developing the new
runtime. The current builder stages a loader and wasm binary as separate
files; a single-file offline export is an additional packaging contract,
not a feature already delivered by that builder. Develop an explicit
offline packaging step and test file-scheme instantiation, rather than
assuming the generated loader can fetch its sibling in every browser.

## Qualification order

1. Compile iris-viz with and without default features for the browser
   target, without weakening native tests.
2. Complete native projection, tick, coordinate and hit-test contracts;
   compare independently derived edge cases before browser binding.
3. Implement a leaf application that consumes Iris and presents a
   borrowed RGBA8 frame through Métis. Reuse a single framebuffer and
   bounded input; start with an asymmetric heatmap.
4. Compare native and WASM pixels, axes, hit positions and missing data.
   Verify pan/zoom, resize, device scale and teardown in Chromium,
   Firefox and WebKit. Verify no authored duplicate numeric JS.
5. Qualify standalone offline packaging, then migrate line and scatter
   exports. Compare file bytes, allocations, frame times and upload calls
   on matched workloads; report measured values, not assumed speedups.
6. Delete the old numerical browser engine only when the replacement
   passes the same interactive and visual regression matrix.

This change adds a WASM compile gate; it does not introduce a browser
runtime or claim browser rendering parity.
