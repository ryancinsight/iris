//! Read a stored sample in the unit that labels its axis.

use aequitas::quantity::Quantity;
use aequitas::unit::LinearUnit;

use super::Unitless;

/// A value that can be read as a scalar in unit `U`.
pub trait InAxisUnit<U> {
    /// Scalar produced by [`Self::in_axis_unit`].
    type Scalar;

    /// Value expressed in `U`.
    ///
    /// For an aequitas quantity this is [`Quantity::in_unit`]. For a raw
    /// `f64` or `f32` it is the identity, and only [`Unitless`] implements
    /// the trait, so a bare number cannot be labeled with a physical unit.
    fn in_axis_unit(&self) -> Self::Scalar;
}

impl<D, U> InAxisUnit<U> for Quantity<f64, D>
where
    U: LinearUnit<D>,
{
    type Scalar = f64;

    #[inline]
    fn in_axis_unit(&self) -> f64 {
        self.in_unit::<U>()
    }
}

impl<D, U> InAxisUnit<U> for Quantity<f32, D>
where
    U: LinearUnit<D>,
{
    type Scalar = f32;

    #[inline]
    fn in_axis_unit(&self) -> f32 {
        self.in_unit::<U>()
    }
}

impl InAxisUnit<Unitless> for f64 {
    type Scalar = f64;

    #[inline]
    fn in_axis_unit(&self) -> f64 {
        *self
    }
}

impl InAxisUnit<Unitless> for f32 {
    type Scalar = f32;

    #[inline]
    fn in_axis_unit(&self) -> f32 {
        *self
    }
}

/// Write `values` into `out` in unit `U`.
///
/// Returns `false` without writing when the slices differ in length. Quantity
/// elements use aequitas conversion. `f64` and `f32` copy their bits and only
/// accept [`Unitless`].
#[must_use]
pub fn write_in_axis_unit<T, U>(values: &[T], out: &mut [T::Scalar]) -> bool
where
    T: InAxisUnit<U>,
{
    if values.len() != out.len() {
        return false;
    }
    for (slot, value) in out.iter_mut().zip(values) {
        *slot = value.in_axis_unit();
    }
    true
}
