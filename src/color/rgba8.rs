//! Eight-bit straight-alpha display color and its exact byte laws.
//!
//! [`Rgba8`] is the byte form of [`Rgba`]: red, green, and blue are
//! sRGB-encoded display bytes and alpha is linear opacity, unpremultiplied.
//! It is the one 8-bit color for Atlas raster surfaces (the Metis
//! framebuffer, the Gaia mesh rasterizer, decoded RGBA8 images), so a frame
//! moves between them as a copy with no swizzle and no second definition.
//!
//! The arithmetic here is the reference definition of each law. Hosts may
//! evaluate the same law in wider lanes or over spans, but their output must
//! equal these functions for every input; this module's tests and the hosts'
//! own differential tests hold them to it.

use core::fmt;

use super::Rgba;

/// Four straight (unpremultiplied) byte channels in `r, g, b, a` order.
///
/// The layout is four contiguous bytes with no padding and byte alignment,
/// so an RGBA8 byte buffer and a `[Rgba8]` slice are the same allocation
/// viewed through [`eunomia::layout`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, eunomia::Pod, eunomia::Zeroable)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(C)]
pub struct Rgba8 {
    /// sRGB-encoded red byte.
    pub r: u8,
    /// sRGB-encoded green byte.
    pub g: u8,
    /// sRGB-encoded blue byte.
    pub b: u8,
    /// Linear opacity, from transparent zero to opaque 255.
    pub a: u8,
}

// Byte and pixel views of one allocation rely on exactly four bytes per pixel
// at byte alignment; a field or `repr` change that breaks it fails the build.
const _: () = assert!(size_of::<Rgba8>() == 4 && align_of::<Rgba8>() == 1);

