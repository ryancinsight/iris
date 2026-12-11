//! Analytic fixtures for normalized plot/viewport transforms.

use iris::plot::PlotViewport;

fn equal(actual: Option<[f64; 2]>, expected: [f64; 2]) {
    assert_eq!(
        actual.map(|point| point.map(f64::to_bits)),
        Some(expected.map(f64::to_bits))
    );
}

#[test]
fn forward_inverse_and_offscreen_coordinates_are_consistent() {
    let view = PlotViewport::new([0.25, -0.5], 2.0).expect("valid view");
    for (plot, screen) in [
        ([0.25, -0.5], [0.0, 0.0]),
        ([0.75, 0.0], [1.0, 1.0]),
        ([0.5, -0.25], [0.5, 0.5]),
        ([-0.25, 0.5], [-1.0, 2.0]),
    ] {
        equal(view.to_viewport(plot), screen);
        equal(view.to_plot(screen), plot);
    }
}

#[test]
fn zoom_preserves_the_anchor_and_pan_is_in_viewport_units() {
    let identity = PlotViewport::identity();
    let anchor = [0.25, 0.75];
    let zoomed = identity.zoomed_at(anchor, 2.0).expect("valid zoom");
    equal(zoomed.to_plot(anchor), anchor);
    equal(zoomed.to_viewport(anchor), anchor);
    assert_eq!(
        zoomed.origin().map(f64::to_bits),
        [0.125_f64, 0.375].map(f64::to_bits)
    );
    let panned = zoomed.panned([0.25, -0.5]).expect("valid pan");
    equal(panned.to_viewport(anchor), [0.5, 0.25]);
    let restored = panned.panned([-0.25, 0.5]).expect("inverse pan");
    assert_eq!(restored, zoomed);
    assert_eq!(
        zoomed.zoomed_at(anchor, 1.0),
        Some(PlotViewport::identity())
    );
}

#[test]
fn zoom_limits_are_applied_without_anchor_drift_on_repeated_requests() {
    let view = PlotViewport::identity();
    let anchor = [0.5, 0.5];
    let low = view.zoomed_at(anchor, 0.001).expect("bounded zoom");
    let high = view.zoomed_at(anchor, 1000.0).expect("bounded zoom");
    assert_eq!(low.zoom().to_bits(), PlotViewport::MIN_ZOOM.to_bits());
    assert_eq!(high.zoom().to_bits(), PlotViewport::MAX_ZOOM.to_bits());
    for candidate in [low, high] {
        let mapped = candidate.to_plot(anchor).expect("finite anchor");
        for (value, reference) in mapped.into_iter().zip(anchor) {
            assert!((value - reference).abs() <= 2.0 * f64::EPSILON);
        }
        assert_eq!(
            candidate.zoomed_at(anchor, candidate.zoom()),
            Some(candidate)
        );
    }
}

#[test]
fn invalid_and_collapsed_views_are_rejected() {
    let identity = PlotViewport::identity();
    for zoom in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(PlotViewport::new([0.0; 2], zoom).is_none());
        assert!(identity.zoomed_at([0.5; 2], zoom).is_none());
    }
    assert!(PlotViewport::new([f64::MAX, 0.0], 1.0).is_none());
    assert!(PlotViewport::new([f64::NAN, 0.0], 1.0).is_none());
    assert!(identity.panned([f64::MAX, 0.0]).is_none());
    assert!(identity.panned([0.0, f64::NAN]).is_none());
    assert!(identity.zoomed_at([-0.01, 0.5], 2.0).is_none());
    assert!(identity.to_plot([f64::INFINITY, 0.0]).is_none());
    assert!(identity.to_viewport([f64::NAN, 0.0]).is_none());
    assert_eq!(identity, PlotViewport::default());
}
