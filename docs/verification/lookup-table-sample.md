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
Twenty-five cases per run: the fifteen above (`direct`, `table_256`,
`table_4096` per map) and, per map, `direct_partial_sums` and
`table_256_partial_sums`. The partial-sum cases repeat `direct` and `table_256`
with eight independent `f32` accumulators in place of one dependent chain of
adds; the bench asserts at start-up that each pair of reductions agrees within
the rounding bound derived in its source, so a partial-sum case cannot time a
different computation. Each case is 200 ms warm-up and 500 ms measurement with
20 samples. The timed region is bounded by 25 x 700 ms = 17.5 s, well inside the
300 s suite bound. `cargo test --locked --bench lookup_table_sample` runs each
case once and proves build and execution only, not speed. A run that executed
the bench prints 25 `Success` lines; the exit code alone does not show it,
because a bench target without `harness = false` exits 0 having run nothing.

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

First record: the fifteen `direct`, `table_256` and `table_4096` cases.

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

## Codegen of the reduction sweeps

The sweeps were compiled with `cargo rustc --locked --bench
lookup_table_sample --profile bench -- --emit asm -C codegen-units=1 -C
symbol-mangling-version=v0` (toolchain `1.97.0`, x86-64 Windows) on an export of
`0e9d72ce`, and every instruction count below is taken over every mnemonic of
its function in that assembly. Single codegen unit and `#[inline(never)]` on the
two reduction functions make each sweep a separate symbol in the inspection
build; the timed build uses the default codegen units. `BlueRed` has no sweep
symbol of its own: its `bench_map` calls the `Grayscale` symbols, so the two
maps share one compiled sweep.

- `Grayscale::sample` returns `[value; 3]` and `BlueRed::sample` returns
  `[value, 0.0, 1.0 - value]`. The red channel of both is the input value
  itself, and the sweep reads only the red channel, so no map arithmetic
  remains. The `direct` sweep compiles to eight scalar `addss` instructions per
  loop trip, each loading an input element and adding it into one accumulator:
  a dependent chain, no packed instruction, no multiply.
- For `Grayscale` and `BlueRed`, the `direct_partial_sums` sweep compiles to
  packed `addps` on two independent 128-bit accumulators (18 `addps`). The
  `direct_partial_sums` sweeps of the other three maps contain no packed
  arithmetic and no `addps`: `Viridis` and `Turbo` hold 25 `addss`, 27 `subss`
  and 18 `mulss` among their SSE instructions, `NamedColorMap` (the
  `NamedColorMap::Viridis` case) holds 16 `addss`.
- The `table_256` and `table_4096` sweeps convert the input to an entry index
  with integer operations (exponent and mantissa extraction, a variable shift,
  a conditional move, a bounds compare that reaches a panic path), then load the
  4-byte red channel of the entry, at a 16-byte stride, and add it with one
  `addss`. No packed arithmetic appears in either table sweep, with or without
  partial sums. The partial-sum table sweep keeps its eight accumulators as
  scalars: counting every mnemonic of `red_sum_partial<table_red<Grayscale,
  256>>`, its only SSE instructions are 16 `addss`, 16 `xorps` (each zeroes
  one of `%xmm0` to `%xmm7`, in two groups of eight) and 4 `movaps` (saves and
  restores of `%xmm6` and `%xmm7`); no `addps` occurs.

## Second record: partial sums, load sampled during the runs

Three more `cargo bench` runs of the 25-case bench on the same host and profile,
Criterion's median per element in ns, no core isolation and no priority change.
Total processor use was sampled once per second by a separate process during
each run: run 1 over the build and the run (381 samples, median 74.5%, range
29.9% to 100%); run 2 over the bench (20 samples, median 47.9%, range 30.6% to
78.5%); run 3 over the bench (20 samples, median 36.2%, range 28.8% to 48.5%).
The host stayed shared and contended in all three, so the table supports
direction and order of magnitude only.

