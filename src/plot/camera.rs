//! Orthographic scatter display projection and marker selection.

use core::cmp::Ordering;

use super::ScatterDomain;

#[cfg(feature = "std")]
use aequitas::systems::si::{quantities::Angle, units::Radian};

/// Yaw about the display vertical axis. Distinct from [`Pitch`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Yaw<T> {
    /// Angle, stored by aequitas in radians.
    pub angle: T,
}

/// Pitch in the upright hemisphere. Distinct from [`Yaw`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pitch<T> {
    /// Angle, stored by aequitas in radians.
    pub angle: T,
}

/// A finite scatter marker projected into top-left-origin display pixels.
///
/// Depth increases toward the viewer. The original point index breaks
/// equal-depth ties, matching input-order painting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProjectedMarker {
    index: usize,
    pixels: [f64; 2],
    depth: f64,
}

impl ProjectedMarker {
    /// Construct a marker from finite pixel coordinates and camera depth.
    #[must_use]
    pub fn new(index: usize, pixels: [f64; 2], depth: f64) -> Option<Self> {
        (pixels.iter().all(|v| v.is_finite()) && depth.is_finite()).then_some(Self {
            index,
            pixels,
            depth,
        })
    }

    /// Original point index before sorting or filtering.
    #[must_use]
    pub const fn index(self) -> usize {
        self.index
    }

    /// Marker center in top-left-origin display pixels.
    #[must_use]
    pub const fn pixels(self) -> [f64; 2] {
        self.pixels
    }

    /// Camera depth; larger values are closer to the viewer.
    #[must_use]
    pub const fn depth(self) -> f64 {
        self.depth
    }

    /// Compare markers in back-to-front painter order.
    ///
    /// Signed zero depths are equal. Equal depths paint in input-index order.
    #[must_use]
    pub fn painter_order(&self, other: &Self) -> Ordering {
        self.depth
            .partial_cmp(&other.depth)
            .unwrap_or(Ordering::Equal)
            .then_with(|| self.index.cmp(&other.index))
    }

    pub(super) fn contains(self, cursor: [f64; 2], radius: f64) -> bool {
        let dx = (cursor[0] - self.pixels[0]).abs();
        let dy = (cursor[1] - self.pixels[1]).abs();
        if dx > radius || dy > radius {
            return false;
        }
        // Scale before squaring: the radius and pixel coordinates need not
        // have ordinary display magnitudes.
        let x = dx / radius;
        let y = dy / radius;
        x * x + y * y <= 1.0
    }
}

/// Plot-specific orthographic camera for a centered scatter domain.
///
/// Rotation is yaw about the display z-axis followed by pitch in the
/// intermediate vertical/depth plane. Positive pitch views the plot from
/// below. Depth increases toward the viewer, along screen-right crossed
/// with screen-up. The camera stores only four
/// trigonometric coefficients and pixel-space framing. This is a display
/// convention, not a general rigid-body or physical-grid transformation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScatterCamera {
    yaw: [f64; 2],
    pitch: [f64; 2],
    center: [f64; 2],
    pixels_per_unit: f64,
}

impl ScatterCamera {
    /// Construct from sine/cosine pairs in that order.
    ///
    /// The pairs must be finite unit pairs within eight machine epsilons;
    /// pitch cosine must be nonnegative (upright hemisphere). Pixel framing
    /// must be finite and the scale strictly positive. This constructor
    /// also works without the standard library.
    #[must_use]
    pub fn from_sin_cos(
        yaw: [f64; 2],
        pitch: [f64; 2],
        center: [f64; 2],
        pixels_per_unit: f64,
    ) -> Option<Self> {
        if !unit_pair(yaw)
            || !unit_pair(pitch)
            || pitch[1] < 0.0
            || !center.iter().all(|v| v.is_finite())
            || !pixels_per_unit.is_finite()
            || pixels_per_unit <= 0.0
        {
            return None;
        }
        Some(Self {
            yaw,
            pitch,
            center,
            pixels_per_unit,
        })
    }

