//! Axis-aligned sample spacing and origin for a const-rank field.
//!
//! The geometry is the index axes of [`super::ScalarFieldView`]: axis 0 is the
//! slowest-varying extent. It is not a rotated frame. A gaia grid stays with
//! the caller; iris only records the spacing and origin the view needs.

use core::ops::{Add, Mul};

use aequitas::systems::si::quantities::Length;

/// Displacement from sample `i` to sample `i + 1` on each index axis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SampleSpacing<T, const D: usize> {
    /// One displacement per index axis, axis 0 first.
    pub components: [Length<T>; D],
}

/// Coordinate of multi-index zero on each index axis.
///
/// TODO(aequitas#212): this is a position. `Length` is the closest typed form
/// until aequitas distinguishes affine position from displacement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldOrigin<T, const D: usize> {
    /// One coordinate per index axis, axis 0 first.
    pub components: [Length<T>; D],
}

/// Spacing and origin of an axis-aligned scalar field.
///
/// The two arguments of [`Self::new`] are different types, so a swapped call
/// does not compile. Both arrays use aequitas `Length`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FieldGeometry<T, const D: usize> {
    spacing: [Length<T>; D],
    origin: [Length<T>; D],
}

impl<T, const D: usize> FieldGeometry<T, D> {
    /// Record spacing and the coordinate of index zero.
    ///
    /// ```compile_fail,E0308
    /// use aequitas::systems::si::quantities::Length;
    /// use aequitas::systems::si::units::Meter;
    /// use iris::view::{FieldGeometry, FieldOrigin, SampleSpacing};
    /// let spacing = SampleSpacing { components: [Length::from_unit::<Meter>(1.0)] };
    /// let origin = FieldOrigin { components: [Length::from_unit::<Meter>(0.0)] };
    /// let _ = FieldGeometry::new(origin, spacing);
    /// ```
    #[must_use]
    pub fn new(spacing: SampleSpacing<T, D>, origin: FieldOrigin<T, D>) -> Self {
        // TODO(aequitas#212): origin is a position; Length is the closest form.
        Self {
            spacing: spacing.components,
            origin: origin.components,
        }
    }

    /// Displacement between adjacent samples.
    #[must_use]
    pub fn spacing(&self) -> SampleSpacing<T, D>
    where
        T: Copy,
    {
        SampleSpacing {
            components: self.spacing,
        }
    }

    /// Coordinate of multi-index zero.
    #[must_use]
    pub fn origin(&self) -> FieldOrigin<T, D>
    where
        T: Copy,
    {
        FieldOrigin {
            components: self.origin,
        }
    }
}

trait IndexFactor: Copy {
    fn from_index(index: usize) -> Option<Self>;
}

impl IndexFactor for f64 {
    fn from_index(index: usize) -> Option<Self> {
        u32::try_from(index).ok().map(Self::from)
    }
}

impl IndexFactor for f32 {
    fn from_index(index: usize) -> Option<Self> {
        // Every integer in `0..=2^24` is an exact `f32`. `u16::MAX` is smaller
        // than that range, so the conversion is not limited to 16 bits.
        const MAX_EXACT: u32 = 1 << 24;
        let index = u32::try_from(index).ok()?;
        if index > MAX_EXACT {
            return None;
        }
        #[allow(
            clippy::cast_precision_loss,
            reason = "index is at most 2^24, and every such integer is an exact f32"
        )]
        Some(index as Self)
    }
}

impl<const D: usize> FieldGeometry<f64, D> {
    /// Physical coordinate of `index`: `origin + spacing * index` per axis.
    ///
    /// Indices above `u32::MAX` return `None`. Smaller indices convert exactly.
    #[must_use]
    pub fn coordinate(&self, index: [usize; D]) -> Option<[Length<f64>; D]> {
        project(self, index)
    }
}

impl<const D: usize> FieldGeometry<f32, D> {
    /// Physical coordinate of `index`: `origin + spacing * index` per axis.
    ///
    /// Indices above `2^24` return `None`. Every smaller index converts exactly,
    /// including indices above `u16::MAX`.
    #[must_use]
    pub fn coordinate(&self, index: [usize; D]) -> Option<[Length<f32>; D]> {
        project(self, index)
    }
}

fn project<T, const D: usize>(
    geometry: &FieldGeometry<T, D>,
    index: [usize; D],
) -> Option<[Length<T>; D]>
where
    T: IndexFactor,
    Length<T>: Copy + Add<Output = Length<T>> + Mul<T, Output = Length<T>>,
{
    let mut coordinates = geometry.origin;
    for (axis, coordinate) in coordinates.iter_mut().enumerate() {
        let factor = T::from_index(index[axis])?;
        *coordinate = geometry.origin[axis] + geometry.spacing[axis] * factor;
    }
    Some(coordinates)
}
