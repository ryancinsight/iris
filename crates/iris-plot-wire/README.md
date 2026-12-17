# Binary scientific plot transport

Iris owns scientific model admission and visualization laws; Consus owns
byte-order codecs and parsing budgets. The `iris-plot-wire` adapter owns the versioned numeric plot transport
envelopes. It is deliberately not a new production storage provider.
The initial 0.1.0 release is intended for native and WASM consumer leaves;
registry availability must be confirmed separately from repository merges.

```toml
iris = { package = "iris-viz", version = "0.3.0", default-features = false }
iris-plot-wire = "0.2.0"
```

The format version is independent of the crate version. All v1 packet bytes
remain unchanged. Decode constructors now name the aequitas unit of the
decoded `f64` values; the numeric envelope does not carry that unit.

## Heatmap packet version 1

All integers and f64 values are little endian. No native struct layout,
padding, alignment assumptions, JSON floating-point conversion, derived
edges, or precomputed color pixels are encoded.

| Byte offset | Size | Field |
| --- | ---: | --- |
| 0 | 8 | ASCII IRIS-HM followed by version byte 1 |
| 8 | 4 | Horizontal center count, positive u32 |
| 12 | 4 | Vertical center count, positive u32 |
| 16 | 8 × width | Horizontal f64 center array |
| 16 + 8 × width | 8 × height | Vertical f64 center array |
| 16 + 8 × (width + height) | 8 × width × height | Row-major f64 scalar field |

Numeric packet size is exactly 16 + 8 × (width + height + width × height).
The source field shape is [height, width], with row zero at the bottom of
the scientific plot. The output renderer still owns its pixel orientation.
Every IEEE binary64 bit pattern is preserved in the numeric arrays.
Only finite strictly increasing axes with representable boundaries are
admitted by the shared Iris view after decode.

Labels, title, caller display units and palette selection are carried by the
consumer's metadata rather than duplicated inside the numeric packet.
The packet does not authenticate metadata or the payload. Its structural
admission checks version, positive dimensions, checked arithmetic, Consus
element/byte budgets and exact input length before requesting typed storage.
The caller owns the memory allocation and must separately budget transport
bytes, typed storage, metadata, and rendered pixels together. Malformed
lengths do not change output storage; semantically invalid axes can be
detected after decoded storage is filled.

## Line packet version 1

The magic is ASCII IRIS-LN followed by byte 1. At offset 8 is a u32
series count; offset 12 contains a reserved u32 which must be zero.
Then one u32 pair count per series, in source order. The remaining
payload stores x values followed by y values for each series, in that
same order. All counts and f64 scalars are little endian. Empty series
and an empty series collection are legal. Names remain caller metadata.

The decoder checks the length table before scanning it, the aggregate
scalar count, the full byte budget, and exact packet length. It decodes
once to caller-owned numeric storage and yields borrowed SeriesView
descriptors in a single pass. A caller-owned descriptor array feeds the
shared PlotView::lines model.

## Scatter packet version 1

The magic is ASCII IRIS-SC followed by byte 1. At offset 8 is a u32
point count. Offset 12 is a u32 flag: zero means solid coloring, one
means scalar coloring. Then point-count interleaved xyz binary64 records,
followed by point-count binary64 color values only for flag one.
The decoder uses caller-owned point and scalar arrays, checks metadata
style agreement before writing, and delegates marker validation to Iris.
The style flag is preserved even for an empty point cloud.

## Qualification

The tests include a fixed independent byte fixture with negative zero,
subnormal, finite, noncanonical NaN payload and both infinities; every
truncation of that fixture; trailing bytes; resource limits; collapsed axes;
and exact pixel comparison before and after transport. Native and browser
WASM builds must pass. The adapter does not yet embed bytes in standalone
HTML or execute its decoder in a browser. Independent line and scatter
fixtures additionally check ragged ordering, empty series and marker style,
missing values, exact scalar bits, and malformed lengths. A later renderer leaf will consume the same PlotView
returned by the packet rather than recreating the plot model.
