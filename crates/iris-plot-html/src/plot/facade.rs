//! Compatibility facade over Iris's shared plot view.

use crate::PlotError;
use iris::{
    plot::{
        AbscissaLabel, ColorLegend, ColorScale, HorizontalAxis, MarkerStyle, OrdinateLabel,
        PlotView, ScatterX, ScatterY, ScatterZ, VerticalAxis,
    },
    view::{ScalarFieldView, SeriesView},
};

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

    /// Borrow paired line series whose display numbers are in the named units.
    #[must_use]
    pub const fn lines_with_units<Ux, Uy>(
        title: &'a str,
        abscissa: AbscissaLabel<'a, Ux>,
        ordinate: OrdinateLabel<'a, Uy>,
        series: &'a [SeriesView<'a, f64, f64>],
    ) -> Self {
        Self(PlotView::lines_with_units(
            title, abscissa, ordinate, series,
        ))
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

    /// Borrow a row-major field with shape [vertical samples, horizontal samples].
    ///
    /// # Errors
    /// Returns an error when the field extents differ from the axes.
    pub fn heatmap_with_axes<L>(
        title: &'a str,
        horizontal: HorizontalAxis<'a>,
        vertical: VerticalAxis<'a>,
        field: ScalarFieldView<'a, f64, 2>,
        scale: L,
    ) -> Result<Self, PlotError>
    where
        L: ColorLegend<'a>,
    {
        PlotView::heatmap_with_axes(title, horizontal, vertical, field, scale)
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

    /// Borrow three-dimensional points that share one aequitas dimension.
    ///
    /// # Errors
    /// Returns an error for a zero marker radius or mismatched scalar data.
    pub fn scatter_with_unit<U>(
        title: &'a str,
        x: ScatterX<'a, U>,
        y: ScatterY<'a, U>,
        z: ScatterZ<'a, U>,
        points: &'a [[f64; 3]],
        style: MarkerStyle<'a>,
    ) -> Result<Self, PlotError> {
        PlotView::scatter_with_unit(title, x, y, z, points, style)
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
