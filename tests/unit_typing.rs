//! Typed views reproduce the raw display numbers and aequitas conversions.

use core::ptr;

use aequitas::systems::si::{
    dimensions::{Length as L, Pressure},
    quantities::{Length, Pressure as PressureQuantity},
    units::{Degree, Meter, Millimeter, Pascal, Radian},
};
use iris::{
    plot::{
        Heatmap, HorizontalAxis, LineDomain, Pitch, ScatterCamera, ScatterDomain, VerticalAxis, Yaw,
    },
    view::{
        Abscissa, Axis, FieldGeometry, FieldOrigin, Ordinate, PositionedField, SampleSpacing,
        ScalarFieldView, SeriesView, Unitless, write_in_axis_unit,
    },
};

struct ReferenceBackend;

impl ReferenceBackend {
    fn sample<'a, T, const D: usize>(
        field: &'a ScalarFieldView<'_, T, D>,
        index: [usize; D],
    ) -> Option<&'a T> {
        field.value_at(index)
    }
}

#[test]
fn series_readback_matches_aequitas_and_the_original_si_numbers() {
    let metres = [0.010_f64, 0.020, 0.030];
    let pascals = [1.0e5_f64, 2.0e5, 3.0e5];
    let depth = metres.map(Length::from_unit::<Meter>);
    let pressure = pascals.map(PressureQuantity::from_unit::<Pascal>);
    let labeled = SeriesView::new("p", &depth, &pressure)
        .expect("pairs")
        .with_axes(
            Abscissa(Axis::<Meter>::of::<L>("Depth")),
            Ordinate(Axis::<Pascal>::of::<Pressure>("Pressure")),
        );
    let mut x_display = [0.0; 3];
    let mut y_display = [0.0; 3];
    assert!(labeled.write_display(&mut x_display, &mut y_display));
    assert_eq!(x_display.map(f64::to_bits), metres.map(f64::to_bits));
    assert_eq!(y_display.map(f64::to_bits), pascals.map(f64::to_bits));

    let millimetres = SeriesView::new("p", &depth, &pressure)
        .expect("pairs")
        .with_axes(
            Abscissa(Axis::<Millimeter>::of::<L>("Depth")),
            Ordinate(Axis::<Pascal>::of::<Pressure>("Pressure")),
        );
    let read = millimetres
        .coordinates_in_axis_unit()
        .map(f64::to_bits)
        .collect::<Vec<_>>();
    let expected = depth.map(|value| value.in_unit::<Millimeter>().to_bits());
    assert_eq!(read, expected);
    assert_ne!(read[0], metres[0].to_bits());

    let typed = [SeriesView::new("p", &x_display, &y_display).expect("display")];
    let raw = [SeriesView::new("p", &metres, &pascals).expect("raw")];
    let typed_bounds = LineDomain::from_series(&typed)
        .ranges()
        .map(|range| range.bounds().map(f64::to_bits));
    let raw_bounds = LineDomain::from_series(&raw)
        .ranges()
        .map(|range| range.bounds().map(f64::to_bits));
    assert_eq!(typed_bounds, raw_bounds);
}

#[test]
fn unitless_display_copy_preserves_signed_zero_and_nan_payload() {
    let values = [-0.0_f64, f64::from_bits(0x7ff8_1234_5678_9abc)];
    let mut out = [0.0; 2];
    assert!(write_in_axis_unit::<_, Unitless>(&values, &mut out));
    assert_eq!(out.map(f64::to_bits), values.map(f64::to_bits));
    assert!(!write_in_axis_unit::<_, Unitless>(&values, &mut [0.0; 1]));
    assert_eq!(out[0].to_bits(), (-0.0_f64).to_bits());
}

#[test]
fn field_geometry_uses_aequitas_length_arithmetic() {
    let geometry = FieldGeometry::new(
        SampleSpacing {
            components: [
                Length::from_unit::<Millimeter>(2.0_f64),
                Length::from_unit::<Meter>(0.5_f64),
            ],
        },
        FieldOrigin {
            components: [
                Length::from_unit::<Meter>(1.0_f64),
                Length::from_unit::<Meter>(-1.0_f64),
            ],
        },
    );
    let coordinate = geometry.coordinate([3, 4]).expect("index fits");
    let expected_x =
        Length::from_unit::<Meter>(1.0_f64) + Length::from_unit::<Millimeter>(2.0_f64) * 3.0_f64;
    let expected_y =
        Length::from_unit::<Meter>(-1.0_f64) + Length::from_unit::<Meter>(0.5_f64) * 4.0_f64;
    assert_eq!(
        coordinate[0].in_unit::<Meter>().to_bits(),
        expected_x.in_unit::<Meter>().to_bits()
    );
    assert_eq!(
        coordinate[1].in_unit::<Meter>().to_bits(),
        expected_y.in_unit::<Meter>().to_bits()
    );
    let past_u32 = usize::try_from(u32::MAX).expect("host width") + 1;
    assert!(geometry.coordinate([past_u32, 0]).is_none());
}

#[test]
fn f32_coordinate_accepts_exact_integers_through_2_pow_24() {
    let geometry = FieldGeometry::new(
        SampleSpacing {
            components: [Length::from_unit::<Meter>(1.0_f32)],
        },
        FieldOrigin {
            components: [Length::from_unit::<Meter>(0.0_f32)],
        },
    );
    let above_u16 = usize::from(u16::MAX) + 1;
    let exact_limit = 1_usize << 24;
    let at_u16 = geometry
        .coordinate([above_u16])
        .expect("65536 is an exact f32");
    let at_limit = geometry
        .coordinate([exact_limit])
        .expect("2^24 is an exact f32");
    assert_eq!(
        at_u16[0].in_unit::<Meter>().to_bits(),
        65_536.0_f32.to_bits()
    );
    assert_eq!(
        at_limit[0].in_unit::<Meter>().to_bits(),
        16_777_216.0_f32.to_bits()
    );
    assert!(geometry.coordinate([exact_limit + 1]).is_none());
}

