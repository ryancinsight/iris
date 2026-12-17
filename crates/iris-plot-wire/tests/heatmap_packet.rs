//! Independent wire-format and scientific rendering regressions.

use aequitas::systems::si::{
    dimensions::Pressure,
    units::{One, Pascal},
};
use consus_core::ParseBudget;
use iris::{
    color::{NamedColorMap, map::Viridis},
    plot::{
        AbscissaLabel, ColorScale, Heatmap, HorizontalAxis, OrdinateLabel, PlotDataError, PlotKind,
        PlotRange, PlotView, PlotViewport, VerticalAxis,
    },
    view::ScalarFieldView,
};
use iris_plot_wire::{HeatmapEncoder, HeatmapPacket, WireError};

const SCALE: ColorScale<'_> =
    ColorScale::of::<Pressure, Pascal>("Pressure", NamedColorMap::Viridis);
const X: [f64; 3] = [1.0, 3.0, 9.0];
const Y: [f64; 2] = [1.0, 3.0];
const BITS: [u64; 6] = [
    0x8000_0000_0000_0000,
    1,
    0x3fe0_0000_0000_0000,
    0x7ff8_1234_5678_9abc,
    0x7ff0_0000_0000_0000,
    0xfff0_0000_0000_0000,
];
const BUDGET: ParseBudget = ParseBudget::new(104, 11, 0);

// Independent literal little-endian fixture. Header, x, y, and field
// are specified separately in the source contract; no encoder calls here.
const REFERENCE: [u8; 104] = [
    0x49, 0x52, 0x49, 0x53, 0x2d, 0x48, 0x4d, 0x01, 0x03, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf0, 0x3f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x40,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x22, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf0, 0x3f,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x08, 0x40, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80,
    0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xe0, 0x3f,
    0xbc, 0x9a, 0x78, 0x56, 0x34, 0x12, 0xf8, 0x7f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf0, 0x7f,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf0, 0xff,
];

fn plot(values: &[f64; 6]) -> PlotView<'_> {
    PlotView::heatmap(
        "slice",
        HorizontalAxis::new::<_, One>("X", &X).expect("x"),
        VerticalAxis::new::<_, One>("Y", &Y).expect("y"),
        ScalarFieldView::new(values, [2, 3]).expect("field"),
        SCALE,
    )
    .expect("plot")
}

#[test]
fn independently_encoded_packet_preserves_all_binary64_bits() {
    let values = BITS.map(f64::from_bits);
    let source = HeatmapEncoder::new(plot(&values), BUDGET).expect("admission");
    assert_eq!(source.byte_len(), REFERENCE.len());
    let mut output = [0_u8; 104];
    source.encode_into(&mut output).expect("encode");
    assert_eq!(output, REFERENCE);
    let packet = HeatmapPacket::new(&REFERENCE, BUDGET).expect("packet");
    assert_eq!(packet.shape(), [2, 3]);
    assert_eq!(packet.scalar_count(), 11);
    let mut storage = [0.0; 11];
    let view = packet
        .decode_into::<_, One, _, One>(&mut storage, "slice", ["X (m)", "Y (m)"], SCALE)
        .expect("decoded plot");
    let PlotKind::Heatmap { x, y, field, .. } = view.kind() else {
        panic!("heatmap");
    };
    assert_eq!(
        x.centers().iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        X.map(f64::to_bits)
    );
    assert_eq!(
        y.centers().iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        Y.map(f64::to_bits)
    );
    assert_eq!(
        field
            .as_slice()
            .iter()
            .map(|v| v.to_bits())
            .collect::<Vec<_>>(),
        BITS
    );
    let mut encoded = [0; 104];
    HeatmapEncoder::new(view, BUDGET)
        .expect("admission")
        .encode_into(&mut encoded)
        .expect("encode");
    assert_eq!(encoded, REFERENCE);
}

#[test]
fn wrong_buffer_sizes_do_not_modify_caller_storage() {
    let values = BITS.map(f64::from_bits);
    let source = HeatmapEncoder::new(plot(&values), BUDGET).expect("admission");
    let mut too_short = [17; 103];
    assert_eq!(
        source.encode_into(&mut too_short),
        Err(WireError::LengthMismatch {
            expected: 104,
            actual: 103
        })
    );
    assert_eq!(too_short, [17; 103]);
    let packet = HeatmapPacket::new(&REFERENCE, BUDGET).expect("packet");
    let mut storage = [17.0; 10];
    assert_eq!(
        packet
            .decode_into::<_, One, _, One>(&mut storage, "slice", ["X", "Y"], SCALE)
            .expect_err("short storage"),
        WireError::LengthMismatch {
            expected: 11,
            actual: 10
        }
    );
    assert_eq!(storage.map(f64::to_bits), [17.0_f64.to_bits(); 10]);
}

