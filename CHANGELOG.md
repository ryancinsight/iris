# Changelog

## Unreleased

### Fixed

- Keep adjacent representable heatmap centers in their original cells when
  rounded interior midpoints would otherwise assign a center to its neighbor.
  The shared axis edge policy applies to native sampling and HTML payloads.

## iris-plot-html 0.2.1

### Fixed

- Draw overlapping scatter markers back to front and select the frontmost
  point on hover. This release ships the corrected embedded Canvas renderer;
  upgrading the Rust plotting dependency alone does not replace that script.

## 0.2.7

### Added

- `Rgba8::interpolate_premultiplied_f64(to, t)`: premultiplied color
  interpolation at a real fraction (CSS Color 4 §13.5 effective weight, alpha
  by `t`, one rounding per channel), for eased transitions. Bit-identical to
  Metis's eased-transition interpolation, which moves here.

### Fixed

- `quantize_half_up` no longer claims `with_coverage` uses it.

## 0.2.6

### Added

- `color::Rgba8`, the one 8-bit straight-alpha display color for Atlas
  raster hosts. Metis's framebuffer `Color` and Gaia's rasterizer `Rgba8`
  were two copies of it with an unwritten shared word order; both can now
  use this type. It is `#[repr(C)]` and `eunomia::Pod`, so RGBA8 byte
  buffers and pixel slices share one allocation.
- Exact byte color laws on `Rgba8`, written once as the reference
  definitions that host span and lane kernels must equal: the `0xAARRGGBB`
  presentation word (`to_argb32`/`from_argb32`), `#RGB[A]`/`#RRGGBB[AA]`
  parsing and `Display`, straight-alpha source-over (`over`, and
  `over_opaque` for the 16-bit-lane form), premultiplied rational
  interpolation (`interpolate_premultiplied`, `u32` fractions widened
  internally so none overflows), byte premultiplication (`premultiplied`),
  antialiasing coverage (`with_coverage`), premultiplied `f64` conversion in
  both directions with the shared `quantize_half_up` quantizer, the lighting
  `scaled` factor, and lossless conversion to and from `Rgba`. Painting a
  transparent source over a transparent destination leaves the destination
  unchanged, as Metis's compositor does.

### Changed

- `iris-viz` depends on eunomia 0.13.6 (`derive`; `std` follows Iris's
  `std` feature). Eunomia was already in the graph through aequitas.

## 0.2.5

### Added

- Axis, series, field, and plot constructors that take an aequitas 0.11.0
  linear unit. The abbreviation is `LinearUnit::SYMBOL`. Readback uses
  `Quantity::in_unit`. Display kernels stay on borrowed `f64` already
  expressed in that unit.
- `ScalarFieldView` documents C-order indexing (`value_at`, last extent
  fastest). Optional `FieldGeometry` carries axis-aligned `Length` spacing
  and origin. Spacing and origin are different types.
- Distinct horizontal and vertical heatmap axes, line axes, and scatter
  x/y/z, so those arguments cannot be swapped. A scatter domain shares one
  dimension. Yaw and pitch can be aequitas `Angle` values, read in radians
  once per camera.

### Changed

- `iris-viz` depends on aequitas 0.11.0 with default features disabled.
- The HTML adapter can emit `units` beside quantity names. Coordinate
  arrays, edges, and color samples are unchanged. The HTML crate version
  stays 0.2.0; its Iris floor moves to 0.2.5.
- Published constructors remain: `PlotView::{lines, heatmap, scatter}`,
  struct-literal `ColorScale`, `Axis::with_unit`, `ScatterDomain::from_points`,
  and `ScatterCamera::from_angles` with raw radians. Binary transport v1 is
  unchanged. Wire's minimum Iris 0.2.3 requirement remains unchanged.

Field origin stays `Length` until aequitas distinguishes a position from a
displacement (`TODO(aequitas#212)`). This repository does not publish the
crate or create a release tag.

## 0.2.4

### Added

- Allocation-free scientific line segment clipping and stable nearest-sample
  selection in display pixels.
- Borrowed scatter scenes with shared color normalization, marker visibility
  and painter-order selection. Missing and transparent markers do not enter
  the painted scene.

### Changed

- Heatmaps and scatter share the same normalized color boundary. The HTML
  adapter reuses the shared line-domain reduction without changing its JSON
  bounds or public constructor contract. Binary transport v1 is unchanged;
  wire consumers may continue to resolve the compatible Iris 0.2 series.

## 0.2.3

### Added

- Renderer-independent borrowed scientific plot views for line series, heatmaps
  and scatter data, with one validation owner and no numeric storage copies.
- The HTML adapter accepts the shared view directly and preserves its existing
  constructors and typed errors through a forwarding facade. This prepares
  the same model for native/WASM consumers and binary dataset encoding.

