//! Independent byte and source-order fixtures for the plot wire adapters.

use aequitas::systems::si::{
    dimensions::Pressure,
    units::{One, Pascal, Second},
};
use consus_core::ParseBudget;
use iris::{
    color::{NamedColorMap, Rgba},
    plot::{
        AbscissaLabel, ColorScale, MarkerStyle, OrdinateLabel, PlotKind, PlotView, ScatterX,
        ScatterY, ScatterZ,
    },
    view::SeriesView,
};
use iris_plot_wire::{
    LineEncoder, LinePacket, ScatterEncoder, ScatterPacket, ScatterStyle, WireError,
};

const BUDGET: ParseBudget = ParseBudget::new(1024, 64, 0);
const SCALE: ColorScale<'_> =
    ColorScale::of::<Pressure, Pascal>("Pressure", NamedColorMap::Viridis);
const LINE: [u8; 76] = [
    0x49, 0x52, 0x49, 0x53, 0x2d, 0x4c, 0x4e, 0x01, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0xf0, 0x3f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x80, 0xbc, 0x9a, 0x78, 0x56, 0x34, 0x12, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf0, 0x7f,
];
const SCATTER: [u8; 80] = [
    0x49, 0x52, 0x49, 0x53, 0x2d, 0x53, 0x43, 0x01, 0x02, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf0, 0x3f,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80,
    0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf0, 0xff,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xe0, 0x3f, 0xbc, 0x9a, 0x78, 0x56, 0x34, 0x12, 0xf8, 0x7f,
];

#[test]
fn ragged_line_packet_matches_independent_bytes_and_preserves_pairs() {
    let x = [1.0, 2.0];
    let y = [-0.0, f64::from_bits(0x7ff8_1234_5678_9abc)];
    let tiny = [f64::from_bits(1)];
    let infinite = [f64::INFINITY];
    let series = [
        SeriesView::new("first", &x, &y).expect("pairs"),
        SeriesView::new("empty", &[], &[]).expect("empty"),
        SeriesView::new("last", &tiny, &infinite).expect("pairs"),
    ];
    let view = PlotView::lines(
        "series",
        AbscissaLabel::<Second>::new("Time"),
        OrdinateLabel::<Pascal>::new::<Pressure>("Pressure"),
        &series,
    );
    let encoder = LineEncoder::new(view, BUDGET).expect("encoder");
    assert_eq!(encoder.byte_len(), LINE.len());
    let mut bytes = [0; 76];
    encoder.encode_into(&mut bytes).expect("encode");
    assert_eq!(bytes, LINE);

    let packet = LinePacket::new(&LINE, BUDGET).expect("packet");
    assert_eq!(packet.series_count(), 3);
    assert_eq!(packet.scalar_count(), 6);
    let mut storage = [0.0; 6];
    let decoded = packet.decode_into(&mut storage).expect("decode");
    assert!(decoded.series(&["missing"]).is_none());
    let names = ["first", "empty", "last"];
    let restored: Vec<_> = decoded.series(&names).expect("names").collect();
    for (actual, expected) in restored.iter().zip(&series) {
        assert_eq!(actual.name(), expected.name());
        assert_eq!(
            actual
                .coordinates()
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            expected
                .coordinates()
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>()
        );
        assert_eq!(
            actual
                .samples()
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>(),
            expected
                .samples()
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>()
        );
    }
    let restored_view = PlotView::lines(
        "series",
        AbscissaLabel::<Second>::new("Time"),
        OrdinateLabel::<Pascal>::new::<Pressure>("Pressure"),
        &restored,
    );
    LineEncoder::new(restored_view, BUDGET)
        .expect("encoder")
        .encode_into(&mut bytes)
        .expect("encode");
    assert_eq!(bytes, LINE);
}

#[test]
fn scatter_packet_matches_independent_bytes_and_preserves_original_indices() {
    let points = [
        [0.0, 1.0, 2.0],
        [-0.0, f64::from_bits(1), f64::NEG_INFINITY],
    ];
    let values = [0.5, f64::from_bits(0x7ff8_1234_5678_9abc)];
    let view = PlotView::scatter(
        "points",
        ScatterX::<One>::new("X"),
        ScatterY::<One>::new("Y"),
        ScatterZ::<One>::new("Z"),
        &points,
        MarkerStyle::Scaled {
            values: &values,
            scale: SCALE,
            radius: 3,
        },
    )
    .expect("view");
    let encoder = ScatterEncoder::new(view, BUDGET).expect("encoder");
    assert_eq!(encoder.byte_len(), SCATTER.len());
    let mut bytes = [0; 80];
    encoder.encode_into(&mut bytes).expect("encode");
    assert_eq!(bytes, SCATTER);
    let packet = ScatterPacket::new(&SCATTER, BUDGET).expect("packet");
    assert_eq!(packet.point_count(), 2);
    assert_eq!(packet.color_count(), 2);
    assert!(packet.is_scaled());
    let mut restored_points = [[0.0; 3]; 2];
    let mut restored_values = [0.0; 2];
    let view = packet
        .decode_into::<_, One>(
            &mut restored_points,
            &mut restored_values,
            "points",
            ["X", "Y", "Z"],
            ScatterStyle::Scaled {
                scale: SCALE,
                radius: 3,
            },
        )
        .expect("decoded view");
    let PlotKind::Scatter {
        points: actual,
        style,
        ..
    } = view.kind()
    else {
        panic!("scatter");
    };
    assert_eq!(
        actual
            .as_flattened()
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<_>>(),
        points
            .as_flattened()
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<_>>()
    );
    let MarkerStyle::Scaled {
        values: actual,
        radius,
        ..
    } = style
    else {
        panic!("scaled");
    };
    assert_eq!(radius, 3);
    assert_eq!(
        actual.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        values.map(f64::to_bits)
    );
    ScatterEncoder::new(view, BUDGET)
        .expect("encoder")
        .encode_into(&mut bytes)
        .expect("encode");
    assert_eq!(bytes, SCATTER);
}