The first record was committed in `f20e577` and ran before that commit; the
second ran the 25-case bench over the library at `545d17c`. Both predate the
five uniform palettes (`Plasma`, `Viridis`, `Inferno`, `Magma`, `Turbo`) moving
to one shared RGB sampler (`fa88cef`), and the library sampling code is the
same at `f20e577` and `545d17c` (the only `src` difference is a doc comment and
the derived length of `ALL` in `named.rs`). Their `direct` figures, and so the
table-against-direct ratios for `Viridis`, `Turbo` and `NamedColorMap::Viridis`,
describe the earlier sampler and are not a measurement of the current one.
`Grayscale` and `BlueRed` sample through code that sampler change did not
touch, so the codegen section above and the partial-sum comparison below hold
for those two maps at the current revision. The assembly counts were read from
a build of `0e9d72ce`, not of `545d17c`; between the two, `src` differs only in
`interpolation.rs` and `table.rs`, which neither `sequential.rs` (`Grayscale`)
nor `lookup_table.rs` refers to.

| Map | Case | Run 1 | Run 2 | Run 3 |
| --- | --- | --- | --- | --- |
| Grayscale | direct | 0.42 | 0.41 | 0.39 |
| Grayscale | direct_partial_sums | 0.048 | 0.048 | 0.045 |
| Grayscale | table_256 | 1.13 | 1.11 | 0.73 |
| Grayscale | table_256_partial_sums | 0.78 | 0.81 | 0.66 |
| BlueRed | direct | 0.41 | 0.41 | 0.39 |
| BlueRed | direct_partial_sums | 0.049 | 0.047 | 0.045 |
| BlueRed | table_256 | 0.87 | 1.07 | 0.96 |
| BlueRed | table_256_partial_sums | 0.79 | 0.82 | 0.60 |
| Viridis | direct | 5.31 | 5.60 | 5.72 |
| Viridis | direct_partial_sums | 8.84 | 7.68 | 6.65 |
| Viridis | table_256 | 0.91 | 1.02 | 0.98 |
| Viridis | table_256_partial_sums | 0.76 | 0.79 | 0.79 |
| Turbo | direct | 10.95 | 7.19 | 10.95 |
| Turbo | direct_partial_sums | 10.11 | 8.80 | 7.69 |
| Turbo | table_256 | 1.08 | 1.10 | 0.98 |
| Turbo | table_256_partial_sums | 0.80 | 0.75 | 0.74 |
| NamedColorMap::Viridis | direct | 10.17 | 6.99 | 7.77 |
| NamedColorMap::Viridis | direct_partial_sums | 11.22 | 6.56 | 7.83 |
| NamedColorMap::Viridis | table_256 | 1.05 | 1.02 | 0.88 |
| NamedColorMap::Viridis | table_256_partial_sums | 0.78 | 0.65 | 0.74 |

The `table_4096` cases ran as well; they are omitted because the first record
found no resolution effect and this record's `table_4096` medians (0.79 to 1.14
over all five maps) overlap the `table_256` range (0.73 to 1.13).

## Which explanation holds

Two explanations for the 0.4 ns per element of the closed-form direct cases
were open. The assembly and the second record settle them in direction:

- Closed-form arithmetic vectorizing across the sweep does not hold. No map
  arithmetic remains in the `Grayscale` or `BlueRed` direct sweep, because the
  reduced red channel is the input itself; the sweep is the reduction alone,
  and it is scalar.
- The sequential `f32` sum as the cost holds for the direct cases. Replacing it
  with independent accumulators, which the `Grayscale` and `BlueRed` direct
  sweep compiles to packed `addps`, lowered `Grayscale` and `BlueRed` direct
  cost from 0.39 to 0.42 ns to 0.045 to 0.049 ns, a factor of about 8 to 9 in
  all six run-by-map cells.
- The table is slower than direct evaluation for these two maps because it adds
  an index computation and a load per element that the direct sweep does not
  have, not because direct evaluation is fast arithmetic. With the chain
  removed from both, `table_256_partial_sums` costs roughly 13 to 18 times
  `direct_partial_sums` for `Grayscale` and `BlueRed`, so the gap is larger,
  not removed.
- Partial sums lowered `table_256` in all 15 run-by-map cells (0.60 to 0.82 ns
  against 0.73 to 1.13 ns), so part of the table's sequential cost overlapped
  the chain. For the three interpolated maps `direct_partial_sums` lies neither
  consistently below nor above `direct`: the two ranges overlap.

These are contended observations. The red-only reduction lets the compiler drop
channel arithmetic that a consumer using every channel would perform, so the
closed-form direct figures are a floor, most visibly for the `1.0 - value`
channel of `BlueRed`.

The backlog tracks the controlled confirmation (core affinity with lowered
contender priority or a host bench lease, a noise bound derived independently
of the judged runs, or an instruction-count measurement).