## 0.2.2

### Added

- Plot-specific orthographic scatter camera and deterministic frontmost
  painted-marker selection using the actual marker radius.
- Borrowed scientific heatmap frame generation with shared viewport sampling,
  explicit color range, transparent missing values, and caller-owned RGBA8
  and column scratch storage. Reuse repeated cell colors and output rows.

### Verification

- Independent camera, hit-test, irregular-axis, pan/zoom and palette pixel
  fixtures; native and WASM build gates retained.
- This release enables the Métis browser integration fixture. It does not
  replace the standalone HTML interaction engine yet.

## 0.2.1

### Added

- Shared Rust plotting ranges, validated heatmap display axes, scatter domains,
  normalized viewport transforms, and streamed numerical ticks. No new runtime
  dependency or breaking change to the existing 0.2 color or view contracts.
- Locked no-default and all-feature builds for the browser WASM target.

### Changed

- The restored standalone HTML adapter (iris-plot-html 0.2.0) computes finite
  ranges, heatmap edges and scatter-domain scale in Rust. Its published Iris
  dependency floor is 0.2.1, not the older palette-only 0.2.0 release.

## 0.2.0

### Fixed

- Plasma, Viridis, Inferno, Magma, and Turbo use the Matplotlib 3.11.2
  reference colors at 33 evenly spaced knots. The largest measured absolute
  sRGB channel error on the reference grid is now 0.020512. Applications that
  compare rendered output should update expected colors for these five maps.

### Changed

- Five uniform scientific palettes share one interval calculation across RGB
  channels and store one RGB triple per knot.

## 0.1.4 — 2026-10-30

### Fixed

- [patch] Quantize the exact represented color coordinate to the nearest byte
  or lookup-table index, with ties upward. Floating-point rounding before the
  integer conversion could previously select the upper bin below a midpoint
  and perturb an integral index at the largest supported table resolution.
- Share one allocation-free integer codec across both conversions. Retain
  channel validation, table bounds, palette values, features and dependencies.
- Cover midpoint neighbors, all byte boundaries, signed zero, subnormals and
  the maximum table resolution against an independent exact-product oracle.


All notable changes are documented in this file.

## 0.1.3

### Added

- [patch] Release-pinned Matplotlib reference fixtures and measured RGB agreement
  tests for Bone, Jet, Plasma, Viridis, Inferno, Magma and Turbo; document the
  six-decimal outward bounds on the 1,025-point grid. Keep all palette values
  and public APIs unchanged. Preserve fixture provenance and upstream notices.

## Unreleased

### Added

- The normalized sRGB-encoded RGB and linear-opacity alpha convention, direct
  `round(255v)` byte quantization, and the non-linear-light interpolation
  contract are now documented and tested.
- A crates.io trusted-publishing workflow for the `iris-viz` package; the Rust
  import path remains `iris`.
- A zero-sized linear blue-to-red color-map strategy and corresponding
  runtime-selection variant for direct CFDrs integration.
- Inferno, magma, and turbo built-in color-map strategies and runtime variants
  for consumer migration of duplicated visualization laws.
- Public normalized color laws and const-generic lookup tables.
- Branch-free conversion from the complete 8-bit grid to normalized color
  coordinates.
- Zero-copy series and const-rank scalar-field views.
- GAT render-backend contract for lending reusable frame storage.
- ADR, executable examples, law tests, documentation, and CI gates.
- Document and pin the zero-extent contract for `ScalarFieldView::new`: a
  shape containing a zero extent is valid only with an empty `values` slice,
  preserving the borrowed storage pointer with no sentinel allocation. A
  value-semantic test asserts the empty view keeps its extents, its storage
  pointer, and its shape.
- Add an exhaustive defining-module law test that rejects duplicate or omitted
  entries in `NamedColorMap::ALL` while retaining the public enum's
  `#[non_exhaustive]` compatibility contract.

### Fixed

- Standalone HTML scatter hover selects the frontmost visible marker only
  within its drawn radius, matching native scatter picking.

- [patch] Make scalar-field zero cardinality independent of axis order. After
  checked prefix overflow, recognize a later zero extent; accept empty storage
  or report the exact zero/actual mismatch. Keep nonzero overflow, positive-rank
  enforcement, borrowed storage and iterator behavior unchanged.
- Add dimension-permutation, nonzero-overflow, zero-sized-element and rank-zero
  regression controls, including no-default coverage. Keep layout-provider and
  publication/authentication contracts outside this correction.

The crate version moves to 0.1.2 with this correction. Source/oracle and
caller/resource evidence is in `docs/verification/zero-cardinality.md`; the
release/authentication acceptance in IRIS-003 stays open, and no whole-render
performance guarantee is claimed.
