use alloc::{string::ToString, vec, vec::Vec};

use super::Rgba8;
use crate::color::Rgba;

/// Reference source-over in exact rationals, rounded half up once.
fn reference_over(src: Rgba8, dst: Rgba8) -> Rgba8 {
    let sa = u64::from(src.a);
    let da = u64::from(dst.a);
    let w = da * (255 - sa);
    let alpha = 255 * sa + w;
    if alpha == 0 {
        return dst;
    }
    let ch = |s: u8, d: u8| {
        let num = 2 * (u64::from(s) * sa * 255 + u64::from(d) * w) + alpha;
        u8::try_from(num / (2 * alpha)).unwrap_or(u8::MAX)
    };
    let a = u8::try_from((2 * alpha + 255) / 510).unwrap_or(u8::MAX);
    Rgba8::rgba(ch(src.r, dst.r), ch(src.g, dst.g), ch(src.b, dst.b), a)
}

#[test]
fn argb_word_round_trips_and_matches_host_order() {
    let color = Rgba8::rgba(0x11, 0x22, 0x33, 0x44);
    assert_eq!(color.to_argb32(), 0x4411_2233);
    assert_eq!(Rgba8::from_argb32(0x4411_2233), color);
    assert_eq!(Rgba8::WHITE.to_argb32(), 0xFFFF_FFFF);
    assert_eq!(Rgba8::BLACK.to_argb32(), 0xFF00_0000);
    for word in [0_u32, 1, 0x8000_0000, 0xDEAD_BEEF, u32::MAX] {
        assert_eq!(Rgba8::from_argb32(word).to_argb32(), word);
    }
}

#[test]
fn hex_parses_every_form_and_rejects_malformed_text() {
    assert_eq!(Rgba8::from_hex("#abc"), Some(Rgba8::rgb(0xAA, 0xBB, 0xCC)));
    assert_eq!(
        Rgba8::from_hex("#abcd"),
        Some(Rgba8::rgba(0xAA, 0xBB, 0xCC, 0xDD))
    );
    assert_eq!(
        Rgba8::from_hex(" #A0B1C2 "),
        Some(Rgba8::rgb(0xA0, 0xB1, 0xC2))
    );
    assert_eq!(
        Rgba8::from_hex("#a0b1c2d3"),
        Some(Rgba8::rgba(0xA0, 0xB1, 0xC2, 0xD3))
    );
    for bad in [
        "",
        "#",
        "#12",
        "#12345",
        "#1234567",
        "#123456789",
        "123",
        "#gggggg",
        "#a€aa",
        "#１２３",
    ] {
        assert_eq!(Rgba8::from_hex(bad), None, "{bad}");
    }
}

#[test]
fn display_round_trips_through_hex() {
    let color = Rgba8::rgba(1, 0xAB, 0xFF, 0x80);
    let text = color.to_string();
    assert_eq!(text, "#01ABFF80");
    assert_eq!(Rgba8::from_hex(&text), Some(color));
}

#[test]
fn over_matches_exact_rational_reference_for_every_alpha_pair() {
    let channels = [0_u8, 1, 37, 127, 128, 200, 254, 255];
    for sa in 0..=255_u8 {
        for da in 0..=255_u8 {
            for (i, &s) in channels.iter().enumerate() {
                let d = channels[(i * 3 + usize::from(sa)) % channels.len()];
                let src = Rgba8::rgba(s, d, s, sa);
                let dst = Rgba8::rgba(d, s, 255 - d, da);
                assert_eq!(
                    src.over(dst),
                    reference_over(src, dst),
                    "{src:?} over {dst:?}"
                );
            }
        }
    }
}

#[test]
fn over_opaque_equals_over_on_opaque_destinations() {
    for sa in 0..=255_u8 {
        for s in [0_u8, 3, 128, 255] {
            for d in 0..=255_u8 {
                let src = Rgba8::rgba(s, 255 - s, s / 2, sa);
                let dst = Rgba8::rgb(d, 255 - d, d / 3);
                assert_eq!(src.over_opaque(dst), src.over(dst));
            }
        }
    }
}

#[test]
fn over_identities() {
    let c = Rgba8::rgba(10, 20, 30, 40);
    assert_eq!(Rgba8::TRANSPARENT.over(c), c);
    assert_eq!(c.with_alpha(255).over(Rgba8::WHITE), c.with_alpha(255));
    assert_eq!(
        Rgba8::TRANSPARENT.over(Rgba8::TRANSPARENT),
        Rgba8::TRANSPARENT
    );
}

