//! Compatibility facade over Iris's shared plot view.

use crate::PlotError;
use iris::{
    plot::{
        AbscissaLabel, ColorScale, HorizontalAxis, MarkerStyle, OrdinateLabel, PlotView, ScatterX,
        ScatterY, ScatterZ, VerticalAxis,
    },
    view::{ScalarFieldView, SeriesView},
};

/// Compatibility facade for the existing HTML plot constructors.
///
/// All data validation and borrowed storage belong to Iris's [`PlotView`].
#[derive(Debug)]
pub struct Plot<'a>(PlotView<'a>);

impl<'a> Plot<'a> {
    /// Borrow paired line series whose display numbers are in the named units.
    #[must_use]
    pub const fn lines<Ux, Uy>(
        title: &'a str,
        abscissa: AbscissaLabel<'a, Ux>,
        ordinate: OrdinateLabel<'a, Uy>,
        series: &'a [SeriesView<'a, f64, f64>],
    ) -> Self {
        Self(PlotView::lines(title, abscissa, ordinate, series))
    }

    /// Borrow a row-major field with shape [vertical samples, horizontal samples].
    ///
    /// # Errors
    /// Returns an error when the field extents differ from the axes.
    pub fn heatmap(
        title: &'a str,
        horizontal: HorizontalAxis<'a>,
        vertical: VerticalAxis<'a>,
        field: ScalarFieldView<'a, f64, 2>,
        scale: ColorScale<'a>,
    ) -> Result<Self, PlotError> {
        PlotView::heatmap(title, horizontal, vertical, field, scale)
            .map(Self)
            .map_err(PlotError::from)
    }

    /// Borrow three-dimensional points that share one aequitas dimension.
    ///
    /// # Errors
    /// Returns an error for a zero marker radius or mismatched scalar data.
    pub fn scatter<U>(
        title: &'a str,
        x: ScatterX<'a, U>,
        y: ScatterY<'a, U>,
        z: ScatterZ<'a, U>,
        points: &'a [[f64; 3]],
        style: MarkerStyle<'a>,
    ) -> Result<Self, PlotError> {
        PlotView::scatter(title, x, y, z, points, style)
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
