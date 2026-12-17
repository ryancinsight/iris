//! Borrowed const-rank scalar fields.

use crate::{IrisError, IrisResult};

use super::geometry::FieldGeometry;

/// Common lending access to scalar-field values.
pub trait ScalarField {
    /// Stored scalar type.
    type Scalar;

    /// Lending iterator over values.
    type Values<'a>: ExactSizeIterator<Item = &'a Self::Scalar>
    where
        Self: 'a;

    /// Borrow the runtime shape.
    fn shape(&self) -> &[usize];

    /// Iterate scalar references without copying.
    fn values(&self) -> Self::Values<'_>;
}

/// A validated, zero-copy, const-rank scalar-field view.
///
/// Storage is C order: the last extent varies fastest. For shape
/// `[n0, n1, ..., n_{D-1}]` the value at `[i0, i1, ..., i_{D-1}]` is at
/// `(((i0 * n1) + i1) * n2 + ...) + i_{D-1}`. Rank 2 is `[row, column]` at
/// `row * columns + column`. [`Self::value_at`] is the reference read of that
/// order. A heatmap uses shape `[vertical, horizontal]`, so the same address
/// is `[y, x]`.
///
/// Geometry is not stored here. [`Self::with_geometry`] returns a
/// [`PositionedField`] and leaves this view's slice and shape unchanged.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScalarFieldView<'a, T, const D: usize> {
    values: &'a [T],
    shape: [usize; D],
}

impl<'a, T, const D: usize> ScalarFieldView<'a, T, D> {
    /// Validate the shape against a borrowed scalar slice.
    ///
    /// # Errors
    ///
    /// Returns [`IrisError::ShapeCardinalityOverflow`] when a nonzero extent product
    /// overflows and [`IrisError::ShapeCardinalityMismatch`] when it differs
    /// from `values.len()`.
    ///
    /// Zero extents are valid for empty domains: a shape containing `0` is
    /// accepted only with an empty `values` slice. The view still borrows that
    /// slice and its iterator remains empty, so no sentinel allocation is
    /// needed for an empty field. Zero cardinality is independent of axis order,
    /// even when a nonzero partial product would overflow. This view carries no
    /// strides or offsets whose representability would need separate validation.
    ///
    /// Samples are stored in C order. See the type-level documentation and
    /// [`Self::value_at`]. Rank 2 is `[row, column]` with the column varying
    /// fastest, which is the heatmap order `[vertical, horizontal]`.
    ///
    /// Rank must be positive; the empty shape `[]` is rejected at compile time.
    ///
    /// ```compile_fail
    /// use iris::view::ScalarFieldView;
    /// let _ = ScalarFieldView::<u8, 0>::new(&[], []);
    /// ```
    pub fn new(values: &'a [T], shape: [usize; D]) -> IrisResult<Self> {
        const { assert!(D > 0, "scalar fields require positive rank") };

        let expected = shape.iter().try_fold(1_usize, |cardinality, extent| {
            cardinality.checked_mul(*extent)
        });
        let expected = expected.or_else(|| shape.contains(&0).then_some(0));
        let Some(expected) = expected else {
            return Err(IrisError::ShapeCardinalityOverflow);
        };
        if expected != values.len() {
            return Err(IrisError::ShapeCardinalityMismatch {
                expected,
                actual: values.len(),
            });
        }
        Ok(Self { values, shape })
    }

    /// Borrow the const-rank shape.
    #[must_use]
    pub const fn extents(&self) -> &[usize; D] {
        &self.shape
    }

    /// Borrow the contiguous scalar values.
    #[must_use]
    pub const fn as_slice(&self) -> &'a [T] {
        self.values
    }

    /// C-order offset of `index`, or `None` when an index is out of range or
    /// the address does not fit in `usize`.
    #[must_use]
    pub fn linear_offset(shape: &[usize; D], index: [usize; D]) -> Option<usize> {
        let mut offset = 0usize;
        let mut stride = 1usize;
        let mut axis = D;
        while axis > 0 {
            axis -= 1;
            if index[axis] >= shape[axis] {
                return None;
            }
            offset = offset.checked_add(index[axis].checked_mul(stride)?)?;
            stride = stride.checked_mul(shape[axis])?;
        }
        Some(offset)
    }

    /// Borrow the value at a C-order multi-index.
    ///
    /// ```
    /// use iris::view::ScalarFieldView;
    /// let values = [10_u8, 11, 12, 20, 21, 22];
    /// let field = ScalarFieldView::new(&values, [2, 3]).expect("shape");
    /// assert_eq!(field.value_at([0, 0]), Some(&10));
    /// assert_eq!(field.value_at([0, 2]), Some(&12));
    /// assert_eq!(field.value_at([1, 0]), Some(&20));
    /// assert_eq!(field.value_at([1, 2]), Some(&22));
    /// assert_eq!(ScalarFieldView::<u8, 2>::linear_offset(&[2, 3], [1, 2]), Some(5));
    /// ```
    #[must_use]
    pub fn value_at(&self, index: [usize; D]) -> Option<&T> {
        self.values.get(Self::linear_offset(&self.shape, index)?)
    }

    /// Attach axis-aligned geometry without copying samples.
    #[must_use]
    pub const fn with_geometry<S>(
        self,
        geometry: FieldGeometry<S, D>,
    ) -> PositionedField<'a, T, D, S> {
        PositionedField {
            field: self,
            geometry,
        }
    }
}

/// A [`ScalarFieldView`] plus axis-aligned spacing and origin.
///
/// The sample slice is the same borrow as the unpositioned view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PositionedField<'a, T, const D: usize, S> {
    field: ScalarFieldView<'a, T, D>,
    geometry: FieldGeometry<S, D>,
}

impl<'a, T, const D: usize, S> PositionedField<'a, T, D, S> {
    /// Unpositioned sample view.
    #[must_use]
    pub const fn field(&self) -> &ScalarFieldView<'a, T, D> {
        &self.field
    }

    /// Spacing and origin in index-axis order.
    #[must_use]
    pub const fn geometry(&self) -> &FieldGeometry<S, D> {
        &self.geometry
    }

    /// Borrow the value at a C-order multi-index.
    #[must_use]
    pub fn value_at(&self, index: [usize; D]) -> Option<&T> {
        self.field.value_at(index)
    }
}

impl<T, const D: usize, S> ScalarField for PositionedField<'_, T, D, S> {
    type Scalar = T;
    type Values<'a>
        = core::slice::Iter<'a, T>
    where
        Self: 'a;

    fn shape(&self) -> &[usize] {
        self.field.shape()
    }

    fn values(&self) -> Self::Values<'_> {
        self.field.values()
    }
}

impl<T, const D: usize> ScalarField for ScalarFieldView<'_, T, D> {
    type Scalar = T;
    type Values<'a>
        = core::slice::Iter<'a, T>
    where
        Self: 'a;

    fn shape(&self) -> &[usize] {
        &self.shape
    }

    fn values(&self) -> Self::Values<'_> {
        self.values.iter()
    }
}
