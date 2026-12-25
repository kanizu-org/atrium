//! The plain Rust version behind C functions, to compare library sizes with Blood's.

use plasma_wkb::{
    ByteOrder, Coord, WkbError, WkbFlavor, WkbGeometry, WkbShape, WkbWriteOptions, read_wkb,
    write_wkb,
};

fn err_code(e: WkbError) -> i32 {
    match e {
        WkbError::UnexpectedEnd => -1,
        WkbError::InvalidByteOrder { .. } => -2,
        WkbError::UnknownGeometryType { .. } => -3,
        WkbError::UnexpectedMemberType { .. } => -4,
        WkbError::MixedDimensions => -5,
        WkbError::MaxDepthExceeded => -6,
        WkbError::TrailingBytes { .. } => -7,
        WkbError::SridNotSupportedInIso => -8,
        WkbError::CountOverflow => -9,
        WkbError::MixedSrids => -10,
    }
}

fn sum_coords(coords: &[Coord], count: &mut u64, hash: &mut u64) {
    for c in coords {
        *count += 1;
        *hash = hash.wrapping_add(c.x.to_bits() ^ c.y.to_bits());
    }
}

fn tally_geom(g: &WkbGeometry, count: &mut u64, hash: &mut u64) {
    match &g.shape {
        WkbShape::Point(Some(c)) => {
            *count += 1;
            *hash = hash.wrapping_add(c.x.to_bits() ^ c.y.to_bits());
        }
        WkbShape::Point(None) => {}
        WkbShape::LineString(cs) => sum_coords(cs, count, hash),
        WkbShape::Polygon(rings) => {
            for r in rings {
                sum_coords(r, count, hash);
            }
        }
        WkbShape::MultiPoint(pts) => {
            for pt in pts {
                if let Some(c) = pt {
                    *count += 1;
                    *hash = hash.wrapping_add(c.x.to_bits() ^ c.y.to_bits());
                }
            }
        }
        WkbShape::MultiLineString(lines) => {
            for l in lines {
                sum_coords(l, count, hash);
            }
        }
        WkbShape::MultiPolygon(polys) => {
            for poly in polys {
                for r in poly {
                    sum_coords(r, count, hash);
                }
            }
        }
        WkbShape::GeometryCollection(members) => {
            for m in members {
                tally_geom(m, count, hash);
            }
        }
    }
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 14695981039346656037;
    for &b in bytes {
        h = (h ^ b as u64).wrapping_mul(1099511628211);
    }
    h
}

/// # Safety
/// `bytes` must be valid for `bytes_len` bytes, and `out_coords`/`out_hash` must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_wkb_read_check(
    bytes: *const u8,
    bytes_len: usize,
    out_coords: *mut u64,
    out_hash: *mut u64,
) -> i32 {
    let slice = unsafe { std::slice::from_raw_parts(bytes, bytes_len) };
    match read_wkb(slice) {
        Ok(g) => {
            let (mut count, mut hash) = (0u64, 0u64);
            tally_geom(&g, &mut count, &mut hash);
            unsafe {
                *out_coords = count;
                *out_hash = hash;
            }
            0
        }
        Err(e) => err_code(e),
    }
}

/// # Safety
/// `bytes` must be valid for `bytes_len` bytes, and `out_len`/`out_hash` must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_wkb_roundtrip(
    bytes: *const u8,
    bytes_len: usize,
    byte_order: u8,
    flavor: u8,
    out_len: *mut u64,
    out_hash: *mut u64,
) -> i32 {
    let slice = unsafe { std::slice::from_raw_parts(bytes, bytes_len) };
    let order = if byte_order == 0 {
        ByteOrder::BigEndian
    } else {
        ByteOrder::LittleEndian
    };
    let fl = if flavor == 0 {
        WkbFlavor::Iso
    } else {
        WkbFlavor::Extended
    };
    match read_wkb(slice).and_then(|g| {
        write_wkb(
            &g,
            WkbWriteOptions {
                byte_order: order,
                flavor: fl,
            },
        )
    }) {
        Ok(out) => {
            unsafe {
                *out_len = out.len() as u64;
                *out_hash = fnv1a(&out);
            }
            0
        }
        Err(e) => err_code(e),
    }
}
