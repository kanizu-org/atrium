# Spec: Read and write WKB geometry

Every implementation in this comparison follows this page. It specifies the wire format, public data model, validation rules, and error cases so that differences in score reflect the language rather than a different task.

## Scope

Decode and encode **OGC Well-Known Binary (WKB)** geometry covering:

- All seven Simple Feature types: `Point` (1), `LineString` (2), `Polygon` (3), `MultiPoint` (4), `MultiLineString` (5), `MultiPolygon` (6), and `GeometryCollection` (7).
- Both byte orders: `BigEndian` (`0`, XDR) and `LittleEndian` (`1`, NDR).
- All four coordinate dimensions: `Xy` (2D), `Xyz` (3D), `Xym` (2D+M), and `Xyzm` (3D+M).
- Both type-code styles when reading and writing:
  - **ISO** (ISO/IEC 13249-3 / OGC SFA 1.2): `base + 0` (`Xy`), `base + 1000` (`Xyz`), `base + 2000` (`Xym`), `base + 3000` (`Xyzm`).
  - **Extended** (PostGIS EWKB): `base | (Z ? 0x8000_0000 : 0) | (M ? 0x4000_0000 : 0) | (SRID ? 0x2000_0000 : 0)`.
- Optional SRID (`u32`): kept on `WkbGeometry` when read and never dropped silently when written.
- Empty geometries in all seven types.

Validity of geometry topology (self-intersections, unclosed rings, winding order) is explicitly out of scope.

## Data model

- `Dimensions`: `Xy`, `Xyz`, `Xym`, `Xyzm`.
- `Coord { x: f64, y: f64, z: f64, m: f64 }`: unused ordinates are `0.0` (`z = 0.0` for `Xy`/`Xym`; `m = 0.0` for `Xy`/`Xyz`). All active ordinates are preserved bit-for-bit (including `-0.0`, subnormals, and infinities).
- `ByteOrder`: `BigEndian`, `LittleEndian`.
- `WkbFlavor`: `Iso`, `Extended`.
- `WkbWriteOptions { byte_order: ByteOrder, flavor: WkbFlavor }`: caller explicitly chooses both.
- `WkbGeometry { dims: Dimensions, srid: Option<u32>, shape: WkbShape }`.
- `WkbShape`:
  - `Point(Option<Coord>)` — `None` is an empty point.
  - `LineString(Vec<Coord>)` — empty list is an empty line string.
  - `Polygon(Vec<Vec<Coord>>)` — empty ring list is an empty polygon.
  - `MultiPoint(Vec<Option<Coord>>)` — each member is a `Point` (`None` for empty point).
  - `MultiLineString(Vec<Vec<Coord>>)` — each member is a `LineString`.
  - `MultiPolygon(Vec<Vec<Vec<Coord>>>)` — each member is a `Polygon`.
  - `GeometryCollection(Vec<WkbGeometry>)` — members may be any of the seven types and any `Dimensions`.

## Functions

- `read_wkb(bytes: &[u8]) -> Result<WkbGeometry, WkbError>` (Blood: `read_wkb(bytes: [u8]) -> WkbGeometry fails { WkbError }`).
- `write_wkb(geom: &WkbGeometry, options: WkbWriteOptions) -> Result<Vec<u8>, WkbError>` (Blood: `write_wkb(geom: WkbGeometry, options: WkbWriteOptions) -> Vec<u8> fails { WkbError }`).

## Reading rules

1. **Header:**
   - Read 1 byte for byte order: `0` = `BigEndian`, `1` = `LittleEndian`, anything else = `InvalidByteOrder { value }`.
   - Read 4-byte `u32` type code in that byte order.
   - Let `flags = code & 0xF000_0000` and `iso = code & 0x0FFF_FFFF`.
   - If `flags & 0x1000_0000 != 0`, fail `UnknownGeometryType { code }`.
   - Decode ISO offset: `iso / 1000` must be `0` (`Xy`), `1` (`Xyz`), `2` (`Xym`), or `3` (`Xyzm`); otherwise fail `UnknownGeometryType { code }`.
   - Let `base = iso % 1000`. If `base < 1 || base > 7`, fail `UnknownGeometryType { code }`.
   - If `(flags & 0xC000_0000) != 0 && iso >= 1000`, fail `UnknownGeometryType { code }` (mixing EWKB Z/M flags with ISO dimension offset is invalid).
   - Dimensions are `(iso_z || (flags & 0x8000_0000) != 0, iso_m || (flags & 0x4000_0000) != 0)`.
   - If `(flags & 0x2000_0000) != 0`, read a 4-byte `u32` SRID in the header's byte order (`srid = Some(v)`); otherwise `srid = None`.
