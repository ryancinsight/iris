use aequitas::unit::LinearUnit;

use super::PlotRange;

/// Display axis that stores as [`PlotAxis`].
pub trait IntoPlotAxis<'a> {
    /// The validated centers and boundaries.
    fn into_plot_axis(self) -> PlotAxis<'a>;
}

impl<'a> IntoPlotAxis<'a> for PlotAxis<'a> {
    fn into_plot_axis(self) -> PlotAxis<'a> {
        self
    }
}

impl<'a> IntoPlotAxis<'a> for HorizontalAxis<'a> {
    fn into_plot_axis(self) -> PlotAxis<'a> {
        self.axis()
    }
}

impl<'a> IntoPlotAxis<'a> for VerticalAxis<'a> {
    fn into_plot_axis(self) -> PlotAxis<'a> {
        self.axis()
    }
}

/// A validated, borrowed axis of strictly increasing finite cell centers.
///
/// Display cell boundaries are inferred from adjacent center midpoints.
/// An interior midpoint rounded onto its lower center advances one
/// representable step, so each accepted center belongs to its own cell.
/// Outer boundaries reflect the nearest rounded midpoint, saturating at the
/// largest finite coordinate. Singleton axes use the constant display-range
/// policy. Coincident boundaries are rejected rather than drawing a zero-width
/// cell. These are display coordinates, not physical acquisition or
/// simulation grid geometry.
#[derive(Debug, Clone, Copy)]
pub struct PlotAxis<'a> {
    centers: &'a [f64],
    bounds: [f64; 2],
}

impl<'a> PlotAxis<'a> {
    /// Validate centers and all inferred boundaries without allocating.
    ///
    /// Returns `None` for an empty, nonfinite, nonincreasing or unrepresentable
    /// axis. The input centers remain borrowed.
    #[must_use]
    pub fn new(centers: &'a [f64]) -> Option<Self> {
        let first = *centers.first()?;
        let last = *centers.last()?;
        if centers.iter().any(|v| !v.is_finite())
            || centers.windows(2).any(|pair| pair[0] >= pair[1])
        {
            return None;
        }
        let bounds = if centers.len() == 1 {
            PlotRange::new(first, first)?.expanded().bounds()
        } else {
            let left = first.midpoint(centers[1]);
            let right = centers[centers.len() - 2].midpoint(last);
            [
                (first - (left - first)).max(-f64::MAX),
                (last + (last - right)).min(f64::MAX),
            ]
        };
        let axis = Self { centers, bounds };
        let mut previous = bounds[0];
        for edge in axis.edges().skip(1) {
            if edge <= previous {
                return None;
            }
            previous = edge;
        }
        Some(axis)
    }

    /// Borrow the original display coordinates.
    #[must_use]
    pub const fn centers(self) -> &'a [f64] {
        self.centers
    }

    /// Outer display cell boundaries.
    #[must_use]
    pub const fn bounds(self) -> [f64; 2] {
        self.bounds
    }

    /// Get a boundary by index, including both outer boundaries.
    #[must_use]
    pub fn edge(self, index: usize) -> Option<f64> {
        if index == 0 {
            Some(self.bounds[0])
        } else if index == self.centers.len() {
            Some(self.bounds[1])
        } else {
            let previous = *self.centers.get(index - 1)?;
            let next = *self.centers.get(index)?;
            Some(interior_edge(previous, next))
        }
    }

    /// Stream all boundaries without allocating.
    pub fn edges(self) -> impl Iterator<Item = f64> + 'a {
        core::iter::once(self.bounds[0])
            .chain(
                self.centers
                    .windows(2)
                    .map(|pair| interior_edge(pair[0], pair[1])),
            )
            .chain(core::iter::once(self.bounds[1]))
    }

    /// Locate a coordinate with interior boundaries assigned to the cell above.
    ///
    /// The final outer boundary belongs to the final cell. Nonfinite and
    /// outside coordinates return `None`. Search uses logarithmic work and
    /// does not allocate an auxiliary edge array.
    #[must_use]
    #[inline]
    pub fn locate(self, coordinate: f64) -> Option<usize> {
        if !(self.bounds[0]..=self.bounds[1]).contains(&coordinate) {
            return None;
        }
        let mut lower = 0;
        let mut upper = self.centers.len();
        while upper - lower > 1 {
            let middle = usize::midpoint(lower, upper);
            let midpoint = self.centers[middle - 1].midpoint(self.centers[middle]);
            if coordinate >= midpoint {
                lower = middle;
            } else {
                upper = middle;
            }
        }
        // Rounded midpoints are nondecreasing. An adjusted boundary moves
        // one representable step, so only its exact lower-center coordinate
        // can cross the raw boundary incorrectly. Correct once after search.
        if lower > 0 && coordinate <= self.centers[lower - 1] {
            lower -= 1;
        }
        Some(lower)
    }
}