#[test]
fn admission_rejects_truncation_trailing_bytes_budget_and_invalid_dimensions() {
    for size in 0..REFERENCE.len() {
        assert!(HeatmapPacket::new(&REFERENCE[..size], BUDGET).is_err());
    }
    let mut trailing = [0; 105];
    trailing[..104].copy_from_slice(&REFERENCE);
    assert_eq!(
        HeatmapPacket::new(&trailing, ParseBudget::new(105, 11, 0)).expect_err("trailing"),
        WireError::LengthMismatch {
            expected: 104,
            actual: 105
        }
    );
    for budget in [ParseBudget::new(103, 11, 0), ParseBudget::new(104, 10, 0)] {
        assert_eq!(
            HeatmapPacket::new(&REFERENCE, budget).expect_err("budget"),
            WireError::BudgetExceeded
        );
    }
    let mut header = REFERENCE;
    header[7] = 2;
    assert_eq!(
        HeatmapPacket::new(&header, BUDGET).expect_err("version"),
        WireError::InvalidHeader
    );
    header = REFERENCE;
    header[8..12].fill(0);
    assert_eq!(
        HeatmapPacket::new(&header, BUDGET).expect_err("zero extent"),
        WireError::InvalidHeader
    );
    header[8..16].fill(255);
    assert_eq!(
        HeatmapPacket::new(&header, BUDGET).expect_err("overflow"),
        WireError::SizeOverflow
    );
    assert_eq!(
        HeatmapEncoder::new(
            PlotView::lines(
                "line",
                AbscissaLabel::<One>::new("X"),
                OrdinateLabel::<One>::new("Y"),
                &[],
            ),
            BUDGET,
        )
        .expect_err("not heatmap"),
        WireError::NotHeatmap
    );
}

#[test]
fn decoded_axis_validation_remains_owned_by_iris() {
    let mut bytes = REFERENCE;
    // Second x center becomes the first x center (not strictly increasing).
    bytes.copy_within(16..24, 24);
    let packet = HeatmapPacket::new(&bytes, BUDGET).expect("structural admission");
    let mut storage = [0.0; 11];
    assert_eq!(
        packet
            .decode_into::<_, One, _, One>(&mut storage, "slice", ["X", "Y"], SCALE)
            .expect_err("invalid axis"),
        WireError::InvalidPlot(PlotDataError::InvalidAxis)
    );
}

fn render(view: &PlotView<'_>) -> [u8; 96] {
    let PlotKind::Heatmap { x, y, field, .. } = view.kind() else {
        panic!("heatmap");
    };
    let heatmap = Heatmap::new(x, y, field, PlotRange::unit()).expect("heatmap");
    let mut pixels = [0; 96];
    heatmap
        .render_rgba8(
            Viridis,
            PlotViewport::identity(),
            [6, 4],
            &mut pixels,
            &mut [None; 6],
        )
        .expect("frame");
    pixels
}

#[test]
fn binary_transport_preserves_rendered_heatmap_pixels() {
    let values = [0.0, 0.25, 0.5, 0.75, 1.0, f64::NAN];
    let original = plot(&values);
    let mut bytes = [0; 104];
    HeatmapEncoder::new(original, BUDGET)
        .expect("encoder")
        .encode_into(&mut bytes)
        .expect("encode");
    let mut storage = [0.0; 11];
    let restored = HeatmapPacket::new(&bytes, BUDGET)
        .expect("packet")
        .decode_into::<_, One, _, One>(&mut storage, "slice", ["X (m)", "Y (m)"], SCALE)
        .expect("view");
    assert_eq!(render(&original), render(&restored));
    let pixels = render(&restored);
    assert_eq!(&pixels[..4], &[94, 201, 98, 255]);
    assert_eq!(&pixels[12..16], &[0; 4]);
    assert_eq!(&pixels[48..52], &[68, 1, 84, 255]);
}
