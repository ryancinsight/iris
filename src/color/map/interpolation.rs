//! Piecewise-linear interpolation shared by table-defined maps.
//!
//! The channel values passed here are normalized sRGB-encoded display values.
//! These helpers intentionally do not convert to or from linear-light RGB.

use crate::color::Normalized;

pub(super) fn linear(a: f32, b: f32, fraction: f32) -> f32 {
    a + fraction * (b - a)
}

pub(super) fn linear_rgb(a: [f32; 3], b: [f32; 3], fraction: f32) -> [f32; 3] {
    [
        linear(a[0], b[0], fraction),
        linear(a[1], b[1], fraction),
        linear(a[2], b[2], fraction),
    ]
}

/// Each channel of Bone and Jet has its own, potentially irregular knot sequence.
#[inline]
pub(super) fn channel_rgb<const R: usize, const G: usize, const B: usize>(
    value: Normalized,
    red: &[(f32, f32); R],
    green: &[(f32, f32); G],
    blue: &[(f32, f32); B],
) -> [f32; 3] {
    let x = value.get();
    [piecewise(x, red), piecewise(x, green), piecewise(x, blue)]
}

/// For K = N - 1 power-of-two segments, K*x is exact in binary32, including
/// subnormal x. Below the final knot, truncation selects i = floor(K*x).
/// K*x - i equals (x - i/K) / (1/K) exactly: for i > 0 the operands of
/// each subtraction are within a factor of two (Sterbenz's lemma). At i = 0
/// subtraction is exact directly. The RGB blend retains its original f32 order.
#[inline]
#[expect(
    clippy::cast_precision_loss,
    reason = "the grid bounds make every converted integer exactly representable"
)]
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the validated unit coordinate scales into [0, N-1]; truncation selects the lower knot"
)]
pub(super) fn uniform_rgb<const N: usize>(value: Normalized, colors: &[[f32; 3]; N]) -> [f32; 3] {
    const { assert!(N >= 2 && (N - 1).is_power_of_two() && N - 1 <= 1 << f32::MANTISSA_DIGITS) };
    let scaled = value.get() * (N - 1) as f32;
    let lower = scaled as usize;
    if lower == N - 1 {
        return colors[lower];
    }
    linear_rgb(colors[lower], colors[lower + 1], scaled - lower as f32)
}

fn piecewise<const N: usize>(value: f32, points: &[(f32, f32); N]) -> f32 {
    const { assert!(N > 0, "piecewise maps require at least one point") };

    if value <= points[0].0 {
        return points[0].1;
    }
    if value >= points[N - 1].0 {
        return points[N - 1].1;
    }

    let mut lower = 0;
    let mut upper = N - 1;
    while upper - lower > 1 {
        let middle = usize::midpoint(lower, upper);
        if value < points[middle].0 {
            upper = middle;
        } else {
            lower = middle;
        }
    }

    let (x0, y0) = points[lower];
    let (x1, y1) = points[upper];
    linear(y0, y1, (value - x0) / (x1 - x0))
}
