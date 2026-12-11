//! Shared scientific view admission and borrowed-storage regressions.

use core::ptr;
use iris::{
    color::{NamedColorMap, Rgba},
    plot::{ColorScale, MarkerStyle, PlotDataError, PlotKind, PlotView},
    view::{ScalarFieldView, SeriesView},
};

const SCALE: ColorScale<'_> = ColorScale {
    label: "Pressure (Pa)",
    map: NamedColorMap::Viridis,
};

#[test]
fn line_view_preserves_original_pairs_and_labels() {
    let x = [0.0, 1.0];
    let y = [f64::NAN, -0.0];
    let series = [SeriesView::new("pressure", &x, &y).expect("series")];
    let view = PlotView::lines("time history", ["Time (s)", "Pressure (Pa)"], &series);
    assert_eq!(view.title(), "time history");
    let PlotKind::Lines {
        labels,
        series: admitted,
    } = view.kind()
    else {
        panic!("expected lines");
    };
    assert_eq!(labels, ["Time (s)", "Pressure (Pa)"]);
    assert!(ptr::eq(admitted, series.as_slice()));
    assert!(ptr::eq(admitted[0].coordinates(), x.as_slice()));
    assert!(ptr::eq(admitted[0].samples(), y.as_slice()));
    assert_eq!(admitted[0].samples()[1].to_bits(), (-0.0_f64).to_bits());
    assert!(admitted[0].samples()[0].is_nan());
}

#[test]
fn heatmap_view_preserves_axis_and_field_storage() {
    let x = [1.0, 3.0, 9.0];
    let y = [1.0, 3.0];
    let values = [0.0, 0.25, 0.5, 0.75, 1.0, f64::NAN];
    let field = ScalarFieldView::new(&values, [2, 3]).expect("field");
    let view = PlotView::heatmap("slice", ["X", "Y"], &x, &y, field, SCALE).expect("view");
    let PlotKind::Heatmap {
        x: ax,
        y: ay,
        field: source,
        scale,
        ..
    } = view.kind()
    else {
        panic!("expected heatmap");
    };
    assert!(ptr::eq(ax.centers(), x.as_slice()));
    assert!(ptr::eq(ay.centers(), y.as_slice()));
    assert!(ptr::eq(source.as_slice(), values.as_slice()));
    assert_eq!(source.extents(), &[2, 3]);
    assert_eq!(scale.label, "Pressure (Pa)");
    assert!(matches!(
        PlotView::heatmap("bad", ["X", "Y"], &y, &x, field, SCALE),
        Err(PlotDataError::ShapeMismatch)
    ));
    assert!(matches!(
        PlotView::heatmap("bad", ["X", "Y"], &[1.0, 1.0, 3.0], &y, field, SCALE),
        Err(PlotDataError::InvalidAxis)
    ));
}

#[test]
fn scatter_view_preserves_points_and_scalars_and_rejects_invalid_markers() {
    let points = [[0.0; 3], [1.0, 2.0, 3.0]];
    let values = [1.0, f64::NAN];
    let style = MarkerStyle::Scaled {
        values: &values,
        scale: SCALE,
        radius: 4,
    };
    let view = PlotView::scatter("points", ["X", "Y", "Z"], &points, style).expect("view");
    let PlotKind::Scatter {
        points: source,
        style,
        ..
    } = view.kind()
    else {
        panic!("expected scatter");
    };
    let MarkerStyle::Scaled {
        values: scalar,
        radius,
        ..
    } = style
    else {
        panic!("expected scaled markers");
    };
    assert!(ptr::eq(source, points.as_slice()));
    assert!(ptr::eq(scalar, values.as_slice()));
    assert_eq!(radius, 4);
    assert!(matches!(
        PlotView::scatter("bad", ["X", "Y", "Z"], &points[..1], style),
        Err(PlotDataError::InvalidMarkers)
    ));
    let invalid = MarkerStyle::Solid {
        color: Rgba::new([1.0; 4]).expect("white"),
        radius: 0,
    };
    assert!(matches!(
        PlotView::scatter("bad", ["X", "Y", "Z"], &points, invalid),
        Err(PlotDataError::InvalidMarkers)
    ));
}
