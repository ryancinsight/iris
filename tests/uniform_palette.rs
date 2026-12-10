//! Check the public control colors and scalar interpolation against the pinned reference.
use iris::color::map::{Inferno, Magma, Plasma, Turbo, Viridis};
use iris::color::{ColorMap, Normalized};
use tracing::info_span;
use tracing_subscriber::fmt::format::FmtSpan;

const INTERVALS: u16 = 32;

#[expect(
    clippy::cast_possible_truncation,
    reason = "the public map returns the correctly rounded binary32 reference colors"
)]
fn check<M: ColorMap>(map: M, fixture: &[u8]) {
    let _map = info_span!("palette", strategy = std::any::type_name::<M>()).entered();
    let rows: Vec<[u64; 3]> = serde_json::from_slice(fixture).expect("valid reference RGB");
    assert_eq!(rows.len(), 256);
    // Every j/32 selects Matplotlib's 8*j-th row, with the last knot at row 255.
    let colors: Vec<_> = (0..=INTERVALS)
        .map(|index| {
            let row = usize::from((8 * index).min(255));
            rows[row].map(|bits| f64::from_bits(bits) as f32)
        })
        .collect();
    let (knots, inputs) = info_span!("arrange").in_scope(|| {
        let knots: Vec<_> = (0..=INTERVALS)
            .map(|i| f32::from(i) / f32::from(INTERVALS))
            .collect();
        let mut inputs: Vec<_> = (0..=4096_u16).map(|i| f32::from(i) / 4096.0).collect();
        inputs.extend([
            -0.0,
            f32::from_bits(1),
            f32::MIN_POSITIVE.next_down(),
            f32::MIN_POSITIVE,
        ]);
        for &knot in &knots {
            inputs.extend(
                [knot.next_down(), knot, knot.next_up()]
                    .into_iter()
                    .filter(|v| (0.0..=1.0).contains(v)),
            );
        }
        (knots, inputs)
    });
    let observed: Vec<_> = info_span!("act").in_scope(|| {
        inputs
            .iter()
            .map(|&v| {
                map.sample(Normalized::new(v).expect("reference input lies in the unit interval"))
                    .channels()
                    .map(f32::to_bits)
            })
            .collect()
    });
    info_span!("assert").in_scope(|| {
        for (v, actual) in inputs.into_iter().zip(observed) {
            // Linear scan and divide by explicit knot spacing, independently of the production index.
            let rgb = if let Some(i) = knots.iter().position(|&x| x > v) {
                let f = (v - knots[i - 1]) / (knots[i] - knots[i - 1]);
                std::array::from_fn(|c| colors[i - 1][c] + f * (colors[i][c] - colors[i - 1][c]))
            } else {
                colors[colors.len() - 1]
            };
            let [r, g, b]: [f32; 3] = rgb;
            assert_eq!(
                actual,
                [r, g, b, 1.0].map(f32::to_bits),
                "{} at {v:e}",
                std::any::type_name::<M>()
            );
        }
    });
}

#[test]
fn uniform_maps_preserve_every_channel_at_knots_neighbors_and_interiors() {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_span_events(FmtSpan::FULL)
        .finish();
    let _trace = tracing::subscriber::set_default(subscriber);
    check(
        Plasma,
        include_bytes!("fixtures/palette_reference/plasma.json"),
    );
    check(
        Viridis,
        include_bytes!("fixtures/palette_reference/viridis.json"),
    );
    check(
        Inferno,
        include_bytes!("fixtures/palette_reference/inferno.json"),
    );
    check(
        Magma,
        include_bytes!("fixtures/palette_reference/magma.json"),
    );
    check(
        Turbo,
        include_bytes!("fixtures/palette_reference/turbo.json"),
    );
}
