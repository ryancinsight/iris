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
    let axis = PlotAxis::new(&collapsed).expect("representable separated subnormal cells");
    assert_eq!(
        axis.edges().map(f64::to_bits).collect::<Vec<_>>(),
        [0, 2, 3, 4]
    );
    for (index, &center) in collapsed.iter().enumerate() {
        assert_eq!(axis.locate(center), Some(index));
    }
    assert!(PlotAxis::new(&[0.0, f64::MAX.next_down(), f64::MAX]).is_none());
    assert!(PlotAxis::new(&[]).is_none());
    assert!(PlotAxis::new(&[1.0, 1.0]).is_none());
    assert!(PlotAxis::new(&[2.0, 1.0]).is_none());
    assert!(PlotAxis::new(&[0.0, f64::NAN]).is_none());
}

#[test]
fn adjacent_center_rounding_preserves_cell_identity() {
    let next = 1.0_f64.next_up();
    for centers in [
        &[0.0, 1.0, next, 2.0][..],
        &[1.0, next, 2.0],
        &[0.0, 1.0, next],
        &[-2.0, -1.0, (-1.0_f64).next_up(), 0.0],
        &[-1.0, -0.0, f64::from_bits(1), 1.0],
        &[-f64::MAX, (-f64::MAX).next_up(), 0.0],
    ] {
        let axis = PlotAxis::new(centers).expect("positive-width adjacent centers");
        for (index, &center) in centers.iter().enumerate() {
            assert_eq!(axis.locate(center), Some(index), "{centers:?}");
        }
        for (index, edge) in axis.edges().enumerate() {
            assert_eq!(axis.edge(index).map(f64::to_bits), Some(edge.to_bits()));
            if index > 0 {
                assert!(axis.edge(index - 1).expect("previous edge") < edge);
            }
        }
    }

    let centers = [0.0, 1.0, next, 2.0];
    let axis = PlotAxis::new(&centers).expect("axis");
    assert_eq!(
        axis.edges().map(f64::to_bits).collect::<Vec<_>>(),
        [-0.5, 0.5, next, 1.5, 2.5].map(f64::to_bits)
    );
    assert_eq!(axis.locate(next), Some(2));
}

#[test]
fn accepted_axes_retain_centers_across_binary64_boundaries() {
    let mut values = Vec::new();
    for value in [
        -f64::MAX,
        -f64::MAX / 2.0,
        -1.0e100,
        -2.0,
        -1.0,
        -f64::MIN_POSITIVE,
        -0.0,
        0.0,
        f64::MIN_POSITIVE,
        1.0,
        2.0,
        1.0e100,
        f64::MAX / 2.0,
        f64::MAX,
    ] {
        values.extend([value.next_down(), value, value.next_up()]);
    }
    // Infinities and duplicate centers may not enter the admitted axis.
    values.retain(|value| value.is_finite());
    values.sort_by(f64::total_cmp);
    values.dedup_by(|a, b| f64::partial_cmp(a, b) == Some(core::cmp::Ordering::Equal));
    let mut check_count = 0;
    for (i, &a) in values.iter().enumerate() {
        for (j, &b) in values.iter().enumerate().skip(i + 1) {
            for &c in values.iter().skip(j + 1) {
                let centers = [a, b, c];
                let Some(axis) = PlotAxis::new(&centers) else {
                    continue;
                };
                for (index, center) in centers.into_iter().enumerate() {
                    assert_eq!(axis.locate(center), Some(index), "{centers:?}");
                }
                let edges = [
                    axis.edge(0).expect("left"),
                    axis.edge(1).expect("interior"),
                    axis.edge(2).expect("interior"),
                    axis.edge(3).expect("right"),
                ];
                assert!(edges.windows(2).all(|pair| pair[0] < pair[1]));
                assert!(axis.edges().map(f64::to_bits).eq(edges.map(f64::to_bits)));
                // Independently scan the canonical half-open intervals. Probe
                // both sides of each edge and center, plus between the cells.
                let probes = centers.into_iter().chain(edges).chain([
                    a.midpoint(b),
                    b.midpoint(c),
                    edges[0].midpoint(edges[3]),
                ]);
                for value in probes {
                    for coordinate in [value.next_down(), value, value.next_up()] {
                        let expected = if (edges[0]..=edges[3]).contains(&coordinate) {
                            Some(
                                edges[1..3]
                                    .iter()
                                    .filter(|&&edge| coordinate >= edge)
                                    .count(),
                            )
                        } else {
                            None
                        };
                        assert_eq!(
                            axis.locate(coordinate),
                            expected,
                            "{centers:?}: {coordinate}"
                        );
                    }
                }
                check_count += 1;
            }
        }
    }
    assert!(check_count > 5_000);
}