#[test]
fn premultiplied_interpolation_hits_endpoints_and_ignores_hidden_color() {
    let from = Rgba8::rgba(255, 0, 0, 255);
    let to = Rgba8::rgba(0, 0, 255, 0);
    assert_eq!(from.interpolate_premultiplied(to, 0, 7), from);
    assert_eq!(from.interpolate_premultiplied(to, 7, 7), Rgba8::TRANSPARENT);
    for n in 0..7 {
        let mid = from.interpolate_premultiplied(to, n, 7);
        assert_eq!((mid.r, mid.g, mid.b), (255, 0, 0));
    }
    let a = Rgba8::rgba(0, 100, 200, 255);
    let b = Rgba8::rgba(200, 100, 0, 255);
    assert_eq!(
        a.interpolate_premultiplied(b, 1, 2),
        Rgba8::rgba(100, 100, 100, 255)
    );
}

#[test]
#[should_panic(expected = "interpolation fraction")]
fn interpolation_rejects_fractions_above_one() {
    let _ = Rgba8::BLACK.interpolate_premultiplied(Rgba8::WHITE, 3, 2);
}

#[test]
fn premultiplied_f64_round_trip_is_exact_for_opaque_and_stable_otherwise() {
    for a in [1_u8, 2, 17, 128, 254, 255] {
        for c in [0_u8, 1, 64, 128, 255] {
            let color = Rgba8::rgba(c, 255 - c, c / 2, a);
            let back = Rgba8::from_premultiplied_f64(color.to_premultiplied_f64());
            assert_eq!(back, color, "{color:?}");
        }
    }
    assert_eq!(
        Rgba8::from_premultiplied_f64([1.0, 1.0, 1.0, 0.0]),
        Rgba8::TRANSPARENT
    );
    assert_eq!(
        Rgba8::from_premultiplied_f64([1.0, 1.0, 1.0, f64::NAN]),
        Rgba8::TRANSPARENT
    );
    assert_eq!(
        Rgba8::from_premultiplied_f64([f64::NAN, 300.0, -4.0, 255.0]),
        Rgba8::rgba(0, 255, 0, 255)
    );
}

#[test]
fn scaled_floors_clamps_and_keeps_alpha() {
    let c = Rgba8::rgba(100, 200, 250, 128);
    assert_eq!(c.scaled(0.0), Rgba8::rgba(0, 0, 0, 128));
    assert_eq!(c.scaled(1.0), c);
    assert_eq!(c.scaled(0.5), Rgba8::rgba(50, 100, 125, 128));
    assert_eq!(c.scaled(10.0), Rgba8::rgba(255, 255, 255, 128));
    assert_eq!(c.scaled(-1.0), Rgba8::rgba(0, 0, 0, 128));
    assert_eq!(c.scaled(f64::NAN), Rgba8::rgba(0, 0, 0, 128));
}

#[test]
fn normalized_conversion_round_trips_every_byte() {
    for value in 0..=255_u8 {
        let color = Rgba8::rgba(value, 255 - value, value, value);
        assert_eq!(Rgba8::from(color.to_normalized()), color);
    }
    let rgba = Rgba::new([0.0, 0.5, 1.0, 1.0]).unwrap_or_else(|_| unreachable!());
    assert_eq!(Rgba8::from(rgba), Rgba8::rgba(0, 128, 255, 255));
}

#[test]
fn byte_buffers_and_pixel_slices_share_one_allocation() {
    let bytes = vec![1_u8, 2, 3, 4, 5, 6, 7, 8];
    let pixels: &[Rgba8] = eunomia::layout::cast_slice(&bytes);
    assert_eq!(pixels, &[Rgba8::rgba(1, 2, 3, 4), Rgba8::rgba(5, 6, 7, 8)]);
}

#[test]
fn premultiplied_rounds_every_channel_alpha_pair_to_nearest() {
    for a in 0..=255_u8 {
        for c in 0..=255_u8 {
            let p = Rgba8::rgba(c, c, c, a).premultiplied();
            let exact = u32::from(c) * u32::from(a);
            let nearest = u8::try_from((2 * exact + 255) / 510).unwrap_or(u8::MAX);
            assert_eq!((p.r, p.a), (nearest, a), "c={c} a={a}");
        }
    }
}

