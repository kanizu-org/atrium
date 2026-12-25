"""Planted bugs: the same small mistake in the Blood and the plain Rust version.

Each entry is (what is wrong, Blood before, Blood after, Rust before, Rust after). A set of tests
that passes on the right code is scored by how many of these it turns red.
"""

BLOOD = "packages/plasma/wkb.blood"
RUST = "compare/wkb/rust/src/lib.rs"

MUTANTS = [
    (
        "trailing bytes after a geometry are ignored",
        "if trailing > 0u64 {\n        fail WkbError.TrailingBytes",
        "if trailing > 100u64 {\n        fail WkbError.TrailingBytes",
        "if trailing > 0 {\n        return Err(WkbError::TrailingBytes",
        "if trailing > 100 {\n        return Err(WkbError::TrailingBytes",
    ),
    (
        "big-endian doubles are read as little-endian",
        "ByteOrder.BigEndian => r.u64_be(),",
        "ByteOrder.BigEndian => r.u64_le(),",
        "ByteOrder::BigEndian => u64::from_be_bytes(b),",
        "ByteOrder::BigEndian => u64::from_le_bytes(b),",
    ),
    (
        "reserved EWKB flag bit 0x10000000 is accepted",
        "if (flags & EWKB_RESERVED_FLAG) != 0u32 {",
        "if false {",
        "if (flags & EWKB_RESERVED_FLAG) != 0 {",
        "if false {",
    ),
    (
        "mixing EWKB Z/M flags with ISO dimension offsets is accepted",
        "if (ewkb_z || ewkb_m) && iso_group != 0u32 {",
        "if false {",
        "if (ewkb_z || ewkb_m) && iso_group != 0 {",
        "if false {",
    ),
    (
        "ISO Z and M dimension offsets are swapped on read",
        "let has_z = ewkb_z || iso_group == 1u32 || iso_group == 3u32\n    let has_m = ewkb_m || iso_group == 2u32 || iso_group == 3u32",
        "let has_z = ewkb_z || iso_group == 2u32 || iso_group == 3u32\n    let has_m = ewkb_m || iso_group == 1u32 || iso_group == 3u32",
        "let has_z = ewkb_z || iso_group == 1 || iso_group == 3;\n        let has_m = ewkb_m || iso_group == 2 || iso_group == 3;",
        "let has_z = ewkb_z || iso_group == 2 || iso_group == 3;\n        let has_m = ewkb_m || iso_group == 1 || iso_group == 3;",
    ),
    (
        "an SRID in EWKB is silently dropped on read",
        "let s = read_u32(mut r, order)?\n        .Some(s)",
        "let _ = read_u32(mut r, order)?\n        .None",
        "Some(self.read_u32(order)?)",
        "{ let _ = self.read_u32(order)?; None }",
    ),
    (
        "an empty point is read as a coordinate of NaNs",
        "if all_nan { .None } else { .Some(c) }",
        ".Some(c)",
        "Ok(if all_nan { None } else { Some(c) })",
        "Ok(Some(c))",
    ),
    (
        "a 3D point with a single NaN ordinate is treated as empty",
        "Dimensions.Xyz => c.x.is_nan() && c.y.is_nan() && c.z.is_nan(),",
        "Dimensions.Xyz => c.x.is_nan() || c.y.is_nan() || c.z.is_nan(),",
        "Dimensions::Xyz => c.x.is_nan() && c.y.is_nan() && c.z.is_nan(),",
        "Dimensions::Xyz => c.x.is_nan() || c.y.is_nan() || c.z.is_nan(),",
    ),
    (
        "a wrong member type inside a Multi* geometry is accepted",
        "if h.base != expected_base {",
        "if false {",
        "if h.base != expected_base {",
        "if false {",
    ),
    (
        "a member with different dimensions inside a Multi* geometry is accepted",
        "if h.dims != parent.dims {",
        "if false {",
        "if h.dims != parent.dims {",
        "if false {",
    ),
    (
        "collection nesting of exactly 32 is refused",
        "if n > 0u64 && next_depth > WKB_MAX_DEPTH {",
        "if n > 0u64 && next_depth >= WKB_MAX_DEPTH {",
        "if n > 0 && next_depth > WKB_MAX_DEPTH {",
        "if n > 0 && next_depth >= WKB_MAX_DEPTH {",
    ),
    (
        "collection nesting deeper than 32 is accepted",
        "pub const WKB_MAX_DEPTH: u64 = 32u64",
        "pub const WKB_MAX_DEPTH: u64 = 64u64",
        "pub const WKB_MAX_DEPTH: usize = 32;",
        "pub const WKB_MAX_DEPTH: usize = 64;",
    ),
    (
        "writing ISO silently drops an SRID instead of failing",
        "if srid.is_some() {\n                fail WkbError.SridNotSupportedInIso\n            }",
        "if false {\n                fail WkbError.SridNotSupportedInIso\n            }",
        "if srid.is_some() {\n                return Err(WkbError::SridNotSupportedInIso);\n            }",
        "if false {\n                return Err(WkbError::SridNotSupportedInIso);\n            }",
    ),
    (
        "writing Extended WKB omits the Z flag on 3D geometries",
        "Dimensions.Xyz => EWKB_Z_FLAG,",
        "Dimensions.Xyz => 0u32,",
        "Dimensions::Xyz => EWKB_Z_FLAG,",
        "Dimensions::Xyz => 0,",
    ),
    (
        "writing an empty point writes zeros instead of NaN",
        "write_f64_bits(mut w, order, CANONICAL_NAN_BITS)",
        "write_f64_bits(mut w, order, 0u64)",
        "write_f64_bits(out, order, CANONICAL_NAN_BITS);",
        "write_f64_bits(out, order, 0);",
    ),
    (
        "a member's own SRID is silently dropped when it differs from its parent's",
        "if h.srid is .Some(_) && h.srid != parent.srid {",
        "if false {",
        "if h.srid.is_some() && h.srid != parent.srid {",
        "if false {",
    ),
]


def plant(source, language, index):
    """`source` with bug `index` in it."""
    entry = MUTANTS[index]
    before, after = (entry[1], entry[2]) if language == "blood" else (entry[3], entry[4])
    assert source.count(before) == 1, (entry[0], language, source.count(before))
    return source.replace(before, after)
