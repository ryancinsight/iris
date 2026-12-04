//! Built-in table palettes. Grid layout selects the sampler at compile time.

use super::ColorMap;
use super::interpolation::{channel_rgb, uniform_rgb};
use crate::color::{Normalized, Rgba};

/// Generate the public zero-sized strategy with its specific control table.
macro_rules! table_map {
    ($(#[doc = $doc:literal])+ $name:ident, $(#[$attr:meta],)* $sample:ident($($points:expr),+ $(,)?)) => {
        $(#[doc = $doc])+
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
        pub struct $name;

        impl ColorMap for $name {
            #[inline]
            $(#[$attr])*
            fn sample(self, value: Normalized) -> Rgba {
                Rgba::opaque($sample(value, $(&$points),+))
            }
        }
    };
}

table_map! {
    /// Gray-blue sequential map approximating the standard bone palette in
    /// normalized sRGB-encoded channel space.
    /// On `t=k/1024` (`k=0..=1024`), absolute RGB error against the Matplotlib
    /// 3.11.2 default 256-entry reference is bounded by `[0.005341, 0.003498, 0.003567]`.
    /// These are measured grid maxima rounded upward to six decimal places;
    /// they do not bound unsampled inputs or establish perceptual equivalence.
    Bone,
    channel_rgb(
        [(0.0, 0.0), (0.746_03, 0.652_78), (1.0, 1.0)],
        [(0.0, 0.0), (0.365_08, 0.319_44), (0.746_03, 0.777_78), (1.0, 1.0)],
        [(0.0, 0.0), (0.365_08, 0.444_44), (1.0, 1.0)],
    )
}

table_map! {
    /// Blue-cyan-green-yellow-red map approximating the standard jet palette in
    /// normalized sRGB-encoded channel space.
    /// On `t=k/1024` (`k=0..=1024`), absolute RGB error against the Matplotlib
    /// 3.11.2 default 256-entry reference is bounded by `[0.017756, 0.013163, 0.013317]`.
    /// These are measured grid maxima rounded upward to six decimal places;
    /// they do not bound unsampled inputs or establish perceptual equivalence.
    Jet,
    channel_rgb(
        [(0.0, 0.0), (0.35, 0.0), (0.66, 1.0), (0.89, 1.0), (1.0, 0.5)],
        [(0.0, 0.0), (0.125, 0.0), (0.375, 1.0), (0.64, 1.0), (0.91, 0.0), (1.0, 0.0)],
        [(0.0, 0.5), (0.11, 1.0), (0.34, 1.0), (0.65, 0.0), (1.0, 0.0)],
    )
}

table_map! {
    /// Five-control-point approximation of the plasma palette in normalized
    /// sRGB-encoded channel space.
    /// On `t=k/1024` (`k=0..=1024`), absolute RGB error against the Matplotlib
    /// 3.11.2 default 256-entry reference is bounded by `[0.244878, 0.150198, 0.172135]`.
    /// These are measured grid maxima rounded upward to six decimal places;
    /// they do not bound unsampled inputs or establish perceptual equivalence.
    Plasma,
    uniform_rgb([
        [0.050, 0.030, 0.530],
        [0.250, 0.010, 0.830],
        [0.800, 0.130, 0.550],
        [0.960, 0.520, 0.160],
        [0.940, 0.975, 0.130],
    ])
}

table_map! {
    /// Five-control-point approximation of the viridis palette in normalized
    /// sRGB-encoded channel space.
    /// On `t=k/1024` (`k=0..=1024`), absolute RGB error against the Matplotlib
    /// 3.11.2 default 256-entry reference is bounded by `[0.283955, 0.087324, 0.193904]`.
    /// These are measured grid maxima rounded upward to six decimal places;
    /// they do not bound unsampled inputs or establish perceptual equivalence.
    Viridis,
    uniform_rgb([
        [0.267, 0.005, 0.329],
        [0.128, 0.407, 0.549],
        [0.204, 0.636, 0.469],
        [0.632, 0.829, 0.195],
        [0.993, 0.906, 0.144],
    ])
}

table_map! {
    /// Nine-control-point approximation of the inferno palette in normalized
    /// sRGB-encoded channel space.
    /// On `t=k/1024` (`k=0..=1024`), absolute RGB error against the Matplotlib
    /// 3.11.2 default 256-entry reference is bounded by `[0.082404, 0.151097, 0.272143]`.
    /// These are measured grid maxima rounded upward to six decimal places;
    /// they do not bound unsampled inputs or establish perceptual equivalence.
    Inferno,
    uniform_rgb([
        [0.001, 0.0, 0.014],
        [0.100, 0.031, 0.184],
        [0.276, 0.044, 0.397],
        [0.478, 0.066, 0.467],
        [0.659, 0.137, 0.432],
        [0.821, 0.268, 0.326],
        [0.937, 0.449, 0.208],
        [0.988, 0.653, 0.118],
        [0.988, 0.880, 0.381],
    ])
}

table_map! {
    /// Nine-control-point approximation of the magma palette in normalized
    /// sRGB-encoded channel space.
    /// On `t=k/1024` (`k=0..=1024`), absolute RGB error against the Matplotlib
    /// 3.11.2 default 256-entry reference is bounded by `[0.051013, 0.083189, 0.072631]`.
    /// These are measured grid maxima rounded upward to six decimal places;
    /// they do not bound unsampled inputs or establish perceptual equivalence.
    Magma,
    uniform_rgb([
        [0.001, 0.0, 0.014],
        [0.118, 0.051, 0.260],
        [0.304, 0.080, 0.437],
        [0.504, 0.119, 0.500],
        [0.689, 0.196, 0.483],
        [0.857, 0.328, 0.422],
        [0.974, 0.524, 0.384],
        [0.998, 0.730, 0.524],
        [0.987, 0.914, 0.764],
    ])
}

table_map! {
    /// Nine-control-point approximation of the turbo palette in normalized
    /// sRGB-encoded channel space.
    /// On `t=k/1024` (`k=0..=1024`), absolute RGB error against the Matplotlib
    /// 3.11.2 default 256-entry reference is bounded by `[0.402869, 0.498381, 0.387017]`.
    /// These are measured grid maxima rounded upward to six decimal places;
    /// they do not bound unsampled inputs or establish perceptual equivalence.
    Turbo,
    #[expect(
        clippy::approx_constant,
        reason = "0.318 is a turbo green control point, not a 1/pi approximation"
    )],
    uniform_rgb([
        [0.190, 0.073, 0.022],
        [0.230, 0.318, 0.545],
        [0.160, 0.519, 0.698],
        [0.214, 0.682, 0.634],
        [0.464, 0.801, 0.455],
        [0.739, 0.872, 0.260],
        [0.945, 0.869, 0.168],
        [0.990, 0.683, 0.085],
        [0.879, 0.314, 0.065],
    ])
}
