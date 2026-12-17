//! Borrow-or-own axis metadata tied to an aequitas unit.

use alloc::borrow::Cow;
use core::marker::PhantomData;

use aequitas::unit::LinearUnit;

/// Marker for an axis that is not a physical measurement.
///
/// Iteration counts and other non-quantities use this marker. A dimensionless
/// measurement uses aequitas `One`, not this marker.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Unitless;

/// Axis label whose unit, when present, is an aequitas linear unit.
///
/// `U = Unitless` stores no abbreviation. Every other `U` stores that
/// unit's [`LinearUnit::SYMBOL`]. The label text and the unit are different
/// types and cannot be swapped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Axis<'a, U = Unitless> {
    label: Cow<'a, str>,
    symbol: Option<&'static str>,
    unit: PhantomData<fn() -> U>,
}

impl<'a> Axis<'a, Unitless> {
    /// Construct an axis with a name and no physical unit.
    #[must_use]
    pub fn unitless(label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            symbol: None,
            unit: PhantomData,
        }
    }
}

impl<'a, U> Axis<'a, U> {
    /// Construct an axis whose abbreviation is `U::SYMBOL`.
    ///
    /// ```compile_fail,E0599
    /// use iris::view::Axis;
    /// let _ = Axis::with_unit("Depth", "mm");
    /// ```
    #[must_use]
    pub fn of<D>(label: impl Into<Cow<'a, str>>) -> Self
    where
        U: LinearUnit<D>,
    {
        Self {
            label: label.into(),
            symbol: Some(<U as LinearUnit<D>>::SYMBOL),
            unit: PhantomData,
        }
    }
}

impl<U> Axis<'_, U> {
    /// Abbreviation captured from aequitas, if this axis has a physical unit.
    #[must_use]
    pub const fn unit(&self) -> Option<&'static str> {
        self.symbol
    }

    /// Abbreviation captured from aequitas.
    ///
    /// `None` when the axis is [`Unitless`].
    #[must_use]
    pub const fn symbol(&self) -> Option<&'static str> {
        self.symbol
    }
}

impl<U> Axis<'_, U> {
    /// Borrow the axis name. The name is not the unit abbreviation.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }
}

/// Abscissa of a series. Distinct from [`Ordinate`] so the two axes cannot be swapped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Abscissa<'a, U>(
    /// Coordinate axis.
    pub Axis<'a, U>,
);

/// Ordinate of a series. Distinct from [`Abscissa`] so the two axes cannot be swapped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ordinate<'a, U>(
    /// Sample axis.
    pub Axis<'a, U>,
);