impl Rgba8 {
    /// Opaque black.
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    /// Opaque white.
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    /// Transparent black, the zero value.
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);

    /// Construct explicit straight channels.
    #[must_use]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Construct an opaque color.
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::rgba(r, g, b, 255)
    }

    /// Construct from channels in `r, g, b, a` order.
    #[must_use]
    pub const fn from_array([r, g, b, a]: [u8; 4]) -> Self {
        Self::rgba(r, g, b, a)
    }

    /// The channels in `r, g, b, a` order.
    #[must_use]
    pub const fn to_array(self) -> [u8; 4] {
        [self.r, self.g, self.b, self.a]
    }

    /// The same color with alpha replaced.
    #[must_use]
    pub const fn with_alpha(self, a: u8) -> Self {
        Self::rgba(self.r, self.g, self.b, a)
    }

    /// Reports whether this color replaces whatever it is painted over.
    #[must_use]
    pub const fn is_opaque(self) -> bool {
        self.a == 255
    }

    /// Reports whether painting this color leaves the destination unchanged.
    #[must_use]
    pub const fn is_transparent(self) -> bool {
        self.a == 0
    }

    /// Pack into the host presentation word `0xAARRGGBB`.
    ///
    /// This is the word Atlas raster hosts store per pixel: it equals
    /// `u32::from_be_bytes([a, r, g, b])`, so on a little-endian machine its
    /// bytes in memory are `b, g, r, a`, the order Win32 DIBs, `softbuffer`
    /// and `WebView2` capture expect.
    ///
    /// ```
    /// # use iris::color::Rgba8;
    /// assert_eq!(Rgba8::rgba(0x11, 0x22, 0x33, 0x44).to_argb32(), 0x4411_2233);
    /// ```
    #[must_use]
    pub const fn to_argb32(self) -> u32 {
        u32::from_be_bytes([self.a, self.r, self.g, self.b])
    }

    /// Unpack a host presentation word `0xAARRGGBB`.
    #[must_use]
    pub const fn from_argb32(word: u32) -> Self {
        let [a, r, g, b] = word.to_be_bytes();
        Self::rgba(r, g, b, a)
    }

    /// Parse ASCII `#RGB`, `#RGBA`, `#RRGGBB`, or `#RRGGBBAA`.
    ///
    /// Surrounding ASCII whitespace is ignored. Short forms repeat each digit
    /// (`#f80` is `#ff8800`); a missing alpha is opaque. Any other length,
    /// a missing `#`, or a non-hexadecimal character returns `None`.
    ///
    /// ```
    /// # use iris::color::Rgba8;
    /// assert_eq!(Rgba8::from_hex("#f80"), Some(Rgba8::rgb(255, 136, 0)));
    /// assert_eq!(Rgba8::from_hex("#11223344"), Some(Rgba8::rgba(0x11, 0x22, 0x33, 0x44)));
    /// assert_eq!(Rgba8::from_hex("112233"), None);
    /// ```
    #[must_use]
    pub fn from_hex(value: &str) -> Option<Self> {
        const fn nibble(value: u8) -> Option<u8> {
            match value {
                b'0'..=b'9' => Some(value - b'0'),
                b'a'..=b'f' => Some(value - b'a' + 10),
                b'A'..=b'F' => Some(value - b'A' + 10),
                _ => None,
            }
        }
        fn short(value: u8) -> Option<u8> {
            Some(nibble(value)? * 17)
        }
        fn pair(high: u8, low: u8) -> Option<u8> {
            Some(nibble(high)? * 16 + nibble(low)?)
        }
        let digits = value.trim().strip_prefix('#')?.as_bytes();
        match *digits {
            [r, g, b] => Some(Self::rgb(short(r)?, short(g)?, short(b)?)),
            [r, g, b, a] => Some(Self::rgba(short(r)?, short(g)?, short(b)?, short(a)?)),
            [r, rr, g, gg, b, bb] => Some(Self::rgb(pair(r, rr)?, pair(g, gg)?, pair(b, bb)?)),
            [r, rr, g, gg, b, bb, a, aa] => Some(Self::rgba(
                pair(r, rr)?,
                pair(g, gg)?,
                pair(b, bb)?,
                pair(a, aa)?,
            )),
            _ => None,
        }
    }

    /// The normalized form: each byte divided by 255.
    #[must_use]
    pub fn to_normalized(self) -> Rgba {
        Rgba::from_bytes(self.to_array())
    }

    /// Straight-alpha source-over: `self` painted over `dst`.
    ///
    /// With source alpha `sa`, destination alpha `da` and
    /// `w = da·(255 − sa)`, the result alpha is `round((255·sa + w) / 255)`
    /// and each color channel is
    /// `round((s·sa·255 + d·w) / (255·sa + w))`, where `round` takes exact
    /// halves upward. When both alphas are zero the destination is returned
    /// unchanged, hidden color included, so painting nothing writes nothing.
    /// This is the
    /// Porter–Duff *over* operator evaluated on unassociated channels with one
    /// rounding per channel.
    ///
    /// ```
    /// # use iris::color::Rgba8;
    /// let red = Rgba8::rgba(255, 0, 0, 128);
    /// assert_eq!(red.over(Rgba8::WHITE), Rgba8::rgb(255, 127, 127));
    /// assert_eq!(Rgba8::TRANSPARENT.over(Rgba8::WHITE), Rgba8::WHITE);
    /// ```
    #[must_use]
    #[inline]
    pub const fn over(self, dst: Self) -> Self {
        // Source terms first, ahead of the transparent branch, so a caller
        // compositing one source over many pixels can hoist them.
        let source_alpha = self.a as u32;
        let scaled = source_alpha * 255;
        let inverse_alpha = 255 - source_alpha;
        let dest_weight = dst.a as u32 * inverse_alpha;
        let alpha = scaled + dest_weight;
        if alpha == 0 {
            return dst;
        }
        Self::rgba(
            over_channel(self.r, dst.r, scaled, dest_weight, alpha),
            over_channel(self.g, dst.g, scaled, dest_weight, alpha),
            over_channel(self.b, dst.b, scaled, dest_weight, alpha),
            alpha_byte(alpha),
        )
    }

    /// Straight-alpha source-over onto an opaque destination.
    ///
    /// Equal to [`Self::over`] whenever `dst` is opaque; the denominator is
    /// then the constant `255²`, so hosts can evaluate it in 16-bit lanes as
    /// `(s·sa + d·(255 − sa) + 127) / 255` (both forms equal `q + [k ≥ 128]`
    /// for `t = s·sa + d·(255 − sa) = 255·q + k`).
    #[must_use]
    #[inline]
    pub const fn over_opaque(self, dst: Self) -> Self {
        let source_alpha = self.a as u32;
        let weight = 255 - source_alpha;
        Self::rgb(
            over_opaque_channel(self.r, dst.r, source_alpha, weight),
            over_opaque_channel(self.g, dst.g, source_alpha, weight),
            over_opaque_channel(self.b, dst.b, source_alpha, weight),
        )
    }

    /// The color a fraction `numerator / denominator` of the way to `to`,
    /// interpolated with premultiplied (associated) weights.
    ///
    /// Interpolating premultiplied channels keeps a transparent endpoint from
    /// bleeding its hidden color into the blend. The result is unassociated
    /// exactly, without first rounding alpha: with `p = (d − n)·a₀` and
    /// `q = n·a₁`, each color channel is `round((p·c₀ + q·c₁) / (p + q))`
    /// and alpha is `round((p + q) / d)`, halves rounding upward. Both
    /// endpoints transparent give transparent black.
    ///
    /// The arithmetic is widened to `u64`, where every numerator is below
    /// `2^32·255·256 < 2^48`, so no fraction overflows.
    ///
    /// # Panics
    ///
    /// Panics when `denominator` is zero or `numerator > denominator`.
    ///
    /// ```
    /// # use iris::color::Rgba8;
    /// let from = Rgba8::rgba(255, 0, 0, 255);
    /// let to = Rgba8::rgba(0, 0, 255, 0);
    /// // A transparent endpoint does not tint the blend.
    /// assert_eq!(from.interpolate_premultiplied(to, 1, 2), Rgba8::rgba(255, 0, 0, 128));
    /// ```
    #[must_use]
    #[inline]
    pub fn interpolate_premultiplied(self, to: Self, numerator: u32, denominator: u32) -> Self {
        assert!(
            denominator > 0 && numerator <= denominator,
            "interpolation fraction must lie in [0, 1] with a positive denominator"
        );
        let (numerator, denominator) = (u64::from(numerator), u64::from(denominator));
        let start = (denominator - numerator) * u64::from(self.a);
        let end = numerator * u64::from(to.a);
        let alpha = start + end;
        if alpha == 0 {
            return Self::TRANSPARENT;
        }
        // The quotient of a convex combination of bytes, rounded to nearest,
        // is a byte, so the fallback is unreachable.
        let round = |p: u64, q: u64| u8::try_from((p + q / 2) / q).unwrap_or(u8::MAX);
        let channel = |x: u8, y: u8| round(start * u64::from(x) + end * u64::from(y), alpha);
        Self::rgba(
            channel(self.r, to.r),
            channel(self.g, to.g),
            channel(self.b, to.b),
            round(alpha, denominator),
        )
    }

    /// The color a real fraction `t` of the way to `to`, with premultiplied
    /// (associated) weights, for eased or otherwise non-rational progress.
    ///
    /// Following CSS Color 4 §13.5, the straight color channels move by the
    /// effective weight `w = t·a₁ / ((1 − t)·a₀ + t·a₁)` (or `t` when the
    /// alphas are equal), so a transparent endpoint does not tint the
    /// blend, and alpha moves by `t`. Each channel is `c₀ + (c₁ − c₀)·w`
    /// rounded half away from zero, without first rounding alpha. Both
    /// endpoints transparent give transparent black. `t` outside `[0, 1]`
    /// extrapolates and saturates into `[0, 255]`; NaN gives zero channels.
    ///
    /// For an exact rational fraction use
    /// [`interpolate_premultiplied`](Self::interpolate_premultiplied).
    ///
    /// ```
    /// # use iris::color::Rgba8;
    /// let from = Rgba8::rgba(255, 0, 0, 255);
    /// let to = Rgba8::rgba(0, 0, 255, 0);
    /// assert_eq!(from.interpolate_premultiplied_f64(to, 0.5), Rgba8::rgba(255, 0, 0, 128));
    /// ```
    #[must_use]
    #[inline]
    pub fn interpolate_premultiplied_f64(self, to: Self, t: f64) -> Self {
        let weight = if self.a == to.a {
            if self.a == 0 {
                return Self::TRANSPARENT;
            }
            t
        } else {
            let start = (1.0 - t) * f64::from(self.a);
            let end = t * f64::from(to.a);
            if start + end == 0.0 {
                return Self::TRANSPARENT;
            }
            end / (start + end)
        };
        Self::rgba(
            mix_round(self.r, to.r, weight),
            mix_round(self.g, to.g, weight),
            mix_round(self.b, to.b, weight),
            mix_round(self.a, to.a, t),
        )
    }

    /// Associate the color with its alpha in bytes: each color channel
    /// becomes `round(c·a / 255)`, computed exactly as `(c·a + 127) / 255`;
    /// alpha is unchanged.
    ///
    /// ```
    /// # use iris::color::Rgba8;
    /// assert_eq!(Rgba8::rgba(255, 128, 0, 128).premultiplied(), Rgba8::rgba(128, 64, 0, 128));
    /// ```
    #[must_use]
    pub const fn premultiplied(self) -> Self {
        let alpha = self.a as u32;
        Self::rgba(
            over_opaque_channel(self.r, 0, alpha, 0),
            over_opaque_channel(self.g, 0, alpha, 0),
            over_opaque_channel(self.b, 0, alpha, 0),
            self.a,
        )
    }

    /// Scale this color's alpha by an antialiasing `coverage` clamped to
    /// `[0, 1]`, rounded half up exactly; a NaN coverage gives zero alpha.
    ///
    /// The product lies in `[0, 255]`, so truncating it and comparing the
    /// exact fractional part with one half is round-half-up with no
    /// one-ulp error and no library `round` call per pixel.
    #[must_use]
    #[inline]
    pub fn with_coverage(self, coverage: f64) -> Self {
        let scaled = f64::from(self.a) * coverage.clamp(0.0, 1.0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a clamped coverage times a byte lies in [0, 255]; NaN saturates to 0"
        )]
        let whole = scaled as u8;
        self.with_alpha(whole + u8::from(scaled - f64::from(whole) >= 0.5))
    }

    /// The premultiplied channels `[r·a/255, g·a/255, b·a/255, a]` in `f64`,
    /// unrounded, for interpolation that must not round before it divides.
    #[must_use]
    pub fn to_premultiplied_f64(self) -> [f64; 4] {
        let alpha = f64::from(self.a);
        let scale = alpha / 255.0;
        [
            f64::from(self.r) * scale,
            f64::from(self.g) * scale,
            f64::from(self.b) * scale,
            alpha,
        ]
    }

    /// Round premultiplied `f64` channels back to a straight color.
    ///
    /// The inverse of [`Self::to_premultiplied_f64`] up to rounding: color
    /// channels are divided by `alpha / 255`, then every channel is rounded
    /// half up and saturated into `[0, 255]`. A nonpositive alpha gives
    /// transparent black; NaN channels give zero.
    #[must_use]
    pub fn from_premultiplied_f64(channels: [f64; 4]) -> Self {
        let [red, green, blue, alpha] = channels;
        if alpha.is_nan() || alpha <= 0.0 {
            return Self::TRANSPARENT;
        }
        // Opaque colors are already straight; skipping the division keeps
        // per-pixel gradient evaluation cheap.
        let unscale = if alpha >= 255.0 { 1.0 } else { 255.0 / alpha };
        Self::rgba(
            byte_half_up(red * unscale),
            byte_half_up(green * unscale),
            byte_half_up(blue * unscale),
            byte_half_up(alpha),
        )
    }

    /// Scale the color channels by `factor`, leaving alpha alone.
    ///
    /// Each channel becomes `floor(c·factor)` saturated into `[0, 255]`; a
    /// NaN or nonpositive product gives zero. Alpha is coverage, not
    /// radiance, so a lighting factor never changes it.
    #[must_use]
    pub fn scaled(self, factor: f64) -> Self {
        let scale = |channel: u8| -> u8 {
            let value = f64::from(channel) * factor;
            if value.is_nan() || value <= 0.0 {
                0
            } else if value >= 255.0 {
                255
            } else {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "the value lies in (0, 255) here, so the floor is a byte"
                )]
                let floor = value as u8;
                floor
            }
        };
        Self::rgba(scale(self.r), scale(self.g), scale(self.b), self.a)
    }
}

