//! Role newtypes so same-typed plot arguments cannot be swapped.

use core::marker::PhantomData;

use aequitas::unit::LinearUnit;

/// Horizontal line-axis name. Distinct from [`OrdinateLabel`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbscissaLabel<'a, U> {
    label: &'a str,
    symbol: &'static str,
    unit: PhantomData<fn() -> U>,
}

impl<'a, U> AbscissaLabel<'a, U> {
    /// Name a horizontal axis. The abbreviation is `U::SYMBOL`.
    #[must_use]
    pub const fn new<D>(label: &'a str) -> Self
    where
        U: LinearUnit<D>,
    {
        Self {
            label,
            symbol: <U as LinearUnit<D>>::SYMBOL,
            unit: PhantomData,
        }
    }

    /// Axis name, without the unit abbreviation.
    #[must_use]
    pub const fn label(&self) -> &'a str {
        self.label
    }

    /// Abbreviation captured from aequitas.
    #[must_use]
    pub const fn symbol(&self) -> &'static str {
        self.symbol
    }

    /// Split the borrowed name from the captured abbreviation.
    pub(crate) const fn into_parts(self) -> (&'a str, &'static str) {
        (self.label, self.symbol)
    }
}

/// Vertical line-axis name. Distinct from [`AbscissaLabel`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrdinateLabel<'a, U> {
    label: &'a str,
    symbol: &'static str,
    unit: PhantomData<fn() -> U>,
}

impl<'a, U> OrdinateLabel<'a, U> {
    /// Name a vertical axis. The abbreviation is `U::SYMBOL`.
    #[must_use]
    pub const fn new<D>(label: &'a str) -> Self
    where
        U: LinearUnit<D>,
    {
        Self {
            label,
            symbol: <U as LinearUnit<D>>::SYMBOL,
            unit: PhantomData,
        }
    }

    /// Axis name, without the unit abbreviation.
    #[must_use]
    pub const fn label(&self) -> &'a str {
        self.label
    }

    /// Abbreviation captured from aequitas.
    #[must_use]
    pub const fn symbol(&self) -> &'static str {
        self.symbol
    }

    /// Split the borrowed name from the captured abbreviation.
    pub(crate) const fn into_parts(self) -> (&'a str, &'static str) {
        (self.label, self.symbol)
    }
}

/// Scatter X label. Y and Z must use the same `U`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScatterX<'a, U> {
    label: &'a str,
    symbol: &'static str,
    unit: PhantomData<fn() -> U>,
}

impl<'a, U> ScatterX<'a, U> {
    /// Name the x axis.
    #[must_use]
    pub const fn new<D>(label: &'a str) -> Self
    where
        U: LinearUnit<D>,
    {
        Self {
            label,
            symbol: <U as LinearUnit<D>>::SYMBOL,
            unit: PhantomData,
        }
    }

    /// Axis name, without the unit abbreviation.
    #[must_use]
    pub const fn label(&self) -> &'a str {
        self.label
    }

    /// Abbreviation captured from aequitas.
    #[must_use]
    pub const fn symbol(&self) -> &'static str {
        self.symbol
    }

    /// Split the borrowed name from the captured abbreviation.
    pub(crate) const fn into_parts(self) -> (&'a str, &'static str) {
        (self.label, self.symbol)
    }
}

/// Scatter Y label. X and Z must use the same `U`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScatterY<'a, U> {
    label: &'a str,
    symbol: &'static str,
    unit: PhantomData<fn() -> U>,
}

impl<'a, U> ScatterY<'a, U> {
    /// Name the y axis.
    #[must_use]
    pub const fn new<D>(label: &'a str) -> Self
    where
        U: LinearUnit<D>,
    {
        Self {
            label,
            symbol: <U as LinearUnit<D>>::SYMBOL,
            unit: PhantomData,
        }
    }

    /// Axis name, without the unit abbreviation.
    #[must_use]
    pub const fn label(&self) -> &'a str {
        self.label
    }

    /// Abbreviation captured from aequitas.
    #[must_use]
    pub const fn symbol(&self) -> &'static str {
        self.symbol
    }

    /// Split the borrowed name from the captured abbreviation.
    pub(crate) const fn into_parts(self) -> (&'a str, &'static str) {
        (self.label, self.symbol)
    }
}

/// Scatter Z label. X and Y must use the same `U`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScatterZ<'a, U> {
    label: &'a str,
    symbol: &'static str,
    unit: PhantomData<fn() -> U>,
}

impl<'a, U> ScatterZ<'a, U> {
    /// Name the z axis.
    #[must_use]
    pub const fn new<D>(label: &'a str) -> Self
    where
        U: LinearUnit<D>,
    {
        Self {
            label,
            symbol: <U as LinearUnit<D>>::SYMBOL,
            unit: PhantomData,
        }
    }

    /// Axis name, without the unit abbreviation.
    #[must_use]
    pub const fn label(&self) -> &'a str {
        self.label
    }

    /// Abbreviation captured from aequitas.
    #[must_use]
    pub const fn symbol(&self) -> &'static str {
        self.symbol
    }

    /// Split the borrowed name from the captured abbreviation.
    pub(crate) const fn into_parts(self) -> (&'a str, &'static str) {
        (self.label, self.symbol)
    }
}
