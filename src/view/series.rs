//! Borrowed paired-coordinate series.

use alloc::borrow::Cow;

use crate::{IrisError, IrisResult};

use super::{Abscissa, Axis, InAxisUnit, Ordinate};

/// A named zero-copy series with paired coordinate and sample slices.
///
/// `X` and `Y` may be plain scalars or aequitas quantities. A physical unit
/// is attached with [`Self::with_axes`], which rejects a unit whose dimension
/// is not the quantity's dimension. Plain `f64` and `f32` series stay unitless.
#[derive(Debug, Clone, PartialEq)]
pub struct SeriesView<'a, X, Y> {
    name: Cow<'a, str>,
    coordinates: &'a [X],
    samples: &'a [Y],
}

impl<'a, X, Y> SeriesView<'a, X, Y> {
    /// Validate and borrow a series.
    ///
    /// # Errors
    ///
    /// Returns [`IrisError::SeriesLengthMismatch`] when the slices differ in
    /// length.
    pub fn new(
        name: impl Into<Cow<'a, str>>,
        coordinates: &'a [X],
        samples: &'a [Y],
    ) -> IrisResult<Self> {
        if coordinates.len() != samples.len() {
            return Err(IrisError::SeriesLengthMismatch {
                coordinates: coordinates.len(),
                samples: samples.len(),
            });
        }
        Ok(Self {
            name: name.into(),
            coordinates,
            samples,
        })
    }

    /// Attach axes whose units can read `X` and `Y`.
    ///
    /// ```compile_fail,E0277
    /// use aequitas::systems::si::units::Meter;
    /// use iris::view::{Abscissa, Axis, Ordinate, SeriesView};
    /// let series = SeriesView::new("raw", &[1.0_f64], &[2.0_f64]).unwrap();
    /// let _ = series.with_axes(
    ///     Abscissa(Axis::<Meter>::of::<aequitas::systems::si::dimensions::Length>("x")),
    ///     Ordinate(Axis::<Meter>::of::<aequitas::systems::si::dimensions::Length>("y")),
    /// );
    /// ```
    ///
    /// ```compile_fail,E0277
    /// use aequitas::systems::si::quantities::{Length, Pressure};
    /// use aequitas::systems::si::units::{Meter, Pascal};
    /// use iris::view::{Abscissa, Axis, Ordinate, SeriesView};
    /// let depth = [Length::from_unit::<Meter>(1.0)];
    /// let pressure = [Pressure::from_unit::<Pascal>(1.0)];
    /// let series = SeriesView::new("p", &depth, &pressure).unwrap();
    /// let _ = series.with_axes(
    ///     Abscissa(Axis::<Pascal>::of::<aequitas::systems::si::dimensions::Pressure>("depth")),
    ///     Ordinate(Axis::<Pascal>::of::<aequitas::systems::si::dimensions::Pressure>("pressure")),
    /// );
    /// ```
    ///
    /// ```compile_fail,E0308
    /// use aequitas::systems::si::quantities::{Length, Pressure};
    /// use aequitas::systems::si::units::{Meter, Pascal};
    /// use iris::view::{Abscissa, Axis, Ordinate, SeriesView};
    /// let depth = [Length::from_unit::<Meter>(1.0)];
    /// let pressure = [Pressure::from_unit::<Pascal>(1.0)];
    /// let series = SeriesView::new("p", &depth, &pressure).unwrap();
    /// let x = Abscissa(Axis::<Meter>::of::<aequitas::systems::si::dimensions::Length>("depth"));
    /// let y = Ordinate(Axis::<Pascal>::of::<aequitas::systems::si::dimensions::Pressure>("pressure"));
    /// let _ = series.with_axes(y, x);
    /// ```
    #[must_use]
    pub fn with_axes<Ux, Uy>(
        self,
        abscissa: Abscissa<'a, Ux>,
        ordinate: Ordinate<'a, Uy>,
    ) -> LabeledSeries<'a, X, Y, Ux, Uy>
    where
        X: InAxisUnit<Ux>,
        Y: InAxisUnit<Uy>,
    {
        LabeledSeries {
            series: self,
            abscissa: abscissa.0,
            ordinate: ordinate.0,
        }
    }

    /// Borrow the series name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Borrow the coordinate slice.
    #[must_use]
    pub const fn coordinates(&self) -> &'a [X] {
        self.coordinates
    }

    /// Borrow the sample slice.
    #[must_use]
    pub const fn samples(&self) -> &'a [Y] {
        self.samples
    }

    /// Borrow the coordinate and value at a cursor index in constant time.
    #[must_use]
    pub fn sample_at(&self, index: usize) -> Option<(&'a X, &'a Y)> {
        self.coordinates.get(index).zip(self.samples.get(index))
    }

    /// Iterate paired coordinate and sample references without allocation.
    #[must_use]
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&X, &Y)> {
        self.coordinates.iter().zip(self.samples)
    }
}

/// A [`SeriesView`] plus the two axes that label its quantities.
#[derive(Debug, Clone, PartialEq)]
pub struct LabeledSeries<'a, X, Y, Ux, Uy> {
    series: SeriesView<'a, X, Y>,
    abscissa: Axis<'a, Ux>,
    ordinate: Axis<'a, Uy>,
}

impl<'a, X, Y, Ux, Uy> LabeledSeries<'a, X, Y, Ux, Uy> {
    /// Borrow the unlabeled series. Storage is the caller's slices.
    #[must_use]
    pub const fn series(&self) -> &SeriesView<'a, X, Y> {
        &self.series
    }

    /// Coordinate axis.
    #[must_use]
    pub const fn abscissa(&self) -> &Axis<'a, Ux> {
        &self.abscissa
    }

    /// Sample axis.
    #[must_use]
    pub const fn ordinate(&self) -> &Axis<'a, Uy> {
        &self.ordinate
    }

    /// Coordinates expressed in the abscissa's unit.
    #[must_use]
    pub fn coordinates_in_axis_unit(
        &self,
    ) -> impl ExactSizeIterator<Item = <X as InAxisUnit<Ux>>::Scalar> + '_
    where
        X: InAxisUnit<Ux>,
    {
        self.series
            .coordinates()
            .iter()
            .map(InAxisUnit::in_axis_unit)
    }

    /// Samples expressed in the ordinate's unit.
    #[must_use]
    pub fn samples_in_axis_unit(
        &self,
    ) -> impl ExactSizeIterator<Item = <Y as InAxisUnit<Uy>>::Scalar> + '_
    where
        Y: InAxisUnit<Uy>,
    {
        self.series.samples().iter().map(InAxisUnit::in_axis_unit)
    }

    /// Copy coordinates and samples in their axis units into caller buffers.
    ///
    /// Returns `false` without writing when either buffer length differs from
    /// the series. This is the display-kernel boundary: one conversion per
    /// sample, then the `f64` path.
    #[must_use]
    pub fn write_display(
        &self,
        coordinates: &mut [<X as InAxisUnit<Ux>>::Scalar],
        samples: &mut [<Y as InAxisUnit<Uy>>::Scalar],
    ) -> bool
    where
        X: InAxisUnit<Ux>,
        Y: InAxisUnit<Uy>,
    {
        if coordinates.len() != self.series.coordinates().len()
            || samples.len() != self.series.samples().len()
        {
            return false;
        }
        for (slot, value) in coordinates.iter_mut().zip(self.series.coordinates()) {
            *slot = value.in_axis_unit();
        }
        for (slot, value) in samples.iter_mut().zip(self.series.samples()) {
            *slot = value.in_axis_unit();
        }
        true
    }
}
