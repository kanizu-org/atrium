//! Well-Known Binary (WKB / EWKB) reader and writer. See SPEC.md.

/// Maximum allowed nesting depth of `GeometryCollection` (top-level geometry is depth `0`).
pub const WKB_MAX_DEPTH: usize = 32;

/// Coordinate dimensionality of a WKB geometry.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Dimensions {
    Xy,
    Xyz,
    Xym,
    Xyzm,
}

impl Dimensions {
    /// Returns the number of active `f64` ordinates (`2`, `3`, or `4`).
    pub fn count(self) -> usize {
        match self {
            Self::Xy => 2,
            Self::Xyz | Self::Xym => 3,
            Self::Xyzm => 4,
        }
    }
}

/// Byte order of WKB integer and floating-point fields.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ByteOrder {
    BigEndian,
    LittleEndian,
}

/// Type-code encoding flavor when writing WKB.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WkbFlavor {
    Iso,
    Extended,
}

/// Options controlling WKB encoding. Caller explicitly chooses byte order and flavor.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WkbWriteOptions {
    pub byte_order: ByteOrder,
    pub flavor: WkbFlavor,
}

/// A geometry coordinate with up to four ordinates `(x, y, z, m)` in the caller's units and CRS.
#[derive(Copy, Clone, Debug)]
pub struct Coord {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub m: f64,
}

pub fn coord_xy(x: f64, y: f64) -> Coord {
    Coord {
        x,
        y,
        z: 0.0,
        m: 0.0,
    }
}

pub fn coord_xyz(x: f64, y: f64, z: f64) -> Coord {
    Coord { x, y, z, m: 0.0 }
}

pub fn coord_xym(x: f64, y: f64, m: f64) -> Coord {
    Coord { x, y, z: 0.0, m }
}

pub fn coord_xyzm(x: f64, y: f64, z: f64, m: f64) -> Coord {
    Coord { x, y, z, m }
}

/// Errors returned by `read_wkb` and `write_wkb`.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WkbError {
    UnexpectedEnd,
    InvalidByteOrder { value: u8 },
    UnknownGeometryType { code: u32 },
    UnexpectedMemberType { expected: u32, found: u32 },
    MixedDimensions,
    MixedSrids,
    MaxDepthExceeded,
    TrailingBytes { count: u64 },
    SridNotSupportedInIso,
    CountOverflow,
}

/// A decoded or constructed WKB geometry with its dimensionality, optional SRID, and shape.
#[derive(Clone, Debug)]
pub struct WkbGeometry {
    pub dims: Dimensions,
    pub srid: Option<u32>,
    pub shape: WkbShape,
}

/// The seven OGC Simple Feature geometry shapes.
#[derive(Clone, Debug)]
pub enum WkbShape {
    Point(Option<Coord>),
    LineString(Vec<Coord>),
    Polygon(Vec<Vec<Coord>>),
    MultiPoint(Vec<Option<Coord>>),
    MultiLineString(Vec<Vec<Coord>>),
    MultiPolygon(Vec<Vec<Vec<Coord>>>),
    GeometryCollection(Vec<WkbGeometry>),
}

/// Decodes one OGC ISO WKB or PostGIS Extended WKB (EWKB) geometry from `bytes`. See SPEC.md.
pub fn read_wkb(_bytes: &[u8]) -> Result<WkbGeometry, WkbError> {
    // Not written yet.
    Err(WkbError::UnexpectedEnd)
}

/// Encodes `geom` to WKB using `options.byte_order` and `options.flavor`. See SPEC.md.
pub fn write_wkb(_geom: &WkbGeometry, _options: WkbWriteOptions) -> Result<Vec<u8>, WkbError> {
    // Not written yet.
    Err(WkbError::UnexpectedEnd)
}