/// One straight color channel of [`Rgba8::over`]; a convex combination of
/// two bytes, so the quotient is a byte.
#[inline]
#[expect(
    clippy::cast_possible_truncation,
    reason = "a convex combination of two bytes rounded to nearest is a byte"
)]
const fn over_channel(source: u8, dest: u8, scaled: u32, dest_weight: u32, alpha: u32) -> u8 {
    ((source as u32 * scaled + dest as u32 * dest_weight + alpha / 2) / alpha) as u8
}

/// The rounded result alpha of [`Rgba8::over`]: `(alpha + 127) / 255`.
#[inline]
#[expect(
    clippy::cast_possible_truncation,
    reason = "alpha is at most 255·255, so the rounded quotient is at most 255"
)]
const fn alpha_byte(alpha: u32) -> u8 {
    ((alpha + 127) / 255) as u8
}

/// One channel of [`Rgba8::over_opaque`] in the 16-bit-lane form.
#[inline]
#[expect(
    clippy::cast_possible_truncation,
    reason = "(s·a + d·(255 − a) + 127) / 255 is at most 255"
)]
const fn over_opaque_channel(source: u8, dest: u8, alpha: u32, weight: u32) -> u8 {
    ((source as u32 * alpha + dest as u32 * weight + 127) / 255) as u8
}

