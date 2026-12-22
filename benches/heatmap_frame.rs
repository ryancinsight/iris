//! Compare shared heatmap sampling with a per-pixel reference path.

use aequitas::systems::si::{dimensions::Dimensionless, units::One};
use core::{hint::black_box, time::Duration};
use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use iris::{
    color::{ColorMap, Normalized, map::Viridis},
    plot::{Heatmap, HorizontalAxis, PlotRange, PlotViewport, VerticalAxis},
    view::ScalarFieldView,
};

#[expect(
    clippy::cast_possible_truncation,
    reason = "match the public binary32 normalized palette contract"
)]
fn naive_frame(
    heatmap: Heatmap<'_>,
    view: PlotViewport,
    [width, height]: [u16; 2],
    output: &mut [u8],
) {
    let row_bytes = usize::from(width) * 4;
    for (row, y) in output.chunks_exact_mut(row_bytes).zip(0..height) {
        let v = 1.0 - (f64::from(y) + 0.5) / f64::from(height);
        for (pixel, x) in row.chunks_exact_mut(4).zip(0..width) {
            let u = (f64::from(x) + 0.5) / f64::from(width);
            let rgba = heatmap
                .sample(view, [u, v])
                .and_then(|cell| cell.value)
                .map_or([0; 4], |value| {
                    let value = Normalized::new(value as f32).expect("unit fixture");
                    Viridis.sample(value).to_rgba8()
                });
            pixel.copy_from_slice(&rgba);
        }
    }
}

fn case(criterion: &mut Criterion, source_size: u16, output_size: u16) {
    let x: Vec<_> = (0..source_size)
        .map(|i| f64::from(i) + f64::from(i % 4) * 0.125)
        .collect();
    let y: Vec<_> = (0..source_size)
        .map(|i| f64::from(i) * 1.25 + f64::from(i % 3) * 0.25)
        .collect();
    let n = usize::from(source_size);
    let values: Vec<_> = (0..u32::from(source_size).pow(2))
        .map(|index| {
            if index % 31 == 0 {
                f64::NAN
            } else {
                f64::from((index * 19) % 257) / 256.0
            }
        })
        .collect();
    let heatmap = Heatmap::new(
        HorizontalAxis::new::<Dimensionless, One>("x", &x).expect("x"),
        VerticalAxis::new::<Dimensionless, One>("y", &y).expect("y"),
        ScalarFieldView::new(&values, [n, n]).expect("field"),
        PlotRange::unit(),
    )
    .expect("heatmap");
    let view = PlotViewport::new([-0.125, 0.125], 1.25).expect("view");
    let width = usize::from(output_size);
    let mut optimized = vec![0; width * width * 4];
    let mut reference = optimized.clone();
    let mut columns = vec![None; width];
    let size = [u32::from(output_size); 2];
    naive_frame(heatmap, view, [output_size; 2], &mut reference);
    heatmap
        .render_rgba8(Viridis, view, size, &mut optimized, &mut columns)
        .expect("target");
    assert_eq!(reference, optimized, "matched case must be byte-identical");

    let mut group = criterion.benchmark_group(format!("heatmap/{source_size}_to_{output_size}"));
    group.throughput(Throughput::Elements(u64::from(output_size).pow(2)));
    group.bench_function("per_pixel", |b| {
        b.iter(|| {
            naive_frame(black_box(heatmap), view, [output_size; 2], &mut reference);
            black_box(&reference);
        });
    });
    group.bench_function("reused_rows_columns", |b| {
        b.iter(|| {
            black_box(heatmap)
                .render_rgba8(Viridis, view, size, &mut optimized, &mut columns)
                .expect("target");
            black_box(&optimized);
        });
    });
    group.finish();
}

fn frames(criterion: &mut Criterion) {
    case(criterion, 128, 512);
    case(criterion, 512, 512);
    case(criterion, 512, 128);
}

criterion_group! {
    name = benches;
    config = Criterion::default().warm_up_time(Duration::from_millis(200))
        .measurement_time(Duration::from_millis(500)).sample_size(10);
    targets = frames
}
criterion_main!(benches);
