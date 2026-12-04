//! Direct color-map evaluation against `LookupTable` nearest-entry lookup.
//!
//! Each case sweeps the same `INPUTS` normalized values on a uniform grid over
//! `[0, 1]` and reduces the red channel, so every case does the same input work
//! and differs only in how the color is produced: `direct` calls
//! `ColorMap::sample` on the map, `table_<N>` indexes an `N`-entry
//! `LookupTable` built from it. Throughput is reported per element.
//!
//! `direct` and `table_<N>` reduce with one sequential `f32` sum, a dependent
//! chain of adds. The `_partial_sums` cases repeat `direct` and `table_256`
//! with `PARTIAL_SUMS` independent accumulators, which removes that chain from
//! the critical path; they exist to separate the cost of the reduction from the
//! cost of producing the color.
//!
//! Wall-clock budget: `CASES` benchmarks, each `WARM_UP_MS + MEASUREMENT_MS`,
//! bound the timed region by `TIMED_BUDGET_MS` = 25 x 700 ms = 17.5 s, far
//! below the 300 s default suite bound. `cargo test --locked --bench lookup_table_sample` runs
//! each case once in `--test` mode, which proves build and execution only.

use core::hint::black_box;
use core::time::Duration;

use criterion::measurement::WallTime;
use criterion::{BenchmarkGroup, Criterion, Throughput, criterion_group, criterion_main};
use iris::color::map::{BlueRed, Grayscale, Turbo, Viridis};
use iris::color::{ColorMap, LookupTable, NamedColorMap, Normalized};

/// Inputs swept per iteration: a power of two that keeps the input slice at
/// 4 KiB, resident in L1 on every supported target, so input loads do not
/// dominate a case that costs a few nanoseconds per element.
const INPUTS: u16 = 1024;

/// Maps compared, in the order their groups run.
const MAPS: u64 = 5;

/// Cases per map: `direct` and one per table resolution, then the two
/// `_partial_sums` cases.
const CASES_PER_MAP: u64 = 5;

/// Total benchmarks in this binary.
const CASES: u64 = MAPS * CASES_PER_MAP;

/// Independent accumulators in the `_partial_sums` reductions: eight give the
/// adds enough independent chains to overlap, where one accumulator serializes
/// every add behind the one before it. The direct sweep compiles them to two
/// 128-bit vectors on baseline x86-64; the table sweep keeps eight scalars.
const PARTIAL_SUMS: usize = 8;

/// Warm-up per case, in milliseconds.
const WARM_UP_MS: u64 = 200;

/// Measurement window per case, in milliseconds.
const MEASUREMENT_MS: u64 = 500;

/// Samples per case; Criterion's minimum is 10.
const SAMPLES: usize = 20;

/// Bound on the timed region of the whole binary, in milliseconds. Criterion
/// adds sample bookkeeping and analysis on top, so this bounds the timed
/// region, not the process.
const TIMED_BUDGET_MS: u64 = CASES * (WARM_UP_MS + MEASUREMENT_MS);

const _: () = assert!(
    TIMED_BUDGET_MS < 300_000,
    "the timed region must fit the 300 s default suite bound",
);

fn unit_grid() -> Vec<Normalized> {
    let last = f32::from(INPUTS - 1);
    (0..INPUTS)
        .map(|index| {
            Normalized::new(f32::from(index) / last)
                .expect("invariant: index / last lies in [0, 1] for index <= last")
        })
        .collect()
}

/// Red channel of every input, summed in sequence: one dependent chain of adds.
fn red_sum(inputs: &[Normalized], sample: impl Fn(Normalized) -> f32) -> f32 {
    inputs.iter().map(|&value| sample(value)).sum()
}

/// Red channel of every input, summed into `PARTIAL_SUMS` independent
/// accumulators that combine once at the end.
fn red_sum_partial(inputs: &[Normalized], sample: impl Fn(Normalized) -> f32) -> f32 {
    let (blocks, tail) = inputs.as_chunks::<PARTIAL_SUMS>();
    let mut partials = [0.0_f32; PARTIAL_SUMS];
    for block in blocks {
        for (partial, &value) in partials.iter_mut().zip(block) {
            *partial += sample(value);
        }
    }
    for &value in tail {
        partials[0] += sample(value);
    }
    partials.iter().sum()
}

