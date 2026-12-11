use crate::PlotError;
use iris::{
    plot::PlotView,
    view::{ScalarFieldView, SeriesView},
};

pub use iris::plot::{ColorScale, MarkerStyle};

mod encoding;
pub(crate) use encoding::PlotPayload;

/// Compatibility facade for the existing HTML plot constructors.
///
/// All data validation and borrowed storage belong to Iris's [`PlotView`].
#[derive(Debug)]
pub struct Plot<'a>(PlotView<'a>);

impl<'a> Plot<'a> {
    /// Borrow paired line series with horizontal and vertical axis labels.
    #[must_use]
    pub const fn lines(
        title: &'a str,
        labels: [&'a str; 2],
        series: &'a [SeriesView<'a, f64, f64>],
    ) -> Self {
        Self(PlotView::lines(title, labels, series))
    }

    /// Borrow a row-major field with shape [vertical samples, horizontal samples].
    ///
    /// # Errors
    /// Returns an error for malformed axes or a field with different extents.
    pub fn heatmap(
        title: &'a str,
        labels: [&'a str; 2],
        x: &'a [f64],
        y: &'a [f64],
        field: ScalarFieldView<'a, f64, 2>,
        scale: ColorScale<'a>,
    ) -> Result<Self, PlotError> {
        PlotView::heatmap(title, labels, x, y, field, scale)
            .map(Self)
            .map_err(PlotError::from)
    }

    /// Borrow three-dimensional points with optional scalar coloring.
    ///
    /// # Errors
    /// Returns an error for a zero marker radius or mismatched scalar data.
    pub fn scatter(
        title: &'a str,
        labels: [&'a str; 3],
        points: &'a [[f64; 3]],
        style: MarkerStyle<'a>,
    ) -> Result<Self, PlotError> {
        PlotView::scatter(title, labels, points, style)
            .map(Self)
            .map_err(PlotError::from)
    }

    /// Borrow the common plot model for another renderer.
    #[must_use]
    pub const fn view(&self) -> &PlotView<'a> {
        &self.0
    }
}

impl<'a> From<PlotView<'a>> for Plot<'a> {
    fn from(view: PlotView<'a>) -> Self {
        Self(view)
    }
}
