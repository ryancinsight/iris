//! Analytic scientific heatmap frame and cursor fixtures.

use aequitas::systems::si::{dimensions::Dimensionless, units::One};
use iris::{
    color::map::{Grayscale, Viridis},
    plot::{Heatmap, HeatmapSample, HorizontalAxis, PlotRange, PlotViewport, VerticalAxis},
    view::ScalarFieldView,
};

fn horizontal(centers: &[f64]) -> HorizontalAxis<'_> {
    HorizontalAxis::new::<Dimensionless, One>("x", centers).expect("x")
}

fn vertical(centers: &[f64]) -> VerticalAxis<'_> {
    VerticalAxis::new::<Dimensionless, One>("y", centers).expect("y")
}

fn fixture(values: &[f64; 6]) -> Heatmap<'_> {
    Heatmap::new(
        horizontal(&[1.0, 3.0, 9.0]),
        vertical(&[1.0, 3.0]),
        ScalarFieldView::new(values, [2, 3]).expect("field"),
        PlotRange::unit(),
    )
    .expect("heatmap")
}

#[test]
fn irregular_axes_render_top_down_with_missing_cells_and_exact_colors() {
    let values = [0.0, 0.25, 0.5, 0.75, 1.0, f64::NAN];
    let heatmap = fixture(&values);
    let mut frame = [17_u8; 96];
    let mut columns = [None; 6];
    assert!(
        heatmap
            .render_rgba8(
                Grayscale,
                PlotViewport::identity(),
                [6, 4],
                &mut frame,
                &mut columns,
            )
            .is_some()
    );
    assert_eq!(
        columns,
        [Some(0), Some(1), Some(1), Some(2), Some(2), Some(2)]
    );
    let gray = |v| [v, v, v, 255];
    let upper = [gray(191), gray(255), gray(255), [0; 4], [0; 4], [0; 4]];
    let lower = [gray(0), gray(64), gray(64), gray(128), gray(128), gray(128)];
    for (actual, expected) in frame.chunks_exact(24).zip([upper, upper, lower, lower]) {
        assert_eq!(actual, expected.as_flattened());
    }
    assert_eq!(
        heatmap.sample(PlotViewport::identity(), [0.75, 0.75]),
        Some(HeatmapSample {
            row: 1,
            column: 2,
            value: None,
        })
    );
    assert_eq!(
        heatmap.sample(PlotViewport::identity(), [0.25, 0.25]),
        Some(HeatmapSample {
            row: 0,
            column: 1,
            value: Some(0.25),
        })
    );
}

#[test]
fn zoom_and_pan_preserve_source_selection_and_fixed_color_range() {
    let values = [0.0, 0.25, 0.5, 0.75, 1.0, f64::NAN];
    let heatmap = fixture(&values);
    let view = PlotViewport::new([0.25, 0.25], 2.0).expect("zoom");
    let mut frame = [0_u8; 16];
    let mut columns = [None; 2];
    assert!(
        heatmap
            .render_rgba8(Grayscale, view, [2, 2], &mut frame, &mut columns)
            .is_some()
    );
    assert_eq!(columns, [Some(1), Some(2)]);
    assert_eq!(
        frame,
        [
            255, 255, 255, 255, 0, 0, 0, 0, 64, 64, 64, 255, 128, 128, 128, 255
        ]
    );
    let view = PlotViewport::new([-0.5, 0.0], 1.0).expect("pan");
    assert!(
        heatmap
            .render_rgba8(Grayscale, view, [2, 2], &mut frame, &mut columns)
            .is_some()
    );
    assert_eq!(columns, [None, Some(1)]);
    assert_eq!(
        frame,
        [0, 0, 0, 0, 255, 255, 255, 255, 0, 0, 0, 0, 64, 64, 64, 255]
    );
    assert!(heatmap.sample(view, [0.25, 0.5]).is_none());
    assert!(heatmap.sample(view, [1.1, 0.5]).is_none());
}

#[test]
fn corrected_viridis_reference_midpoint_survives_the_frame_boundary() {
    let field = ScalarFieldView::new(&[0.5], [1, 1]).expect("field");
    let heatmap = Heatmap::new(
        horizontal(&[0.0]),
        vertical(&[0.0]),
        field,
        PlotRange::unit(),
    )
    .expect("heatmap");
    let mut frame = [0; 4];
    assert!(
        heatmap
            .render_rgba8(
                Viridis,
                PlotViewport::identity(),
                [1, 1],
                &mut frame,
                &mut [None],
            )
            .is_some()
    );
    assert_eq!(frame, [33, 145, 140, 255]);
}

#[test]
fn invalid_frame_shape_does_not_modify_caller_storage() {
    let values = [0.0; 6];
    let heatmap = fixture(&values);
    let mut frame = [17; 16];
    let mut columns = [Some(9); 2];
    for size in [[0, 0], [3, 1], [u32::MAX, u32::MAX]] {
        assert!(
            heatmap
                .render_rgba8(
                    Grayscale,
                    PlotViewport::identity(),
                    size,
                    &mut frame,
                    &mut columns,
                )
                .is_none()
        );
    }
    assert!(
        heatmap
            .render_rgba8(
                Grayscale,
                PlotViewport::identity(),
                [2, 2],
                &mut frame,
                &mut [],
            )
            .is_none()
    );
    assert_eq!(frame, [17; 16]);
    assert_eq!(columns, [Some(9); 2]);
    let field = ScalarFieldView::new(&values, [2, 3]).expect("field");
    assert!(
        Heatmap::new(
            horizontal(&[0.0]),
            vertical(&[0.0]),
            field,
            PlotRange::unit()
        )
        .is_none()
    );
}

#[test]
fn center_cursor_and_frame_agree_with_adjacent_cell_identity() {
    let centers = [0.0, 1.0, 1.0_f64.next_up(), 2.0];
    let field = ScalarFieldView::new(&[0.0, 0.25, 0.75, 1.0], [1, 4]).expect("field");
    let heatmap = Heatmap::new(
        horizontal(&centers),
        vertical(&[0.0]),
        field,
        PlotRange::unit(),
    )
    .expect("heatmap");
    let view = PlotViewport::identity();
    // Outer x bounds [-0.5, 2.5] map the exact representable center 1 to t=0.5.
    assert_eq!(
        heatmap.sample(view, [0.5, 0.5]),
        Some(HeatmapSample {
            row: 0,
            column: 1,
            value: Some(0.25),
        })
    );
    let mut frame = [0; 4];
    let mut columns = [None];
    assert!(
        heatmap
            .render_rgba8(Grayscale, view, [1, 1], &mut frame, &mut columns)
            .is_some()
    );
    assert_eq!(columns, [Some(1)]);
    assert_eq!(frame, [64, 64, 64, 255]);
}
