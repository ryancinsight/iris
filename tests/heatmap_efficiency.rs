//! Work-count regression for the shared scientific heatmap producer.

use aequitas::systems::si::{dimensions::Dimensionless, units::One};
use core::cell::Cell;
use iris::{
    color::{ColorMap, Normalized, Rgba, map::Grayscale},
    plot::{Heatmap, HorizontalAxis, PlotRange, PlotViewport, VerticalAxis},
    view::ScalarFieldView,
};

#[derive(Clone, Copy)]
struct CountingMap<'a>(&'a Cell<usize>);

impl ColorMap for CountingMap<'_> {
    fn sample(self, value: Normalized) -> Rgba {
        self.0.set(self.0.get() + 1);
        Grayscale.sample(value)
    }
}

#[test]
fn repeated_rows_and_columns_do_not_repeat_palette_evaluations() {
    let values = [0.0, 0.25, 0.5, 0.75, 1.0, f64::NAN];
    let field = ScalarFieldView::new(&values, [2, 3]).expect("field");
    let heatmap = Heatmap::new(
        HorizontalAxis::new::<Dimensionless, One>("x", &[1.0, 3.0, 9.0]).expect("x"),
        VerticalAxis::new::<Dimensionless, One>("y", &[1.0, 3.0]).expect("y"),
        field,
        PlotRange::unit(),
    )
    .expect("heatmap");
    let mut frame = [0; 96];
    let mut scratch = [None; 6];
    let calls = Cell::new(0);
    heatmap
        .render_rgba8(
            CountingMap(&calls),
            PlotViewport::identity(),
            [6, 4],
            &mut frame,
            &mut scratch,
        )
        .expect("target");
    assert_eq!(calls.get(), 5, "five visible finite source cells");
    let mut reference = [0; 96];
    heatmap
        .render_rgba8(
            Grayscale,
            PlotViewport::identity(),
            [6, 4],
            &mut reference,
            &mut scratch,
        )
        .expect("target");
    assert_eq!(frame, reference);
}