#[test]
fn reference_backend_reads_c_order_and_heatmap_uses_that_address() {
    let values = [10_u16, 11, 12, 20, 21, 22];
    let field = ScalarFieldView::new(&values, [2, 3]).expect("shape");
    assert_eq!(ReferenceBackend::sample(&field, [0, 2]), Some(&12));
    assert_eq!(ReferenceBackend::sample(&field, [1, 0]), Some(&20));
    assert_eq!(ReferenceBackend::sample(&field, [1, 2]), Some(&22));
    let row = 1_usize;
    let column = 2_usize;
    let columns = field.extents()[1];
    assert_eq!(
        ScalarFieldView::<u16, 2>::linear_offset(field.extents(), [row, column]),
        Some(row * columns + column)
    );

    let samples = [0.0_f64, 0.25, 0.5, 0.75, 1.0, f64::NAN];
    let heat = ScalarFieldView::new(&samples, [2, 3]).expect("field");
    let heatmap = Heatmap::new(
        HorizontalAxis::new::<L, Meter>("x", &[1.0, 3.0, 9.0]).expect("x"),
        VerticalAxis::new::<L, Meter>("y", &[1.0, 3.0]).expect("y"),
        heat,
        iris::plot::PlotRange::unit(),
    )
    .expect("heatmap");
    let sample = heatmap
        .sample(iris::plot::PlotViewport::identity(), [0.25, 0.25])
        .expect("cell");
    assert_eq!([sample.row, sample.column], [0, 1]);
    assert_eq!(
        sample.value.map(f64::to_bits),
        heat.value_at([sample.row, sample.column])
            .filter(|value| value.is_finite())
            .map(|value| value.to_bits())
    );

    let positioned: PositionedField<'_, f64, 2, f64> = heat.with_geometry(FieldGeometry::new(
        SampleSpacing {
            components: [
                Length::from_unit::<Meter>(1.0_f64),
                Length::from_unit::<Meter>(1.0_f64),
            ],
        },
        FieldOrigin {
            components: [
                Length::from_unit::<Meter>(0.0_f64),
                Length::from_unit::<Meter>(0.0_f64),
            ],
        },
    ));
    assert!(ptr::eq(positioned.field().as_slice(), samples.as_slice()));
    assert_eq!(
        positioned.value_at([1, 2]).map(|value| value.to_bits()),
        Some(samples[5].to_bits())
    );
}

#[test]
fn scatter_quantities_match_display_points_after_aequitas_conversion() {
    let raw = [[0.0_f64, 0.0, 0.0], [8.0, 4.0, 2.0]];
    let metres = raw.map(|point| point.map(Length::from_unit::<Meter>));
    let typed = ScatterDomain::from_quantities::<_, Meter>(&metres).expect("metres");
    let display = ScatterDomain::from_display_points::<L, Meter>(&raw).expect("display");
    assert_eq!(
        typed.relative_spans().map(f64::to_bits),
        display.relative_spans().map(f64::to_bits)
    );
    assert_eq!(
        typed.bounds().map(|bound| bound.map(f64::to_bits)),
        display.bounds().map(|bound| bound.map(f64::to_bits))
    );

    let millimetres = raw.map(|point| point.map(Length::from_unit::<Millimeter>));
    let converted = millimetres.map(|point| point.map(|value| value.in_unit::<Meter>()));
    let from_quantity = ScatterDomain::from_quantities::<_, Meter>(&millimetres).expect("mm");
    let from_converted =
        ScatterDomain::from_display_points::<L, Meter>(&converted).expect("converted");
    assert_eq!(
        from_quantity.bounds().map(|bound| bound.map(f64::to_bits)),
        from_converted.bounds().map(|bound| bound.map(f64::to_bits))
    );
    let in_millimetres =
        ScatterDomain::from_quantities::<_, Millimeter>(&millimetres).expect("mm unit");
    let raw_millimetres =
        ScatterDomain::from_display_points::<L, Millimeter>(&raw).expect("raw mm");
    assert_eq!(
        in_millimetres.relative_spans().map(f64::to_bits),
        raw_millimetres.relative_spans().map(f64::to_bits)
    );
}

#[test]
fn camera_degree_projection_matches_the_radian_trig_path() {
    let yaw = aequitas::systems::si::quantities::Angle::from_unit::<Degree>(90.0_f64);
    let radians = yaw.in_unit::<Radian>();
    let (sine, cosine) = radians.sin_cos();
    let typed = ScatterCamera::from_angle_quantities(
        Yaw { angle: yaw },
        Pitch {
            angle: aequitas::systems::si::quantities::Angle::from_unit::<Radian>(0.0_f64),
        },
        [50.0; 2],
        80.0,
    )
    .expect("yaw");
    let trig =
        ScatterCamera::from_sin_cos([sine, cosine], [0.0, 1.0], [50.0; 2], 80.0).expect("trig");
    let domain =
        ScatterDomain::from_display_points::<L, Meter>(&[[-1.0; 3], [1.0; 3]]).expect("domain");
    let point = [1.0, -1.0, 1.0];
    assert_eq!(
        typed.project(domain, 0, point),
        trig.project(domain, 0, point)
    );
}