// Interior boundaries belong to the cell above; rounding onto the lower
// center would assign that center to the wrong cell.
fn interior_edge(lower: f64, upper: f64) -> f64 {
    let midpoint = lower.midpoint(upper);
    if midpoint <= lower {
        lower.next_up()
    } else {
        midpoint
    }
}

/// Validated horizontal display axis and the aequitas unit of its centers.
///
/// Centers are already expressed in `U`. The renderer keeps the borrowed
/// `f64` slice; `U::SYMBOL` is recorded at construction and is not a free string.
/// Distinct from [`VerticalAxis`], so the two axes cannot be swapped.
#[derive(Debug, Clone, Copy)]
pub struct HorizontalAxis<'a> {
    label: &'a str,
    symbol: &'static str,
    axis: PlotAxis<'a>,
}

impl<'a> HorizontalAxis<'a> {
    /// Validate centers and record `U::SYMBOL`.
    ///
    /// Returns `None` for an empty, nonfinite, nonincreasing or unrepresentable
    /// axis.
    #[must_use]
    pub fn new<D, U>(label: &'a str, centers: &'a [f64]) -> Option<Self>
    where
        U: LinearUnit<D>,
    {
        Some(Self {
            label,
            symbol: <U as LinearUnit<D>>::SYMBOL,
            axis: PlotAxis::new(centers)?,
        })
    }

    /// Quantity name, without the unit abbreviation.
    #[must_use]
    pub const fn label(self) -> &'a str {
        self.label
    }

    /// Abbreviation captured from `U::SYMBOL`.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        self.symbol
    }

    /// Display centers in the unit named at construction.
    #[must_use]
    pub const fn axis(self) -> PlotAxis<'a> {
        self.axis
    }

    /// Borrow the display centers.
    #[must_use]
    pub const fn centers(self) -> &'a [f64] {
        self.axis.centers()
    }

    /// Validate centers for the published slice constructor.
    ///
    /// The abbreviation is empty: that constructor names the axis with one
    /// free string and does not carry an aequitas unit.
    pub(crate) fn from_display(label: &'a str, centers: &'a [f64]) -> Option<Self> {
        Some(Self {
            label,
            symbol: "",
            axis: PlotAxis::new(centers)?,
        })
    }
}

/// Validated vertical display axis and the aequitas unit of its centers.
///
/// Distinct from [`HorizontalAxis`], so the two axes cannot be swapped.
#[derive(Debug, Clone, Copy)]
pub struct VerticalAxis<'a> {
    label: &'a str,
    symbol: &'static str,
    axis: PlotAxis<'a>,
}

impl<'a> VerticalAxis<'a> {
    /// Validate centers and record `U::SYMBOL`.
    ///
    /// Returns `None` for an empty, nonfinite, nonincreasing or unrepresentable
    /// axis.
    #[must_use]
    pub fn new<D, U>(label: &'a str, centers: &'a [f64]) -> Option<Self>
    where
        U: LinearUnit<D>,
    {
        Some(Self {
            label,
            symbol: <U as LinearUnit<D>>::SYMBOL,
            axis: PlotAxis::new(centers)?,
        })
    }

    /// Quantity name, without the unit abbreviation.
    #[must_use]
    pub const fn label(self) -> &'a str {
        self.label
    }

    /// Abbreviation captured from `U::SYMBOL`.
    #[must_use]
    pub const fn symbol(self) -> &'static str {
        self.symbol
    }

    /// Display centers in the unit named at construction.
    #[must_use]
    pub const fn axis(self) -> PlotAxis<'a> {
        self.axis
    }

    /// Borrow the display centers.
    #[must_use]
    pub const fn centers(self) -> &'a [f64] {
        self.axis.centers()
    }

    /// Validate centers for the published slice constructor.
    ///
    /// The abbreviation is empty: that constructor names the axis with one
    /// free string and does not carry an aequitas unit.
    pub(crate) fn from_display(label: &'a str, centers: &'a [f64]) -> Option<Self> {
        Some(Self {
            label,
            symbol: "",
            axis: PlotAxis::new(centers)?,
        })
    }
}
