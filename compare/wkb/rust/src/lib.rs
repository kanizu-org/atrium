//! Plain-Rust implementation of `compare/wkb/SPEC.md`, standard library only.

/// Maximum allowed nesting depth of `GeometryCollection` (top-level geometry is depth `0`).
pub const WKB_MAX_DEPTH: usize = 32;

const WKB_POINT: u32 = 1;
const WKB_LINE_STRING: u32 = 2;
const WKB_POLYGON: u32 = 3;
const WKB_MULTI_POINT: u32 = 4;
const WKB_MULTI_LINE_STRING: u32 = 5;
const WKB_MULTI_POLYGON: u32 = 6;
const WKB_GEOMETRY_COLLECTION: u32 = 7;

const EWKB_Z_FLAG: u32 = 0x8000_0000;
const EWKB_M_FLAG: u32 = 0x4000_0000;
const EWKB_SRID_FLAG: u32 = 0x2000_0000;
const EWKB_RESERVED_FLAG: u32 = 0x1000_0000;
const EWKB_FLAGS_MASK: u32 = 0xF000_0000;
const ISO_TYPE_MASK: u32 = 0x0FFF_FFFF;
const CANONICAL_NAN_BITS: u64 = 0x7ff8_0000_0000_0000;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Dimensions {
    Xy,
    Xyz,
    Xym,
    Xyzm,
}

impl Dimensions {
    pub fn count(self) -> usize {
        match self {
            Self::Xy => 2,
            Self::Xyz | Self::Xym => 3,
            Self::Xyzm => 4,
        }
    }

