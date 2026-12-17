use aequitas::quantity::Quantity;
use aequitas::unit::LinearUnit;

use super::PlotRange;

/// Three-dimensional display domain with physical aspect-ratio preservation.
///
/// A point with any nonfinite coordinate is missing as a whole. Only complete
/// finite points participate in the domain reduction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScatterDomain {
    ranges: [PlotRange; 3],
    relative_spans: [f64; 3],
}

fn admit_unit<D, U: LinearUnit<D>>() {}

impl ScatterDomain {
    /// Reduce finite points in a single pass without copying the input.
    ///
    /// This is the published constructor. It does not name a unit.
    /// [`Self::from_display_points`] and [`Self::from_quantities`] do.
    ///
    /// Returns `None` when no complete finite point is present.
    #[must_use]
    pub fn from_points(points: &[[f64; 3]]) -> Option<Self> {
        Self::reduce(points.iter().copied())
    }

    /// Reduce display coordinates already expressed in one linear unit.
    ///
    /// `U` is a witness that the three components share a dimension. The
    /// arithmetic is the caller's numbers; it does not convert them. Use
    /// [`Self::from_quantities`] when the points are still quantities.
    ///
    /// Returns `None` when no complete finite point is present.
    #[must_use]
    pub fn from_display_points<D, U>(points: &[[f64; 3]]) -> Option<Self>
    where
        U: LinearUnit<D>,
    {
        admit_unit::<D, U>();
        Self::reduce(points.iter().copied())
    }

    /// Reduce quantity triples that share one dimension, in unit `U`.
    ///
    /// Bounds are `in_unit::<U>()`. Relative spans match
    /// [`Self::from_display_points`] on those converted numbers. A component
    /// of a different dimension does not type-check.
    ///
    /// ```compile_fail,E0308
    /// use aequitas::systems::si::quantities::{Length, Pressure};
    /// use aequitas::systems::si::units::{Meter, Pascal};
    /// use iris::plot::ScatterDomain;
    /// let point = [
    ///     Length::from_unit::<Meter>(1.0),
    ///     Length::from_unit::<Meter>(2.0),
    ///     Pressure::from_unit::<Pascal>(3.0),
    /// ];
    /// let _ = ScatterDomain::from_quantities::<_, Meter>(&[point]);
    /// ```
    #[must_use]
    pub fn from_quantities<D, U>(points: &[[Quantity<f64, D>; 3]]) -> Option<Self>
    where
        U: LinearUnit<D>,
    {
        Self::reduce(
            points
                .iter()
                .copied()
                .map(|point| point.map(|component| component.in_unit::<U>())),
        )
    }

    /// Reduce points from a plot that already required one shared unit.
    ///
    /// Renderers call this after [`super::PlotView::scatter_with_unit`]. The numbers
    /// match [`Self::from_display_points`] for every unit witness.
    #[must_use]
    pub fn from_admitted_points(points: &[[f64; 3]]) -> Option<Self> {
        Self::reduce(points.iter().copied())
    }

    fn reduce(points: impl IntoIterator<Item = [f64; 3]>) -> Option<Self> {
        let mut points = points
            .into_iter()
            .filter(|point| point.iter().all(|value| value.is_finite()));
        let first = points.next()?;
        let (min, max) = points.fold((first, first), |(lo, hi), point| {
            (
                core::array::from_fn(|i| lo[i].min(point[i])),
                core::array::from_fn(|i| hi[i].max(point[i])),
            )
        });
        let ranges = [
            PlotRange::new(min[0], max[0])?,
            PlotRange::new(min[1], max[1])?,
            PlotRange::new(min[2], max[2])?,
        ];
        Some(Self::from_ranges(ranges))
    }

    /// Construct a domain from validated axis ranges.
    ///
    /// Full spans are used when finite, preserving adjacent subnormal points.
    /// If any span overflows, all spans use a common power-of-two scale
    /// before division. The largest nonzero relative span is exactly one.
    #[must_use]
    pub fn from_ranges(ranges: [PlotRange; 3]) -> Self {
        let mut spans = ranges.map(|range| {
            let [lo, hi] = range.bounds();
            hi - lo
        });
        if spans.iter().any(|span| !span.is_finite()) {
            spans = ranges.map(|range| {
                let [lo, hi] = range.bounds();
                hi * 0.5 - lo * 0.5
            });
        }
        let max_span = spans.into_iter().fold(0.0_f64, f64::max);
        let relative_spans = if max_span > 0.0 {
            spans.map(|span| span / max_span)
        } else {
            [0.0; 3]
        };
        Self {
            ranges,
            relative_spans,
        }
    }

    /// Bounds of each display coordinate in original units.
    #[must_use]
    pub fn bounds(self) -> [[f64; 2]; 3] {
        self.ranges.map(PlotRange::bounds)
    }

    /// Per-axis span relative to the largest axis, or zero for a point domain.
    #[must_use]
    pub const fn relative_spans(self) -> [f64; 3] {
        self.relative_spans
    }

    /// Map a finite point into a centered, aspect-preserving display cube.
    ///
    /// Outside points saturate on each axis. Missing points return `None`.
    #[must_use]
    pub fn position(self, point: [f64; 3]) -> Option<[f64; 3]> {
        let [x, y, z] = point;
        Some([
            (self.ranges[0].normalize(x)? - 0.5) * self.relative_spans[0],
            (self.ranges[1].normalize(y)? - 0.5) * self.relative_spans[1],
            (self.ranges[2].normalize(z)? - 0.5) * self.relative_spans[2],
        ])
    }
}
