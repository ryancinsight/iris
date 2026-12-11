//! Analytic geometry fixtures for irregular display cells.

use iris::plot::PlotAxis;

#[test]
fn irregular_cells_have_reflected_boundaries_and_half_open_interiors() {
    let axis = PlotAxis::new(&[1.0, 3.0, 9.0]).expect("valid centers");
    let expected = [0.0_f64, 2.0, 6.0, 12.0];
    assert_eq!(
        axis.edges().map(f64::to_bits).collect::<Vec<_>>(),
        expected.map(f64::to_bits)
    );
    for (coordinate, cell) in [
        (-1.0, None),
        (0.0, Some(0)),
        (2.0_f64.next_down(), Some(0)),
        (2.0, Some(1)),
        (6.0, Some(2)),
        (12.0, Some(2)),
        (12.0_f64.next_up(), None),
        (f64::NAN, None),
        (f64::INFINITY, None),
    ] {
        assert_eq!(axis.locate(coordinate), cell);
    }
    assert!(axis.edge(4).is_none());
}

#[test]
fn singleton_and_overflowing_axes_are_finite() {
    let axis = PlotAxis::new(&[10.0]).expect("singleton");
    assert_eq!(
        axis.bounds().map(f64::to_bits),
        [9.5_f64, 10.5].map(f64::to_bits)
    );
    assert_eq!(axis.locate(10.5), Some(0));
    let axis = PlotAxis::new(&[-f64::MAX, f64::MAX]).expect("extreme axis");
    assert_eq!(
        axis.edges().map(f64::to_bits).collect::<Vec<_>>(),
        [-f64::MAX, 0.0, f64::MAX].map(f64::to_bits)
    );
    assert_eq!(axis.locate(0.0), Some(1));
}

#[test]
fn subnormal_edges_and_collapsed_midpoints_are_not_silently_corrupted() {
    let centers = [f64::from_bits(2), f64::from_bits(6)];
    let axis = PlotAxis::new(&centers).expect("representable subnormal axis");
    assert_eq!(
        axis.edges().map(f64::to_bits).collect::<Vec<_>>(),
        [0, 4, 8]
    );
    let collapsed = [f64::from_bits(1), f64::from_bits(2), f64::from_bits(3)];
    assert!(PlotAxis::new(&collapsed).is_none());
    assert!(PlotAxis::new(&[]).is_none());
    assert!(PlotAxis::new(&[1.0, 1.0]).is_none());
    assert!(PlotAxis::new(&[2.0, 1.0]).is_none());
    assert!(PlotAxis::new(&[0.0, f64::NAN]).is_none());
}