    fn coord_bytes(self) -> usize {
        self.count() * 8
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ByteOrder {
    BigEndian,
    LittleEndian,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WkbFlavor {
    Iso,
    Extended,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct WkbWriteOptions {
    pub byte_order: ByteOrder,
    pub flavor: WkbFlavor,
}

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

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WkbError {
    UnexpectedEnd,
    InvalidByteOrder { value: u8 },
    UnknownGeometryType { code: u32 },
    UnexpectedMemberType { expected: u32, found: u32 },
    MixedDimensions,
    /// A `Multi*` member carries an SRID that its parent does not have.
    MixedSrids,
    MaxDepthExceeded,
    TrailingBytes { count: u64 },
    SridNotSupportedInIso,
    CountOverflow,
}

#[derive(Clone, Debug)]
pub struct WkbGeometry {
    pub dims: Dimensions,
    pub srid: Option<u32>,
    pub shape: WkbShape,
}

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

#[derive(Copy, Clone)]
struct WkbHeader {
    order: ByteOrder,
    base: u32,
    dims: Dimensions,
    srid: Option<u32>,
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    fn remaining(&self) -> usize {
        self.bytes.len() - self.at
    }

    fn take<const N: usize>(&mut self) -> Result<[u8; N], WkbError> {
        let end = self.at.checked_add(N).ok_or(WkbError::UnexpectedEnd)?;
        let slice = self.bytes.get(self.at..end).ok_or(WkbError::UnexpectedEnd)?;
        self.at = end;
        Ok(slice.try_into().unwrap())
    }

    fn read_u8(&mut self) -> Result<u8, WkbError> {
        Ok(self.take::<1>()?[0])
    }

    fn read_u32(&mut self, order: ByteOrder) -> Result<u32, WkbError> {
        let b = self.take::<4>()?;
        Ok(match order {
            ByteOrder::LittleEndian => u32::from_le_bytes(b),
            ByteOrder::BigEndian => u32::from_be_bytes(b),
        })
    }

    fn read_f64(&mut self, order: ByteOrder) -> Result<f64, WkbError> {
        let b = self.take::<8>()?;
        let bits = match order {
            ByteOrder::LittleEndian => u64::from_le_bytes(b),
            ByteOrder::BigEndian => u64::from_be_bytes(b),
        };
        Ok(f64::from_bits(bits))
    }

    fn check_count(&self, count: u32, min_item_bytes: usize) -> Result<usize, WkbError> {
        let n = count as usize;
        if n > self.remaining() / min_item_bytes {
            return Err(WkbError::UnexpectedEnd);
        }
        Ok(n)
    }

    fn read_header(&mut self) -> Result<WkbHeader, WkbError> {
        let order = match self.read_u8()? {
            0 => ByteOrder::BigEndian,
            1 => ByteOrder::LittleEndian,
            value => return Err(WkbError::InvalidByteOrder { value }),
        };
        let code = self.read_u32(order)?;
        let flags = code & EWKB_FLAGS_MASK;
        if (flags & EWKB_RESERVED_FLAG) != 0 {
            return Err(WkbError::UnknownGeometryType { code });
        }
        let iso = code & ISO_TYPE_MASK;
        let iso_group = iso / 1000;
        let base = iso % 1000;
        if iso_group > 3 || !(WKB_POINT..=WKB_GEOMETRY_COLLECTION).contains(&base) {
            return Err(WkbError::UnknownGeometryType { code });
        }
        let ewkb_z = (flags & EWKB_Z_FLAG) != 0;
        let ewkb_m = (flags & EWKB_M_FLAG) != 0;
        if (ewkb_z || ewkb_m) && iso_group != 0 {
            return Err(WkbError::UnknownGeometryType { code });
        }
        let has_z = ewkb_z || iso_group == 1 || iso_group == 3;
        let has_m = ewkb_m || iso_group == 2 || iso_group == 3;
        let dims = match (has_z, has_m) {
            (false, false) => Dimensions::Xy,
            (true, false) => Dimensions::Xyz,
            (false, true) => Dimensions::Xym,
            (true, true) => Dimensions::Xyzm,
        };
        let srid = if (flags & EWKB_SRID_FLAG) != 0 {
            Some(self.read_u32(order)?)
        } else {
            None
        };
        Ok(WkbHeader {
            order,
            base,
            dims,
            srid,
        })
    }

    fn read_coord(&mut self, order: ByteOrder, dims: Dimensions) -> Result<Coord, WkbError> {
        let x = self.read_f64(order)?;
        let y = self.read_f64(order)?;
        match dims {
            Dimensions::Xy => Ok(Coord {
                x,
                y,
                z: 0.0,
                m: 0.0,
            }),
            Dimensions::Xyz => Ok(Coord {
                x,
                y,
                z: self.read_f64(order)?,
                m: 0.0,
            }),
            Dimensions::Xym => Ok(Coord {
                x,
                y,
                z: 0.0,
                m: self.read_f64(order)?,
            }),
            Dimensions::Xyzm => {
                let z = self.read_f64(order)?;
                let m = self.read_f64(order)?;
                Ok(Coord { x, y, z, m })
            }
        }
    }

    fn read_point_opt(
        &mut self,
        order: ByteOrder,
        dims: Dimensions,
    ) -> Result<Option<Coord>, WkbError> {
        let c = self.read_coord(order, dims)?;
        let all_nan = match dims {
            Dimensions::Xy => c.x.is_nan() && c.y.is_nan(),
            Dimensions::Xyz => c.x.is_nan() && c.y.is_nan() && c.z.is_nan(),
            Dimensions::Xym => c.x.is_nan() && c.y.is_nan() && c.m.is_nan(),
            Dimensions::Xyzm => c.x.is_nan() && c.y.is_nan() && c.z.is_nan() && c.m.is_nan(),
        };
        Ok(if all_nan { None } else { Some(c) })
    }

    fn read_coords(
        &mut self,
        order: ByteOrder,
        dims: Dimensions,
    ) -> Result<Vec<Coord>, WkbError> {
        let raw_count = self.read_u32(order)?;
        let cb = dims.coord_bytes();
        let n = self.check_count(raw_count, cb)?;
        let total = n * cb;
        let buf = &self.bytes[self.at..self.at + total];
        self.at += total;
        let mut coords = Vec::with_capacity(n);
        let load = |slice: &[u8], off: usize, le: bool| {
            let b: [u8; 8] = slice[off..off + 8].try_into().unwrap();
            f64::from_bits(if le {
                u64::from_le_bytes(b)
            } else {
                u64::from_be_bytes(b)
            })
        };
        match (order, dims) {
            (ByteOrder::LittleEndian, Dimensions::Xy) => {
                for chunk in buf.as_chunks::<16>().0 {
                    coords.push(Coord {
                        x: load(chunk, 0, true),
                        y: load(chunk, 8, true),
                        z: 0.0,
                        m: 0.0,
                    });
                }
            }
            (ByteOrder::LittleEndian, Dimensions::Xyz) => {
                for chunk in buf.as_chunks::<24>().0 {
                    coords.push(Coord {
                        x: load(chunk, 0, true),
                        y: load(chunk, 8, true),
                        z: load(chunk, 16, true),
                        m: 0.0,
                    });
                }
            }
            (ByteOrder::LittleEndian, Dimensions::Xym) => {
                for chunk in buf.as_chunks::<24>().0 {
                    coords.push(Coord {
                        x: load(chunk, 0, true),
                        y: load(chunk, 8, true),
                        z: 0.0,
                        m: load(chunk, 16, true),
                    });
                }
            }
            (ByteOrder::LittleEndian, Dimensions::Xyzm) => {
                for chunk in buf.as_chunks::<32>().0 {
                    coords.push(Coord {
                        x: load(chunk, 0, true),
                        y: load(chunk, 8, true),
                        z: load(chunk, 16, true),
                        m: load(chunk, 24, true),
                    });
                }
            }
            (ByteOrder::BigEndian, Dimensions::Xy) => {
                for chunk in buf.as_chunks::<16>().0 {
                    coords.push(Coord {
                        x: load(chunk, 0, false),
                        y: load(chunk, 8, false),
                        z: 0.0,
                        m: 0.0,
                    });
                }
            }
            (ByteOrder::BigEndian, Dimensions::Xyz) => {
                for chunk in buf.as_chunks::<24>().0 {
                    coords.push(Coord {
                        x: load(chunk, 0, false),
                        y: load(chunk, 8, false),
                        z: load(chunk, 16, false),
                        m: 0.0,
                    });
                }
            }
            (ByteOrder::BigEndian, Dimensions::Xym) => {
                for chunk in buf.as_chunks::<24>().0 {
                    coords.push(Coord {
                        x: load(chunk, 0, false),
                        y: load(chunk, 8, false),
                        z: 0.0,
                        m: load(chunk, 16, false),
                    });
                }
            }
            (ByteOrder::BigEndian, Dimensions::Xyzm) => {
                for chunk in buf.as_chunks::<32>().0 {
                    coords.push(Coord {
                        x: load(chunk, 0, false),
                        y: load(chunk, 8, false),
                        z: load(chunk, 16, false),
                        m: load(chunk, 24, false),
                    });
                }
            }
        }
        Ok(coords)
    }

    fn read_rings(
        &mut self,
        order: ByteOrder,
        dims: Dimensions,
    ) -> Result<Vec<Vec<Coord>>, WkbError> {
        let raw_count = self.read_u32(order)?;
        let n = self.check_count(raw_count, 4)?;
        let mut rings = Vec::with_capacity(n);
        for _ in 0..n {
            rings.push(self.read_coords(order, dims)?);
        }
        Ok(rings)
    }

    fn read_member_header(
        &mut self,
        expected_base: u32,
        parent: &WkbHeader,
    ) -> Result<WkbHeader, WkbError> {
        let h = self.read_header()?;
        if h.base != expected_base {
            return Err(WkbError::UnexpectedMemberType {
                expected: expected_base,
                found: h.base,
            });
        }
        if h.dims != parent.dims {
            return Err(WkbError::MixedDimensions);
        }
        if h.srid.is_some() && h.srid != parent.srid {
            return Err(WkbError::MixedSrids);
        }
        Ok(h)
    }

    fn read_geometry(&mut self, depth: usize) -> Result<WkbGeometry, WkbError> {
        if depth > WKB_MAX_DEPTH {
            return Err(WkbError::MaxDepthExceeded);
        }
        let h = self.read_header()?;
        let shape = match h.base {
            WKB_POINT => WkbShape::Point(self.read_point_opt(h.order, h.dims)?),
            WKB_LINE_STRING => WkbShape::LineString(self.read_coords(h.order, h.dims)?),
            WKB_POLYGON => WkbShape::Polygon(self.read_rings(h.order, h.dims)?),
            WKB_MULTI_POINT => {
                let raw_count = self.read_u32(h.order)?;
                let n = self.check_count(raw_count, 5 + h.dims.coord_bytes())?;
                let mut pts = Vec::with_capacity(n);
                for _ in 0..n {
                    let mh = self.read_member_header(WKB_POINT, &h)?;
                    pts.push(self.read_point_opt(mh.order, mh.dims)?);
                }
                WkbShape::MultiPoint(pts)
            }
            WKB_MULTI_LINE_STRING => {
                let raw_count = self.read_u32(h.order)?;
                let n = self.check_count(raw_count, 9)?;
                let mut lines = Vec::with_capacity(n);
                for _ in 0..n {
                    let mh = self.read_member_header(WKB_LINE_STRING, &h)?;
                    lines.push(self.read_coords(mh.order, mh.dims)?);
                }
                WkbShape::MultiLineString(lines)
            }
            WKB_MULTI_POLYGON => {
                let raw_count = self.read_u32(h.order)?;
                let n = self.check_count(raw_count, 9)?;
                let mut polys = Vec::with_capacity(n);
                for _ in 0..n {
                    let mh = self.read_member_header(WKB_POLYGON, &h)?;
                    polys.push(self.read_rings(mh.order, mh.dims)?);
                }
                WkbShape::MultiPolygon(polys)
            }
            _ => {
                let raw_count = self.read_u32(h.order)?;
                let n = self.check_count(raw_count, 9)?;
                let next_depth = depth + 1;
                if n > 0 && next_depth > WKB_MAX_DEPTH {
                    return Err(WkbError::MaxDepthExceeded);
                }
                let mut members = Vec::with_capacity(n);
                for _ in 0..n {
                    members.push(self.read_geometry(next_depth)?);
                }
                WkbShape::GeometryCollection(members)
            }
        };
        Ok(WkbGeometry {
            dims: h.dims,
            srid: h.srid,
            shape,
        })
    }
}

pub fn read_wkb(bytes: &[u8]) -> Result<WkbGeometry, WkbError> {
    let mut reader = Reader::new(bytes);
    let geom = reader.read_geometry(0)?;
    let trailing = reader.remaining();
    if trailing > 0 {
        return Err(WkbError::TrailingBytes {
            count: trailing as u64,
        });
    }
    Ok(geom)
}

fn checked_u32_len(n: usize) -> Result<u32, WkbError> {
    u32::try_from(n).map_err(|_| WkbError::CountOverflow)
}

fn encoded_size(
    geom: &WkbGeometry,
    options: WkbWriteOptions,
    depth: usize,
) -> Result<usize, WkbError> {
    if depth > WKB_MAX_DEPTH {
        return Err(WkbError::MaxDepthExceeded);
    }
    let header_bytes = if options.flavor == WkbFlavor::Extended && geom.srid.is_some() {
        9
    } else {
        5
    };
    let cb = geom.dims.coord_bytes();
    match &geom.shape {
        WkbShape::Point(_) => Ok(header_bytes + cb),
        WkbShape::LineString(coords) => {
            checked_u32_len(coords.len())?;
            Ok(header_bytes + 4 + coords.len() * cb)
        }
        WkbShape::Polygon(rings) => {
            checked_u32_len(rings.len())?;
            let mut total = header_bytes + 4;
            for ring in rings {
                checked_u32_len(ring.len())?;
                total += 4 + ring.len() * cb;
            }
            Ok(total)
        }
        WkbShape::MultiPoint(pts) => {
            checked_u32_len(pts.len())?;
            Ok(header_bytes + 4 + pts.len() * (5 + cb))
        }
        WkbShape::MultiLineString(lines) => {
            checked_u32_len(lines.len())?;
            let mut total = header_bytes + 4;
            for line in lines {
                checked_u32_len(line.len())?;
                total += 9 + line.len() * cb;
            }
            Ok(total)
        }
        WkbShape::MultiPolygon(polys) => {
            checked_u32_len(polys.len())?;
            let mut total = header_bytes + 4;
            for poly in polys {
                checked_u32_len(poly.len())?;
                total += 9;
                for ring in poly {
                    checked_u32_len(ring.len())?;
                    total += 4 + ring.len() * cb;
                }
            }
            Ok(total)
        }
        WkbShape::GeometryCollection(members) => {
            checked_u32_len(members.len())?;
            let next_depth = depth + 1;
            let mut total = header_bytes + 4;
            for member in members {
                total += encoded_size(member, options, next_depth)?;
            }
            Ok(total)
        }
    }
}

fn write_u32(out: &mut Vec<u8>, order: ByteOrder, v: u32) {
    match order {
        ByteOrder::LittleEndian => out.extend_from_slice(&v.to_le_bytes()),
        ByteOrder::BigEndian => out.extend_from_slice(&v.to_be_bytes()),
    }
}

fn write_f64_bits(out: &mut Vec<u8>, order: ByteOrder, bits: u64) {
    match order {
        ByteOrder::LittleEndian => out.extend_from_slice(&bits.to_le_bytes()),
        ByteOrder::BigEndian => out.extend_from_slice(&bits.to_be_bytes()),
    }
}

fn write_header(
    out: &mut Vec<u8>,
    base: u32,
    dims: Dimensions,
    srid: Option<u32>,
    options: WkbWriteOptions,
) -> Result<(), WkbError> {
    out.push(match options.byte_order {
        ByteOrder::BigEndian => 0,
        ByteOrder::LittleEndian => 1,
    });
    match options.flavor {
        WkbFlavor::Iso => {
            if srid.is_some() {
                return Err(WkbError::SridNotSupportedInIso);
            }
            let offset = match dims {
                Dimensions::Xy => 0,
                Dimensions::Xyz => 1000,
                Dimensions::Xym => 2000,
                Dimensions::Xyzm => 3000,
            };
            write_u32(out, options.byte_order, base + offset);
        }
        WkbFlavor::Extended => {
            let dim_flags = match dims {
                Dimensions::Xy => 0,
                Dimensions::Xyz => EWKB_Z_FLAG,
                Dimensions::Xym => EWKB_M_FLAG,
                Dimensions::Xyzm => EWKB_Z_FLAG | EWKB_M_FLAG,
            };
            let code = if srid.is_some() {
                base | dim_flags | EWKB_SRID_FLAG
            } else {
                base | dim_flags
            };
            write_u32(out, options.byte_order, code);
            if let Some(s) = srid {
                write_u32(out, options.byte_order, s);
            }
        }
    }
    Ok(())
}

fn write_coord(out: &mut Vec<u8>, order: ByteOrder, dims: Dimensions, c: Coord) {
    write_f64_bits(out, order, c.x.to_bits());
    write_f64_bits(out, order, c.y.to_bits());
    match dims {
        Dimensions::Xy => {}
        Dimensions::Xyz => write_f64_bits(out, order, c.z.to_bits()),
        Dimensions::Xym => write_f64_bits(out, order, c.m.to_bits()),
        Dimensions::Xyzm => {
            write_f64_bits(out, order, c.z.to_bits());
            write_f64_bits(out, order, c.m.to_bits());
        }
    }
}

fn write_point_opt(out: &mut Vec<u8>, order: ByteOrder, dims: Dimensions, pt: Option<Coord>) {
    match pt {
        Some(c) => write_coord(out, order, dims, c),
        None => {
            for _ in 0..dims.count() {
                write_f64_bits(out, order, CANONICAL_NAN_BITS);
            }
        }
    }
}

fn write_coords(
    out: &mut Vec<u8>,
    order: ByteOrder,
    dims: Dimensions,
    coords: &[Coord],
) -> Result<(), WkbError> {
    write_u32(out, order, checked_u32_len(coords.len())?);
    match (order, dims) {
        (ByteOrder::LittleEndian, Dimensions::Xy) => {
            for &c in coords {
                out.extend_from_slice(&c.x.to_bits().to_le_bytes());
                out.extend_from_slice(&c.y.to_bits().to_le_bytes());
            }
        }
        (ByteOrder::LittleEndian, Dimensions::Xyz) => {
            for &c in coords {
                out.extend_from_slice(&c.x.to_bits().to_le_bytes());
                out.extend_from_slice(&c.y.to_bits().to_le_bytes());
                out.extend_from_slice(&c.z.to_bits().to_le_bytes());
            }
        }
        (ByteOrder::LittleEndian, Dimensions::Xym) => {
            for &c in coords {
                out.extend_from_slice(&c.x.to_bits().to_le_bytes());
                out.extend_from_slice(&c.y.to_bits().to_le_bytes());
                out.extend_from_slice(&c.m.to_bits().to_le_bytes());
            }
        }
        (ByteOrder::LittleEndian, Dimensions::Xyzm) => {
            for &c in coords {
                out.extend_from_slice(&c.x.to_bits().to_le_bytes());
                out.extend_from_slice(&c.y.to_bits().to_le_bytes());
                out.extend_from_slice(&c.z.to_bits().to_le_bytes());
                out.extend_from_slice(&c.m.to_bits().to_le_bytes());
            }
        }
        (ByteOrder::BigEndian, Dimensions::Xy) => {
            for &c in coords {
                out.extend_from_slice(&c.x.to_bits().to_be_bytes());
                out.extend_from_slice(&c.y.to_bits().to_be_bytes());
            }
        }
        (ByteOrder::BigEndian, Dimensions::Xyz) => {
            for &c in coords {
                out.extend_from_slice(&c.x.to_bits().to_be_bytes());
                out.extend_from_slice(&c.y.to_bits().to_be_bytes());
                out.extend_from_slice(&c.z.to_bits().to_be_bytes());
            }
        }
        (ByteOrder::BigEndian, Dimensions::Xym) => {
            for &c in coords {
                out.extend_from_slice(&c.x.to_bits().to_be_bytes());
                out.extend_from_slice(&c.y.to_bits().to_be_bytes());
                out.extend_from_slice(&c.m.to_bits().to_be_bytes());
            }
        }
        (ByteOrder::BigEndian, Dimensions::Xyzm) => {
            for &c in coords {
                out.extend_from_slice(&c.x.to_bits().to_be_bytes());
                out.extend_from_slice(&c.y.to_bits().to_be_bytes());
                out.extend_from_slice(&c.z.to_bits().to_be_bytes());
                out.extend_from_slice(&c.m.to_bits().to_be_bytes());
            }
        }
    }
    Ok(())
}

fn write_rings(
    out: &mut Vec<u8>,
    order: ByteOrder,
    dims: Dimensions,
    rings: &[Vec<Coord>],
) -> Result<(), WkbError> {
    write_u32(out, order, checked_u32_len(rings.len())?);
    for ring in rings {
        write_coords(out, order, dims, ring)?;
    }
    Ok(())
}

fn write_geometry(
    out: &mut Vec<u8>,
    geom: &WkbGeometry,
    options: WkbWriteOptions,
    depth: usize,
) -> Result<(), WkbError> {
    if depth > WKB_MAX_DEPTH {
        return Err(WkbError::MaxDepthExceeded);
    }
    match &geom.shape {
        WkbShape::Point(pt) => {
            write_header(out, WKB_POINT, geom.dims, geom.srid, options)?;
            write_point_opt(out, options.byte_order, geom.dims, *pt);
        }
        WkbShape::LineString(coords) => {
            write_header(out, WKB_LINE_STRING, geom.dims, geom.srid, options)?;
            write_coords(out, options.byte_order, geom.dims, coords)?;
        }
        WkbShape::Polygon(rings) => {
            write_header(out, WKB_POLYGON, geom.dims, geom.srid, options)?;
            write_rings(out, options.byte_order, geom.dims, rings)?;
        }
        WkbShape::MultiPoint(pts) => {
            write_header(out, WKB_MULTI_POINT, geom.dims, geom.srid, options)?;
            write_u32(out, options.byte_order, checked_u32_len(pts.len())?);
            for &pt in pts {
                write_header(out, WKB_POINT, geom.dims, None, options)?;
                write_point_opt(out, options.byte_order, geom.dims, pt);
            }
        }
        WkbShape::MultiLineString(lines) => {
            write_header(out, WKB_MULTI_LINE_STRING, geom.dims, geom.srid, options)?;
            write_u32(out, options.byte_order, checked_u32_len(lines.len())?);
            for line in lines {
                write_header(out, WKB_LINE_STRING, geom.dims, None, options)?;
                write_coords(out, options.byte_order, geom.dims, line)?;
            }
        }
        WkbShape::MultiPolygon(polys) => {
            write_header(out, WKB_MULTI_POLYGON, geom.dims, geom.srid, options)?;
            write_u32(out, options.byte_order, checked_u32_len(polys.len())?);
            for poly in polys {
                write_header(out, WKB_POLYGON, geom.dims, None, options)?;
                write_rings(out, options.byte_order, geom.dims, poly)?;
            }
        }
        WkbShape::GeometryCollection(members) => {
            write_header(
                out,
                WKB_GEOMETRY_COLLECTION,
                geom.dims,
                geom.srid,
                options,
            )?;
            write_u32(out, options.byte_order, checked_u32_len(members.len())?);
            let next_depth = depth + 1;
            for member in members {
                write_geometry(out, member, options, next_depth)?;
            }
        }
    }
    Ok(())
}

pub fn write_wkb(geom: &WkbGeometry, options: WkbWriteOptions) -> Result<Vec<u8>, WkbError> {
    let size = encoded_size(geom, options, 0)?;
    let mut out = Vec::with_capacity(size);
    write_geometry(&mut out, geom, options, 0)?;
    Ok(out)
}
