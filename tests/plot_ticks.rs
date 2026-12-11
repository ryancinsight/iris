//! Analytic tick and extrapolation fixtures.

use iris::plot::{PlotDimension, PlotRange, PlotViewport, plot_ticks};

fn equal(actual: Option<f64>, expected: f64) {
    assert_eq!(actual.map(f64::to_bits), Some(expected.to_bits()));
}

#[test]
fn ticks_invert_the_view_and_retain_out_of_domain_labels() {
    let range = PlotRange::new(10.0, 30.0).expect("range");
    let view = PlotViewport::new([0.25, -0.5], 2.0).expect("view");
    for (dimension, expected) in [
        (PlotDimension::Horizontal, [15.0, 17.5, 20.0, 22.5, 25.0]),
        (PlotDimension::Vertical, [0.0, 2.5, 5.0, 7.5, 10.0]),
    ] {
        let ticks = plot_ticks(range, view, dimension, 5).expect("ticks");
        assert_eq!(ticks.len(), 5);
        for ((tick, position), value) in ticks
            .zip([0.0_f64, 0.25, 0.5, 0.75, 1.0])
            .zip(expected)
        {
            assert_eq!(tick.position.to_bits(), position.to_bits());
            equal(tick.value, value);
        }
    }
}

#[test]
fn extrapolation_retains_finite_values_after_intermediate_overflow() {
    let q = f64::from_bits(2045_u64 << 52); // 2^1022
    let positive = PlotRange::new(q, 2.0 * q).expect("positive");
    let negative = PlotRange::new(-2.0 * q, -q).expect("negative");
    equal(positive.coordinate_at(-4.0), -3.0 * q);
    equal(negative.coordinate_at(5.0), 3.0 * q);
    let wide = PlotRange::new(-2.0 * q, 2.0 * q).expect("wide");
    equal(wide.coordinate_at(-0.25), -3.0 * q);
    equal(wide.coordinate_at(1.25), 3.0 * q);
    assert!(wide.coordinate_at(2.0).is_none());
    assert!(wide.coordinate_at(f64::NAN).is_none());
    assert!(wide.coordinate_at(f64::INFINITY).is_none());
}

#[test]
fn subnormal_extrapolation_preserves_representable_spacing() {
    let range = PlotRange::new(f64::from_bits(2), f64::from_bits(6)).expect("tiny");
    equal(range.coordinate_at(-0.5), 0.0);
    equal(range.coordinate_at(1.5), f64::from_bits(8));
}

#[test]
fn unrepresentable_labels_do_not_remove_tick_positions() {
    let range = PlotRange::new(-f64::MAX, f64::MAX).expect("wide range");
    let view = PlotViewport::new([-0.5, 0.0], 1.0).expect("view");
    let mut ticks = plot_ticks(range, view, PlotDimension::Horizontal, 3).expect("ticks");
    assert!(ticks.next().expect("first tick").value.is_none());
    equal(ticks.next().expect("middle tick").value, -f64::MAX);
    equal(ticks.next().expect("last tick").value, 0.0);
    assert!(ticks.next().is_none());
    for count in [0, 1] {
        assert!(plot_ticks(range, view, PlotDimension::Horizontal, count).is_none());
    }
}