2. **Empty points and NaN:**
   - A `Point` reads `k` IEEE 754 `f64` ordinates (`k = 2, 3, 4`).
   - If **all** `k` active ordinates are `NaN`, decode as `None` (empty point).
   - Otherwise decode as `Some(Coord)`, keeping every active ordinate to the exact bit.
3. **Untrusted counts (anti-OOM):**
   - Before allocating any `Vec` for a `u32` count `n`, verify `n <= remaining_bytes / min_bytes_per_item`:
     - Coordinate: `8 * dims_count` bytes (`16`, `24`, or `32`).
     - Polygon ring: at least `4` bytes (`numPoints`).
     - `MultiPoint` member: `5 + 8 * dims_count` bytes (`21`, `29`, or `37`).
     - `MultiLineString`, `MultiPolygon`, or `GeometryCollection` member: at least `9` bytes (1 byte order + 4 type + 4 count).
   - If `n` exceeds this bound, fail `UnexpectedEnd` immediately without allocating `n` elements.
4. **Member consistency:**
   - Each member of `MultiPoint`, `MultiLineString`, or `MultiPolygon` has its own WKB header (which may use a different byte order than the parent).
   - Its base type must be `1` (`Point`), `2` (`LineString`), or `3` (`Polygon`) respectively; otherwise fail `UnexpectedMemberType { expected, found }`.
   - Its dimensions must match the parent's `dims`; otherwise fail `MixedDimensions`.
   - It may repeat the parent's SRID, as some writers do. If it carries an SRID and the parent has another one or none, fail `MixedSrids`: the result has one SRID for the whole shape, so reading on would drop it in silence.
   - Each member of `GeometryCollection` is read recursively as a full `WkbGeometry` (any base type `1..=7`, any `Dimensions`, and any byte order).
5. **Nesting depth:**
   - `WKB_MAX_DEPTH = 32`. Top-level geometry is at depth `0`.
   - Reading members of a `GeometryCollection` increments depth by `1`.
   - If depth exceeds `WKB_MAX_DEPTH`, fail `MaxDepthExceeded`.
6. **Trailing bytes:**
   - After reading the top-level geometry, if `remaining > 0`, fail `TrailingBytes { count: remaining }`.
7. **Truncation safety:**
   - Truncating any valid WKB input at any byte offset returns `UnexpectedEnd` and never traps or panics.

## Writing rules

1. **Depth check:** top-level is depth `0`; each nested `GeometryCollection` increments depth by `1`. Exceeding `WKB_MAX_DEPTH` (`32`) fails `MaxDepthExceeded`.
2. **SRID check:**
   - Under `WkbFlavor::Iso`: if `geom.srid` is `Some(_)` (at top level or on any nested `GeometryCollection` member), fail `SridNotSupportedInIso`. Never silently drop an SRID.
   - Under `WkbFlavor::Extended`: when `geom.srid` is `Some(srid)`, set `0x2000_0000` in the geometry header and write the 4-byte SRID immediately after the type word. Sub-geometries of `MultiPoint`, `MultiLineString`, and `MultiPolygon` do not repeat the SRID.
3. **Count overflow:** any coordinate, ring, or member list longer than `u32::MAX` fails `CountOverflow`.
4. **Empty points:** `Point(None)` writes `dims_count` canonical quiet NaNs (`f64::NAN`, bit pattern `0x7ff8_0000_0000_0000`).
5. **Bit fidelity:** every non-empty `Coord` writes its active ordinates via `f64::to_bits` in the chosen `byte_order`, preserving `-0.0` and all non-NaN bit patterns verbatim.

## Errors

- `UnexpectedEnd` — input ended before a required field or declared count exceeded remaining bytes.
- `InvalidByteOrder { value: u8 }` — byte order marker was neither `0` nor `1`.
- `UnknownGeometryType { code: u32 }` — unsupported type code, reserved flag bit, or mixed EWKB/ISO dimension coding.
- `UnexpectedMemberType { expected: u32, found: u32 }` — wrong member geometry type inside `MultiPoint`, `MultiLineString`, or `MultiPolygon`.
- `MixedDimensions` — a `MultiPoint`, `MultiLineString`, or `MultiPolygon` member has different `Dimensions` than its parent.
- `MixedSrids` — a `MultiPoint`, `MultiLineString`, or `MultiPolygon` member carries an SRID that is not its parent's.
- `MaxDepthExceeded` — `GeometryCollection` nesting depth exceeded `WKB_MAX_DEPTH` (`32`).
- `TrailingBytes { count: u64 }` — extra bytes remained after the top-level geometry.
- `SridNotSupportedInIso` — attempted to write a geometry carrying an SRID with `WkbFlavor::Iso`.
- `CountOverflow` — a list length exceeded `u32::MAX` when writing.