/// Bound on `|sequential - partial|` for sums of `count` terms in `[0, 1]`.
///
/// Under the rounding model `fl(a + b) = (a + b)(1 + d)`, `|d| <= u` with
/// `u = 2^-24`, a term that passes through `k` additions carries a factor
/// `prod(1 + d_j)` within `gamma_k = k * u / (1 - k * u)` of one. In the
/// sequential order `k <= count - 1`; in the partial-sum order a term passes
/// through at most `count / PARTIAL_SUMS` lane additions and `PARTIAL_SUMS - 1`
/// combining additions, also at most `count - 1`. Each result is therefore
/// within `gamma_(count-1) * S` of the exact sum `S <= count`, and the two
/// differ by at most twice that.
fn reduction_order_bound(count: u16) -> f32 {
    let steps = f32::from(count - 1);
    let gamma = steps * (f32::EPSILON / 2.0) / (1.0 - steps * (f32::EPSILON / 2.0));
    2.0 * gamma * f32::from(count)
}

/// Fails the run when the two reductions of one case disagree beyond rounding,
/// so a `_partial_sums` case cannot time a different computation.
fn assert_reductions_agree(label: &str, sequential: f32, partial: f32) {
    let bound = reduction_order_bound(INPUTS);
    assert!(
        (sequential - partial).abs() <= bound,
        "{label}: sequential {sequential} and partial-sum {partial} differ by more than {bound}",
    );
}

/// Red channel of `map` at a value, evaluated directly.
fn direct_red<M: ColorMap>(map: M) -> impl Fn(Normalized) -> f32 + Copy {
    move |value| map.sample(value).channels()[0]
}

/// Red channel of the nearest entry of `table` at a value.
fn table_red<M: ColorMap, const N: usize>(
    table: &LookupTable<M, N>,
) -> impl Fn(Normalized) -> f32 + Copy {
    move |value| table.sample(value).channels()[0]
}

fn bench_map<M: ColorMap>(criterion: &mut Criterion, name: &str, map: M, inputs: &[Normalized]) {
    let mut group: BenchmarkGroup<'_, WallTime> = criterion.benchmark_group(name);
    group
        .throughput(Throughput::Elements(u64::from(INPUTS)))
        .warm_up_time(Duration::from_millis(WARM_UP_MS))
        .measurement_time(Duration::from_millis(MEASUREMENT_MS))
        .sample_size(SAMPLES);

    let table_256 = LookupTable::<M, 256>::from_map(map);
    let table_4096 = LookupTable::<M, 4096>::from_map(map);

    assert_reductions_agree(
        &format!("{name}/direct"),
        red_sum(inputs, direct_red(map)),
        red_sum_partial(inputs, direct_red(map)),
    );
    assert_reductions_agree(
        &format!("{name}/table_256"),
        red_sum(inputs, table_red(&table_256)),
        red_sum_partial(inputs, table_red(&table_256)),
    );

    group.bench_function("direct", |bench| {
        bench.iter(|| red_sum(black_box(inputs), direct_red(black_box(map))));
    });
    group.bench_function("table_256", |bench| {
        bench.iter(|| red_sum(black_box(inputs), table_red(black_box(&table_256))));
    });
    group.bench_function("table_4096", |bench| {
        bench.iter(|| red_sum(black_box(inputs), table_red(black_box(&table_4096))));
    });
    group.bench_function("direct_partial_sums", |bench| {
        bench.iter(|| red_sum_partial(black_box(inputs), direct_red(black_box(map))));
    });
    group.bench_function("table_256_partial_sums", |bench| {
        bench.iter(|| red_sum_partial(black_box(inputs), table_red(black_box(&table_256))));
    });

    group.finish();
}

fn lookup_table_sample(criterion: &mut Criterion) {
    let inputs = unit_grid();
    bench_map(criterion, "Grayscale", Grayscale, &inputs);
    bench_map(criterion, "BlueRed", BlueRed, &inputs);
    bench_map(criterion, "Viridis", Viridis, &inputs);
    bench_map(criterion, "Turbo", Turbo, &inputs);
    bench_map(
        criterion,
        "NamedColorMap_Viridis",
        NamedColorMap::Viridis,
        &inputs,
    );
}

criterion_group!(benches, lookup_table_sample);
criterion_main!(benches);