#[test]
fn coverage_scales_alpha_half_up_and_clamps() {
    let c = Rgba8::rgba(1, 2, 3, 200);
    assert_eq!(c.with_coverage(1.0), c);
    assert_eq!(c.with_coverage(0.5), c.with_alpha(100));
    assert_eq!(c.with_coverage(2.0), c);
    assert_eq!(c.with_coverage(-1.0), c.with_alpha(0));
    assert_eq!(c.with_coverage(f64::NAN), c.with_alpha(0));
    assert_eq!(
        Rgba8::rgba(0, 0, 0, 255).with_coverage(0.501_960_784_313_725_5),
        Rgba8::rgba(0, 0, 0, 128)
    );
}

#[test]
fn interpolation_survives_the_full_u32_fraction_range() {
    let a = Rgba8::rgba(0, 255, 10, 255);
    let b = Rgba8::rgba(255, 0, 20, 255);
    let mid = a.interpolate_premultiplied(b, u32::MAX / 2, u32::MAX);
    assert_eq!(mid, Rgba8::rgba(127, 128, 15, 255));
    assert_eq!(a.interpolate_premultiplied(b, u32::MAX, u32::MAX), b);
}

#[test]
fn coverage_rounds_exactly_as_f64_round_for_every_alpha() {
    let reference = |alpha: u8, coverage: f64| {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the saturating cast is the behavior under comparison"
        )]
        let rounded = (f64::from(alpha) * coverage.clamp(0.0, 1.0)).round() as u8;
        rounded
    };
    let mut coverages = vec![0.0, 1.0, -0.25, 1.75, f64::NAN, f64::INFINITY];
    coverages.extend((0..=4096).map(|step| f64::from(step) / 4096.0));
    let base = coverages.len();
    for alpha in 0..=255_u8 {
        // Coverages whose product lands on, just below and just above a half.
        for whole in 0..u16::from(alpha) {
            let half = (f64::from(whole) + 0.5) / f64::from(alpha);
            coverages.extend([half, half.next_down(), half.next_up()]);
        }
        for &coverage in &coverages {
            let color = Rgba8::rgba(9, 99, 199, alpha);
            assert_eq!(
                color.with_coverage(coverage).a,
                reference(alpha, coverage),
                "alpha {alpha} coverage {coverage:e}"
            );
        }
        coverages.truncate(base);
    }
}

/// Metis's eased-transition interpolation before it moved here, kept as the
/// reference the shared law must equal bit for bit.
fn metis_eased(from: Rgba8, to: Rgba8, progress: f64) -> Rgba8 {
    fn mix(from: u8, to: u8, progress: f64) -> u8 {
        let value = f64::from(from) + (f64::from(to) - f64::from(from)) * progress;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "reference cast"
        )]
        let byte = value.round().clamp(0.0, 255.0) as u8;
        byte
    }
    let weight = if from.a == to.a {
        if from.a == 0 {
            return Rgba8::TRANSPARENT;
        }
        progress
    } else {
        let start = (1.0 - progress) * f64::from(from.a);
        let end = progress * f64::from(to.a);
        if start + end == 0.0 {
            return Rgba8::TRANSPARENT;
        }
        end / (start + end)
    };
    Rgba8::rgba(
        mix(from.r, to.r, weight),
        mix(from.g, to.g, weight),
        mix(from.b, to.b, weight),
        mix(from.a, to.a, progress),
    )
}

#[test]
fn real_interpolation_matches_the_metis_eased_law_and_endpoints() {
    let colors = [
        Rgba8::TRANSPARENT,
        Rgba8::rgba(255, 0, 0, 255),
        Rgba8::rgba(0, 0, 255, 0),
        Rgba8::rgba(10, 200, 30, 128),
        Rgba8::rgba(250, 5, 99, 1),
        Rgba8::WHITE,
    ];
    let mut ts: Vec<f64> = (0..=1000).map(|i| f64::from(i) / 1000.0).collect();
    ts.extend([-0.5, 1.5, f64::NAN, 0.5_f64.next_down(), 0.5_f64.next_up()]);
    for &a in &colors {
        for &b in &colors {
            for &t in &ts {
                assert_eq!(
                    a.interpolate_premultiplied_f64(b, t),
                    metis_eased(a, b, t),
                    "{a:?} {b:?} {t}"
                );
            }
            if a.a != 0 {
                assert_eq!(a.interpolate_premultiplied_f64(b, 0.0), a);
            }
            if b.a != 0 {
                assert_eq!(a.interpolate_premultiplied_f64(b, 1.0), b);
            }
        }
    }
}