/// One channel moved `weight` of the way from `from` to `to`, rounded half
/// away from zero and saturated into `[0, 255]`.
#[inline]
fn mix_round(from: u8, to: u8, weight: f64) -> u8 {
    let value = f64::from(from) + (f64::from(to) - f64::from(from)) * weight;
    // `f64::round` needs `std`; for the clamped range it equals truncating
    // and comparing the exact fractional part with one half. Values at or
    // below zero (and NaN) round or clamp to zero, values at or above 255 to
    // 255.
    if value.is_nan() || value <= 0.0 {
        return 0;
    }
    if value >= 255.0 {
        return 255;
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the value lies in (0, 255) here"
    )]
    let whole = value as u8;
    whole + u8::from(value - f64::from(whole) >= 0.5)
}

/// Round a channel half up to a byte, saturating at both ends.
///
/// Public as [`quantize_half_up`].
///
/// Adding one half and truncating matches `f64::round` on nonnegative values
/// except within one ulp below a half, and avoids the library call `round`
/// lowers to on baseline x86-64. The saturating float-to-integer cast clamps
/// negative values and NaN to zero and large values to 255.
#[inline]
fn byte_half_up(value: f64) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the float-to-integer cast saturates into [0, 255] by definition"
    )]
    let byte = (value + 0.5) as u8;
    byte
}