    /// Construct from finite angles using the standard library.
    ///
    /// The stored angle is read in radians with [`Angle::in_unit`]. Pitch is
    /// restricted to the upright hemisphere. Yaw may be any finite angle.
    /// Trigonometry runs once per camera, not once per point.
    ///
    /// ```compile_fail,E0308
    /// use aequitas::systems::si::quantities::Angle;
    /// use aequitas::systems::si::units::Radian;
    /// use iris::plot::{Pitch, ScatterCamera, Yaw};
    /// let yaw = Yaw { angle: Angle::from_unit::<Radian>(0.0) };
    /// let pitch = Pitch { angle: Angle::from_unit::<Radian>(0.0) };
    /// let _ = ScatterCamera::from_angle_quantities(pitch, yaw, [0.0, 0.0], 1.0);
    /// ```
    #[cfg(feature = "std")]
    #[must_use]
    pub fn from_angle_quantities(
        yaw: Yaw<Angle>,
        pitch: Pitch<Angle>,
        center: [f64; 2],
        pixels_per_unit: f64,
    ) -> Option<Self> {
        use core::f64::consts::FRAC_PI_2;
        let yaw = yaw.angle.in_unit::<Radian>();
        let pitch = pitch.angle.in_unit::<Radian>();
        if !yaw.is_finite() || !(-FRAC_PI_2..=FRAC_PI_2).contains(&pitch) {
            return None;
        }
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        Self::from_sin_cos([sy, cy], [sp, cp], center, pixels_per_unit)
    }

    /// Construct from finite angles in radians using the standard library.
    ///
    /// Pitch is restricted to the upright hemisphere. Yaw may be any finite
    /// angle. Trigonometry runs once per camera, not once per point.
    /// [`Self::from_angle_quantities`] takes aequitas angles instead of raw radians.
    #[cfg(feature = "std")]
    #[must_use]
    pub fn from_angles(
        yaw: f64,
        pitch: f64,
        center: [f64; 2],
        pixels_per_unit: f64,
    ) -> Option<Self> {
        use core::f64::consts::FRAC_PI_2;
        if !yaw.is_finite() || !(-FRAC_PI_2..=FRAC_PI_2).contains(&pitch) {
            return None;
        }
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        Self::from_sin_cos([sy, cy], [sp, cp], center, pixels_per_unit)
    }

    /// Project one finite point, preserving its original point index.
    ///
    /// The domain supplies aspect-preserving centered coordinates. Output
    /// y increases downwards, unlike the camera's vertical coordinate.
    /// Nonfinite input or unrepresentable output returns `None`.
    #[must_use]
    pub fn project(
        self,
        domain: ScatterDomain,
        index: usize,
        point: [f64; 3],
    ) -> Option<ProjectedMarker> {
        let [x, y, z] = domain.position(point)?;
        let [sy, cy] = self.yaw;
        let [sp, cp] = self.pitch;
        let horizontal = x * cy - y * sy;
        let rotated_y = x * sy + y * cy;
        let vertical = z * cp - rotated_y * sp;
        let depth = -(rotated_y * cp + z * sp);
        let pixels = [
            self.center[0] + self.pixels_per_unit * horizontal,
            self.center[1] - self.pixels_per_unit * vertical,
        ];
        ProjectedMarker::new(index, pixels, depth)
    }
}

fn unit_pair([sine, cosine]: [f64; 2]) -> bool {
    sine.is_finite()
        && cosine.is_finite()
        && (sine * sine + cosine * cosine - 1.0).abs() <= 8.0 * f64::EPSILON
}

/// Select the frontmost painted marker containing a cursor.
///
/// Pass only markers actually drawn (exclude missing scalar colors and
/// clipped markers at the caller's visibility boundary). Selection uses the
/// same depth/index ordering as painting, independent of input order, and
/// requires no sort or allocation. The radius is the actual positive painted
/// radius in the same pixels as the cursor, not a fixed hover tolerance.
/// Returns `None` for invalid inputs or no hit.
#[must_use]
pub fn frontmost_marker(
    markers: &[ProjectedMarker],
    cursor: [f64; 2],
    radius: f64,
) -> Option<ProjectedMarker> {
    if !radius.is_finite() || radius <= 0.0 || !cursor.iter().all(|v| v.is_finite()) {
        return None;
    }
    markers
        .iter()
        .copied()
        .filter(|marker| marker.contains(cursor, radius))
        .max_by(ProjectedMarker::painter_order)
}