#[test]
fn malformed_lengths_flags_and_budgets_do_not_admit_partial_packets() {
    for length in 0..LINE.len() {
        assert!(LinePacket::new(&LINE[..length], BUDGET).is_err());
    }
    for length in 0..SCATTER.len() {
        assert!(ScatterPacket::new(&SCATTER[..length], BUDGET).is_err());
    }
    let mut line = LINE;
    line[12] = 1;
    assert_eq!(
        LinePacket::new(&line, BUDGET).expect_err("reserved"),
        WireError::InvalidHeader
    );
    line = LINE;
    line[16..20].fill(255);
    assert!(LinePacket::new(&line, BUDGET).is_err());
    let mut scatter = SCATTER;
    scatter[12] = 2;
    assert_eq!(
        ScatterPacket::new(&scatter, BUDGET).expect_err("flag"),
        WireError::InvalidHeader
    );
    assert!(LinePacket::new(&LINE, ParseBudget::new(75, 64, 0)).is_err());
    assert!(LinePacket::new(&LINE, ParseBudget::new(76, 2, 0)).is_err());
    assert!(ScatterPacket::new(&SCATTER, ParseBudget::new(79, 64, 0)).is_err());
    assert!(ScatterPacket::new(&SCATTER, ParseBudget::new(80, 7, 0)).is_err());
    let mut trailing = LINE.to_vec();
    trailing.push(0);
    assert!(LinePacket::new(&trailing, BUDGET).is_err());
    let mut trailing = SCATTER.to_vec();
    trailing.push(0);
    assert!(ScatterPacket::new(&trailing, BUDGET).is_err());
}

#[test]
fn wrong_target_or_style_leaves_caller_storage_unchanged() {
    let line = LinePacket::new(&LINE, BUDGET).expect("packet");
    let mut short = [17.0; 5];
    assert!(line.decode_into(&mut short).is_err());
    assert_eq!(short.map(f64::to_bits), [17.0_f64.to_bits(); 5]);

    let scatter = ScatterPacket::new(&SCATTER, BUDGET).expect("packet");
    let mut points = [[17.0; 3]; 2];
    let mut values = [17.0; 2];
    let solid = ScatterStyle::Solid {
        color: Rgba::new([1.0; 4]).expect("color"),
        radius: 3,
    };
    assert_eq!(
        scatter
            .decode_into::<_, One>(&mut points, &mut values, "points", ["X", "Y", "Z"], solid)
            .expect_err("metadata mismatch"),
        WireError::StyleMismatch
    );
    assert_eq!(
        points.map(|p| p.map(f64::to_bits)),
        [[17.0_f64.to_bits(); 3]; 2]
    );
    assert_eq!(values.map(f64::to_bits), [17.0_f64.to_bits(); 2]);
}

#[test]
fn empty_scatter_retains_the_scalar_style_flag_and_empty_line_is_valid() {
    for style in [
        MarkerStyle::Solid {
            color: Rgba::new([1.0; 4]).expect("color"),
            radius: 1,
        },
        MarkerStyle::Scaled {
            values: &[],
            scale: SCALE,
            radius: 1,
        },
    ] {
        let view = PlotView::scatter(
            "empty",
            ScatterX::<One>::new("X"),
            ScatterY::<One>::new("Y"),
            ScatterZ::<One>::new("Z"),
            &[],
            style,
        )
        .expect("empty");
        let mut bytes = [0; 16];
        ScatterEncoder::new(view, BUDGET)
            .expect("encoder")
            .encode_into(&mut bytes)
            .expect("encode");
        let packet = ScatterPacket::new(&bytes, BUDGET).expect("packet");
        assert_eq!(packet.point_count(), 0);
        assert_eq!(packet.color_count(), 0);
        assert_eq!(
            packet.is_scaled(),
            matches!(style, MarkerStyle::Scaled { .. })
        );
    }
    let mut bytes = [0; 16];
    LineEncoder::new(
        PlotView::lines(
            "empty",
            AbscissaLabel::<One>::new("X"),
            OrdinateLabel::<One>::new("Y"),
            &[],
        ),
        BUDGET,
    )
    .expect("encoder")
    .encode_into(&mut bytes)
    .expect("encode");
    let packet = LinePacket::new(&bytes, BUDGET).expect("packet");
    assert_eq!(packet.series_count(), 0);
    let mut storage = [];
    let decoded = packet.decode_into(&mut storage).expect("decode");
    assert_eq!(decoded.series(&[]).expect("names").len(), 0);
}
