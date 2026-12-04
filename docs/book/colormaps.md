# Color Maps

Iris provides a closed set of normalized scalar-to-color laws, all sharing the
`ColorMap` trait. Each map is a pure function `c : [0, 1] → [0, 1]⁴` with no
mutable state: the normalized input scalar maps to an RGBA tuple whose four
channels also lie in `[0, 1]`.

## The `ColorMap` Trait

```rust,ignore
pub trait ColorMap: Copy {
    fn sample(self, value: Normalized) -> Rgba;
}
```

`sample` receives a [`Normalized`](./colormaps.md) value — a validated `f32` in
`[0, 1]` — and returns an `Rgba` struct (four normalized `f32` channels). The
`Copy` bound means maps are cheap to pass by value and store inline.

The RGB channels are normalized sRGB-encoded display values, while alpha is
normalized linear opacity. Built-in maps and interpolation operate in encoded
sRGB channel space, not linear-light RGB. `Rgba::to_rgba8` therefore applies
`round(255v)` directly without an additional transfer function. A consumer that
needs physically meaningful light or energy blending must convert to
linear-light RGB before that operation and encode the result at its output
boundary.

## `Normalized` Input

[`Normalized`] wraps a `f32` that has been validated to be finite and in
`[0, 1]`. Construction returns an `IrisResult`:

```rust,ignore
let n = Normalized::new(0.75)?;      // validated floating-point construction
let n = Normalized::from_u8(192);    // exact: 192 / 255, no validation branch
```

## `Rgba` Output

[`Rgba`] wraps `[f32; 4]`. RGB channels are normalized sRGB-encoded values and
alpha is normalized linear opacity; every channel remains in `[0, 1]`.

## Built-In Named Maps

All built-in maps are available through `NamedColorMap`, a `#[non_exhaustive]`
enum that can be used for runtime color-map selection:

```rust,ignore
use iris::color::NamedColorMap;

let map = NamedColorMap::Viridis;
let color = map.sample(Normalized::from_u8(128));
```

`NamedColorMap::ALL` lists the 14 built-in maps in stable display order.

### Sequential maps

| Variant | Description |
|---------|-------------|
| `Grayscale` | Monotone black-to-white |
| `Inverted` | Monotone white-to-black |
| `Hot` | Black → red → yellow → white |
| `Cool` | Cyan to magenta |
| `Bone` | Gray-blue sequential |
| `Plasma` | Purple-orange-yellow |
| `Viridis` | Perceptually ordered purple-green-yellow |
| `Inferno` | Black-purple-red-orange-yellow |
| `Magma` | Black-purple-red-orange-white |
| `Turbo` | High-dynamic-range rainbow-like |
| `Rainbow` | Blue-to-red HSV hue sweep |

### Diverging maps

| Variant | Description |
|---------|-------------|
| `CoolWarm` | Piecewise-linear blue-white-red |
| `BlueRed` | Linear blue-to-red, no neutral midpoint |

### Multi-hue non-sequential

| Variant | Description |
|---------|-------------|
| `Jet` | Blue-cyan-green-yellow-red |

## Table-Defined Maps

Viridis, Inferno, Plasma, Magma and Turbo store one RGB triple per control
point. They have four or eight equal intervals. A single scaled coordinate
therefore selects the lower RGB triple and the interpolation weight for all
three channels. Bone and Jet locate the interval for each channel separately
because their knots differ. All seven interpolate in normalized sRGB-encoded
space between neighboring control values. Each result lies within the convex hull
of those values, preserving the normalized channel bounds.

The [reference agreement chapter](palette-reference.md) states the measured
per-channel differences for the seven approximations and their finite-grid scope.

## `LookupTable`

[`LookupTable`] is a separate, optional cache, `LookupTable<M, N>`, built from
any `ColorMap` via `LookupTable::from_map`. It stores `N` entries sampled
uniformly across `[0, 1]`, including both endpoints, and `M` is type-level
evidence only — the
strategy adds no runtime storage. `LookupTable::sample` selects the *nearest*
of those `N` entries; it does not interpolate between them, so table resolution
sets the quantization step of the cached law.

The tradeoff depends on the color law and the workload. The red-channel sweep
in `docs/verification/lookup-table-sample.md` measured the earlier per-channel
search implementation of the interpolated palettes; the `uniform_palette`
benchmark measures direct full-color writes with the shared RGB sampler. Use the
same output workload when choosing between direct sampling and nearest-entry
lookup.

For `Grayscale` and `BlueRed` the same sweep found the table slower by roughly a
factor of two to three, and the assembly explains it: the red channel of those
two maps is the input value, so direct evaluation leaves nothing to compute but
the sum, while a table adds an index computation and a load per element. A table
is worth building only when evaluating the map costs more than that lookup, and
not for a map whose channels are the input or one subtraction from it. The
document gives the cases, the assembly, the run-to-run variation and what is
unmeasured; no finer ratio is claimed.

Indexing rounds the exact represented coordinate against the ideal uniform
grid, with midpoint ties choosing the higher entry. Byte conversion uses the
same quantizer at 256 levels. The [quantization proof](quantization.md) states
the integer bounds and the independent boundary tests.

## Custom Maps

Implement `ColorMap` on any `Copy` type to add a custom law:

```rust,ignore
#[derive(Clone, Copy)]
struct MyMap;

impl iris::color::ColorMap for MyMap {
    fn sample(self, value: iris::color::Normalized) -> iris::color::Rgba {
        // ...
    }
}
```

A custom map composes with the rest of Iris without changes to its internals:
`LookupTable::from_map` accepts it, and any consumer generic over `M: ColorMap`
monomorphizes to it. The `RenderBackend` trait is generic over the *view* type
it renders, not over a color map, so map selection stays on the consumer's side
of the seam.