/// Round a nonnegative byte-scaled value half up to a byte, saturating into
/// `[0, 255]`; NaN gives zero.
///
/// This is the quantizer [`Rgba8::from_premultiplied_f64`] uses, exposed
/// so host span kernels round identically. ([`Rgba8::with_coverage`]
/// rounds its exact product with an exact half comparison instead, which
/// differs from this only within one ulp below a half.)
#[must_use]
#[inline]
pub fn quantize_half_up(value: f64) -> u8 {
    byte_half_up(value)
}

impl From<Rgba> for Rgba8 {
    /// Quantize with [`Rgba::to_rgba8`].
    fn from(color: Rgba) -> Self {
        Self::from_array(color.to_rgba8())
    }
}

impl From<[u8; 4]> for Rgba8 {
    fn from(channels: [u8; 4]) -> Self {
        Self::from_array(channels)
    }
}

impl From<Rgba8> for [u8; 4] {
    fn from(color: Rgba8) -> Self {
        color.to_array()
    }
}

impl fmt::Display for Rgba8 {
    /// Upper-case `#RRGGBBAA`, which [`Rgba8::from_hex`] reads back.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "#{:02X}{:02X}{:02X}{:02X}",
            self.r, self.g, self.b, self.a
        )
    }
}

#[cfg(test)]
mod tests;
