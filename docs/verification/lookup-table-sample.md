# Lookup-table sampling cost

`LookupTable::sample` caches a color law in `N` entries and selects the nearest
one. This note records a contended wall-clock observation of that cache against
evaluating the map directly. It supports a direction and an order of magnitude
and nothing finer; it is not a controlled measurement. The bench is
`benches/lookup_table_sample.rs`. No library code changed.

## Instrument

Each case sweeps 1,024 normalized inputs on the uniform grid
`index / 1023` and sums the red channel, so every case does the same input work.
`direct` calls `ColorMap::sample`; `table_256` and `table_4096` call
`LookupTable::<M, N>::sample` on a table built from the same map. Inputs and
the map pass through `black_box`, and the sum is returned to Criterion. The
reported unit is nanoseconds per input element: the Criterion per-iteration
median divided by 1,024.

Five maps: `Grayscale`, `BlueRed`, `Viridis`, `Turbo` and `NamedColorMap::Viridis`.
Fifteen cases, each 200 ms warm-up and 500 ms measurement with 20 samples. The
timed region is bounded by 15 x 700 ms = 10.5 s, well inside the 300 s suite
bound. `cargo test --locked --bench lookup_table_sample` runs each case once and
proves build and execution only, not speed. A run that executed the bench prints
15 `Success` lines; the exit code alone does not show it, because a bench
target without `harness = false` exits 0 having run nothing.

## Conditions of the observation

- Machine class: Intel Core Ultra 9 285K, 24 cores, 24 logical processors,
  31.7 GiB RAM, Windows 11. Toolchain `1.97.0` (`rust-toolchain.toml`).
- Profile: `bench`, inheriting `release` (`overflow-checks = true`,
  `strip = "symbols"`, default `opt-level`). Criterion 0.8.2, default features
  off.
- Load: the host was shared with other build and test processes and no core
  isolation or priority change was applied. Total CPU use was sampled once
  before the runs, at 59% to 78%, and not during them. These timings are
  therefore contended wall-clock readings, not a quiet-host measurement.
- Method: three independent `cargo bench` runs, one Criterion output directory
  each. A cell is `median [95% confidence interval]` in ns per element from that
  run. The interval is Criterion's within-run bootstrap; it does not cover the
  run-to-run variation visible in the table.
- Dependency: `criterion` is a dev-dependency. Its `alloca` dependency compiles
  C through `cc` (dev builds only), and its `unicode-ident` dependency is
  licensed `(MIT OR Apache-2.0) AND Unicode-3.0`.

## Results

| Map | Case | Run 1 | Run 2 | Run 3 | Spread of the three run medians |
| --- | --- | --- | --- | --- | --- |
| Grayscale | direct | 0.41 [0.40, 0.42] | 0.40 [0.39, 0.41] | 0.52 [0.42, 0.60] | 28% |
| Grayscale | table_256 | 1.07 [0.96, 1.12] | 1.30 [1.24, 1.64] | 1.13 [1.08, 1.36] | 21% |
| Grayscale | table_4096 | 1.13 [1.08, 1.18] | 1.12 [1.02, 1.23] | 0.93 [0.75, 1.10] | 18% |
| BlueRed | direct | 0.41 [0.38, 0.41] | 0.42 [0.38, 0.46] | 0.40 [0.38, 0.42] | 4% |
| BlueRed | table_256 | 1.08 [0.91, 1.12] | 1.01 [0.88, 1.14] | 0.97 [0.81, 1.04] | 11% |
| BlueRed | table_4096 | 1.08 [1.00, 1.13] | 0.93 [0.83, 1.05] | 1.03 [0.94, 1.13] | 15% |
| Viridis | direct | 6.46 [5.88, 7.28] | 7.65 [7.44, 8.07] | 7.48 [6.91, 7.65] | 16% |
| Viridis | table_256 | 1.07 [1.03, 1.15] | 1.16 [1.14, 1.23] | 0.90 [0.82, 0.99] | 24% |
| Viridis | table_4096 | 1.15 [1.07, 1.17] | 1.55 [1.33, 1.76] | 1.03 [0.84, 1.10] | 45% |
| Turbo | direct | 9.60 [8.71, 10.21] | 8.30 [6.92, 8.67] | 11.12 [9.53, 11.57] | 29% |
| Turbo | table_256 | 0.97 [0.87, 1.06] | 1.10 [0.95, 1.19] | 1.03 [0.93, 1.07] | 13% |
| Turbo | table_4096 | 1.06 [0.93, 1.11] | 0.98 [0.85, 1.10] | 1.00 [0.93, 1.02] | 7% |
| NamedColorMap::Viridis | direct | 7.86 [7.42, 8.30] | 8.36 [7.57, 9.37] | 7.91 [7.09, 8.40] | 6% |
| NamedColorMap::Viridis | table_256 | 1.01 [0.85, 1.09] | 1.19 [1.13, 1.23] | 1.00 [0.96, 1.07] | 19% |
| NamedColorMap::Viridis | table_4096 | 1.04 [0.84, 1.13] | 0.88 [0.80, 0.95] | 1.09 [1.03, 1.13] | 21% |

## Observations

Ratios below divide the direct cell by the table cell of the same run, using the
table's two-decimal medians; each span is the minimum to the maximum over the
three runs and both table sizes.

- `Viridis`, `Turbo` and `NamedColorMap::Viridis`: direct cost over table cost
  ranged from 4.9 to 11.1. The table was faster in all 18 combinations of map,
  size and run.
- `Grayscale` and `BlueRed`: direct cost over table cost ranged from 0.31 to
  0.56. The table was slower in all 12 combinations.
- `table_256` against `table_4096`: the cells overlap within the observed
  run-to-run variation, so no resolution effect is read from them.

## What this supports

The table is faster than direct evaluation by roughly an order of magnitude for
the interpolated palette maps, and slower by roughly a factor of two for the
closed-form `Grayscale` and `BlueRed`, in a batch sweep. The spans above are
observations under contention. No narrower ratio, no noise bound and no
resolution effect is claimed, and the spread column describes these three runs
only.

Not measured: absolute speed on a quiet host, other maps, other resolutions (a
65,536-entry table is 1 MiB), single-sample call latency, and cache pressure
from a larger working set. The sweep is a batch of 1,024 independent samples; a
per-sample call in a loop with other work may differ.

## Open explanations

Two explanations for the 0.4 ns per element of the closed-form direct cases are
untested; no assembly was inspected:

- the closed-form arithmetic vectorizes across the sweep, while a table lookup
  is a quantize-and-gather per element;
- every case reduces with a sequential `f32` sum, a dependent chain of adds
  that sets a latency floor common to all cases, so the closed-form ratio may
  reflect that reduction as much as the map.

The backlog tracks the controlled confirmation (core affinity with lowered
contender priority or a host bench lease, load sampled during the runs, a
noise bound derived independently of the judged runs, or an instruction-count
measurement) and the closed-form slowdown itself.
