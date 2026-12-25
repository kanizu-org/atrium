#!/usr/bin/env python3
"""Acceptance cases for compare/wkb/SPEC.md: verifies against GEOS (via Shapely or libgeos_c)
and generates identical acceptance test suites for Blood and plain Rust.

    python3 compare/wkb/cases.py           # write Blood & Rust acceptance test files
    python3 compare/wkb/cases.py --check   # verify every valid WKB case bidirectionally with GEOS

All test geometries are synthetic.
"""
import ctypes
import math
import os
import struct
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
BLOOD_TESTS = HERE.parent.parent / "packages/plasma/wkb_acceptance_tests.blood"
RUST_TESTS = HERE / "rust/tests/acceptance.rs"

ISO = "Iso"
EXT = "Extended"
LE = "LittleEndian"
BE = "BigEndian"

EWKB_Z = 0x80000000
EWKB_M = 0x40000000
EWKB_SRID = 0x20000000
CANON_NAN = struct.unpack("<d", struct.pack("<Q", 0x7FF8000000000000))[0]


def pack_u32(order, v):
    return struct.pack("<I" if order == LE else ">I", v)


def pack_f64_bits(order, bits):
    return struct.pack("<Q" if order == LE else ">Q", bits)


def pack_f64(order, v):
    if isinstance(v, tuple) and v[0] == "bits":
        return pack_f64_bits(order, v[1])
    return struct.pack("<d" if order == LE else ">d", v)


def enc_header(order, base, dims, flavor, srid=None):
    b = b"\x01" if order == LE else b"\x00"
    if flavor == ISO:
        assert srid is None
        off = {"Xy": 0, "Xyz": 1000, "Xym": 2000, "Xyzm": 3000}[dims]
        return b + pack_u32(order, base + off)
    flags = {"Xy": 0, "Xyz": EWKB_Z, "Xym": EWKB_M, "Xyzm": EWKB_Z | EWKB_M}[dims]
    if srid is not None:
        flags |= EWKB_SRID
    out = b + pack_u32(order, base | flags)
    if srid is not None:
        out += pack_u32(order, srid)
    return out


def enc_coord(order, dims, c):
    if c is None:
        n = {"Xy": 2, "Xyz": 3, "Xym": 3, "Xyzm": 4}[dims]
        return b"".join(pack_f64_bits(order, 0x7FF8000000000000) for _ in range(n))
    return b"".join(pack_f64(order, v) for v in c)


def enc_geom(g, order, flavor):
    kind, dims, srid, data = g
    if kind == "Point":
        return enc_header(order, 1, dims, flavor, srid) + enc_coord(order, dims, data)
    if kind == "LineString":
        return (
            enc_header(order, 2, dims, flavor, srid)
            + pack_u32(order, len(data))
            + b"".join(enc_coord(order, dims, c) for c in data)
        )
    if kind == "Polygon":
        out = enc_header(order, 3, dims, flavor, srid) + pack_u32(order, len(data))
        for ring in data:
            out += pack_u32(order, len(ring)) + b"".join(enc_coord(order, dims, c) for c in ring)
        return out
    if kind == "MultiPoint":
        out = enc_header(order, 4, dims, flavor, srid) + pack_u32(order, len(data))
        for pt in data:
            out += enc_header(order, 1, dims, flavor, None) + enc_coord(order, dims, pt)
        return out
    if kind == "MultiLineString":
        out = enc_header(order, 5, dims, flavor, srid) + pack_u32(order, len(data))
        for line in data:
            out += (
                enc_header(order, 2, dims, flavor, None)
                + pack_u32(order, len(line))
                + b"".join(enc_coord(order, dims, c) for c in line)
            )
        return out
    if kind == "MultiPolygon":
        out = enc_header(order, 6, dims, flavor, srid) + pack_u32(order, len(data))
        for poly in data:
            out += enc_header(order, 3, dims, flavor, None) + pack_u32(order, len(poly))
            for ring in poly:
                out += pack_u32(order, len(ring)) + b"".join(enc_coord(order, dims, c) for c in ring)
        return out
    if kind == "GeometryCollection":
        out = enc_header(order, 7, dims, flavor, srid) + pack_u32(order, len(data))
        for m in data:
            out += enc_geom(m, order, flavor)
        return out
    raise ValueError(kind)


# Valid round-trip cases: (name, geom_tuple, order, flavor, geos_wkt_or_None)
VALID_CASES = [
    # All 7 types in 2D, covering both byte orders and both ISO/Extended flavors.
    ("point xy le iso", ("Point", "Xy", None, (1.5, -2.25)), LE, ISO, "POINT (1.5 -2.25)"),
    ("point xy be iso", ("Point", "Xy", None, (139.767125, 35.681236)), BE, ISO, "POINT (139.767125 35.681236)"),
    ("point xy le ext srid 4326", ("Point", "Xy", 4326, (-0.1, 51.5)), LE, EXT, "POINT (-0.1 51.5)"),
    ("point xy be ext srid 6677", ("Point", "Xy", 6677, (-5992.9196, -35363.2377)), BE, EXT, "POINT (-5992.9196 -35363.2377)"),
    ("linestring xy le iso", ("LineString", "Xy", None, [(0.0, 0.0), (10.0, 5.0), (20.0, 0.0)]), LE, ISO, "LINESTRING (0 0, 10 5, 20 0)"),
    ("linestring xy be ext srid 3857", ("LineString", "Xy", 3857, [(-100.5, 200.25), (300.75, -400.5)]), BE, EXT, "LINESTRING (-100.5 200.25, 300.75 -400.5)"),
    (
        "polygon with hole xy le iso",
        (
            "Polygon",
            "Xy",
            None,
            [
                [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0)],
                [(2.0, 2.0), (2.0, 4.0), (4.0, 4.0), (4.0, 2.0), (2.0, 2.0)],
            ],
        ),
        LE,
        ISO,
        "POLYGON ((0 0, 10 0, 10 10, 0 10, 0 0), (2 2, 2 4, 4 4, 4 2, 2 2))",
    ),
    (
        "polygon with hole xy be ext srid 4326",
        (
            "Polygon",
            "Xy",
            4326,
            [
                [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0)],
                [(2.0, 2.0), (2.0, 4.0), (4.0, 4.0), (4.0, 2.0), (2.0, 2.0)],
            ],
        ),
        BE,
        EXT,
        "POLYGON ((0 0, 10 0, 10 10, 0 10, 0 0), (2 2, 2 4, 4 4, 4 2, 2 2))",
    ),
    (
        "multipoint xy le iso",
        ("MultiPoint", "Xy", None, [(1.0, 2.0), (3.0, 4.0), (-5.0, 6.0)]),
        LE,
        ISO,
        "MULTIPOINT ((1 2), (3 4), (-5 6))",
    ),
    (
        "multipoint with empty member xy be ext",
        ("MultiPoint", "Xy", None, [(1.0, 2.0), None, (5.0, 6.0)]),
        BE,
        EXT,
        "MULTIPOINT ((1 2), EMPTY, (5 6))",
    ),
    (
        "multilinestring xy le ext srid 4326",
        ("MultiLineString", "Xy", 4326, [[(0.0, 0.0), (1.0, 1.0)], [(2.0, 2.0), (3.0, 0.0), (4.0, 2.0)]]),
        LE,
        EXT,
        "MULTILINESTRING ((0 0, 1 1), (2 2, 3 0, 4 2))",
    ),
    (
        "multilinestring xy be iso",
        ("MultiLineString", "Xy", None, [[(0.0, 0.0), (1.0, 1.0)], []]),
        BE,
        ISO,
        "MULTILINESTRING ((0 0, 1 1), EMPTY)",
    ),
    (
        "multipolygon xy le iso",
        (
            "MultiPolygon",
            "Xy",
            None,
            [
                [[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0), (0.0, 0.0)]],
                [
                    [(10.0, 10.0), (20.0, 10.0), (20.0, 20.0), (10.0, 20.0), (10.0, 10.0)],
                    [(12.0, 12.0), (12.0, 14.0), (14.0, 14.0), (14.0, 12.0), (12.0, 12.0)],
                ],
            ],
        ),
        LE,
        ISO,
        "MULTIPOLYGON (((0 0, 4 0, 4 4, 0 4, 0 0)), ((10 10, 20 10, 20 20, 10 20, 10 10), (12 12, 12 14, 14 14, 14 12, 12 12)))",
    ),
    (
        "multipolygon xy be ext srid 6677",
        (
            "MultiPolygon",
            "Xy",
            6677,
            [[[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0), (0.0, 0.0)]]],
        ),
        BE,
        EXT,
        "MULTIPOLYGON (((0 0, 4 0, 4 4, 0 4, 0 0)))",
    ),
    (
        "geometrycollection nested xy le iso",
        (
            "GeometryCollection",
            "Xy",
            None,
            [
                ("Point", "Xy", None, (1.0, 2.0)),
                ("LineString", "Xy", None, [(0.0, 0.0), (5.0, 5.0)]),
                ("GeometryCollection", "Xy", None, [("Point", "Xy", None, (9.0, 8.0))]),
            ],
        ),
        LE,
        ISO,
        "GEOMETRYCOLLECTION (POINT (1 2), LINESTRING (0 0, 5 5), GEOMETRYCOLLECTION (POINT (9 8)))",
    ),
    (
        "geometrycollection nested xy be ext srid 4326",
        (
            "GeometryCollection",
            "Xy",
            4326,
            [
                ("Point", "Xy", None, (1.0, 2.0)),
                ("Polygon", "Xy", None, [[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 0.0)]]),
            ],
        ),
        BE,
        EXT,
        "GEOMETRYCOLLECTION (POINT (1 2), POLYGON ((0 0, 2 0, 2 2, 0 0)))",
    ),
    # Z, M, and ZM across ISO & Extended and both byte orders.
    ("point z le iso", ("Point", "Xyz", None, (1.0, 2.0, 3.0)), LE, ISO, "POINT Z (1 2 3)"),
    ("point z be ext srid 4326", ("Point", "Xyz", 4326, (1.0, 2.0, 3.5)), BE, EXT, "POINT Z (1 2 3.5)"),
    ("point m le iso", ("Point", "Xym", None, (1.0, 2.0, 9.25)), LE, ISO, "POINT M (1 2 9.25)"),
    ("point m be ext srid 4326", ("Point", "Xym", 4326, (1.0, 2.0, 9.25)), BE, EXT, "POINT M (1 2 9.25)"),
    ("point zm le iso", ("Point", "Xyzm", None, (1.0, 2.0, 3.0, 4.0)), LE, ISO, "POINT ZM (1 2 3 4)"),
    ("point zm be ext srid 4326", ("Point", "Xyzm", 4326, (1.0, 2.0, 3.0, 4.0)), BE, EXT, "POINT ZM (1 2 3 4)"),
    ("linestring z be iso", ("LineString", "Xyz", None, [(0.0, 0.0, 1.0), (5.0, 6.0, 7.0)]), BE, ISO, "LINESTRING Z (0 0 1, 5 6 7)"),
    ("linestring m le ext", ("LineString", "Xym", None, [(0.0, 0.0, 10.0), (5.0, 6.0, 20.0)]), LE, EXT, "LINESTRING M (0 0 10, 5 6 20)"),
    ("polygon zm le iso", ("Polygon", "Xyzm", None, [[(0.0, 0.0, 1.0, 10.0), (1.0, 0.0, 2.0, 20.0), (0.0, 1.0, 3.0, 30.0), (0.0, 0.0, 1.0, 10.0)]]), LE, ISO, "POLYGON ZM ((0 0 1 10, 1 0 2 20, 0 1 3 30, 0 0 1 10))"),
    ("multipoint zm be ext srid 4326", ("MultiPoint", "Xyzm", 4326, [(1.0, 2.0, 3.0, 4.0), (5.0, 6.0, 7.0, 8.0)]), BE, EXT, "MULTIPOINT ZM ((1 2 3 4), (5 6 7 8))"),
    # Empty shapes across all 7 types and all 4 dimensions.
    ("point empty xy le iso", ("Point", "Xy", None, None), LE, ISO, "POINT EMPTY"),
    ("point empty xy be ext srid 4326", ("Point", "Xy", 4326, None), BE, EXT, "POINT EMPTY"),
    ("point empty z le iso", ("Point", "Xyz", None, None), LE, ISO, "POINT Z EMPTY"),
    ("point empty m be ext", ("Point", "Xym", None, None), BE, EXT, "POINT M EMPTY"),
    ("point empty zm le iso", ("Point", "Xyzm", None, None), LE, ISO, "POINT ZM EMPTY"),
    ("linestring empty xy le iso", ("LineString", "Xy", None, []), LE, ISO, "LINESTRING EMPTY"),
    ("linestring empty z be ext", ("LineString", "Xyz", None, []), BE, EXT, "LINESTRING Z EMPTY"),
    ("polygon empty xy le iso", ("Polygon", "Xy", None, []), LE, ISO, "POLYGON EMPTY"),
    ("multipoint empty xy be iso", ("MultiPoint", "Xy", None, []), BE, ISO, "MULTIPOINT EMPTY"),
    ("multilinestring empty xy le ext", ("MultiLineString", "Xy", None, []), LE, EXT, "MULTILINESTRING EMPTY"),
    ("multilinestring empty m le ext", ("MultiLineString", "Xym", None, []), LE, EXT, None),
    ("multipolygon empty xy be iso", ("MultiPolygon", "Xy", None, []), BE, ISO, "MULTIPOLYGON EMPTY"),
    ("multipolygon empty zm be iso", ("MultiPolygon", "Xyzm", None, []), BE, ISO, None),
    ("geometrycollection empty xy le ext srid 4326", ("GeometryCollection", "Xy", 4326, []), LE, EXT, "GEOMETRYCOLLECTION EMPTY"),
    # Exact bit preservation (-0.0, subnormal, large finite).
    (
        "bit fidelity negative zero and subnormal",
        ("Point", "Xyzm", None, (("bits", 0x8000000000000000), ("bits", 1), 1.0e100, -1.0e100)),
        LE,
        ISO,
        None,
    ),
]


def make_mixed_order_collection():
    # LE GeometryCollection containing one BE Point and one LE Point.
    return (
        enc_header(LE, 7, "Xy", ISO)
        + pack_u32(LE, 2)
        + enc_geom(("Point", "Xy", None, (1.0, 2.0)), BE, ISO)
        + enc_geom(("Point", "Xy", None, (3.0, 4.0)), LE, ISO)
    )


def make_depth_bytes(depth):
    out = b""
    for _ in range(depth):
        out += enc_header(LE, 7, "Xy", ISO) + pack_u32(LE, 1)
    out += enc_geom(("Point", "Xy", None, (1.0, 2.0)), LE, ISO)
    return out


def make_member_srid(base, srid, member):
    return enc_header(LE, base, "Xy", EXT, srid) + pack_u32(LE, 1) + enc_geom(member, LE, EXT)


# Error cases: (name, raw_bytes, expected_error_kind, extra_arg_or_None)
ERROR_CASES = [
    ("empty input", b"", "UnexpectedEnd", None),
    ("header truncated at 4 bytes", b"\x01\x01\x00\x00", "UnexpectedEnd", None),
    ("invalid byte order 2", b"\x02\x01\x00\x00\x00", "InvalidByteOrder", 2),
    ("invalid byte order 255", b"\xff\x01\x00\x00\x00", "InvalidByteOrder", 255),
    ("unknown type code 0", b"\x01" + pack_u32(LE, 0), "UnknownGeometryType", 0),
    ("unknown type code 8", b"\x01" + pack_u32(LE, 8), "UnknownGeometryType", 8),
    ("unknown type code 4001", b"\x01" + pack_u32(LE, 4001), "UnknownGeometryType", 4001),
    ("reserved flag bit set", b"\x01" + pack_u32(LE, 0x10000001), "UnknownGeometryType", 0x10000001),
    ("mixed ewkb z and iso z", b"\x01" + pack_u32(LE, 0x80000000 | 1001), "UnknownGeometryType", 0x80000000 | 1001),
    ("untrusted 4B points in 9-byte linestring", b"\x01" + pack_u32(LE, 2) + pack_u32(LE, 0xFFFFFFFF), "UnexpectedEnd", None),
    ("untrusted 4B rings in 9-byte polygon", b"\x01" + pack_u32(LE, 3) + pack_u32(LE, 0xFFFFFFFF), "UnexpectedEnd", None),
    ("untrusted 4B members in 9-byte multipoint", b"\x01" + pack_u32(LE, 4) + pack_u32(LE, 0xFFFFFFFF), "UnexpectedEnd", None),
    ("untrusted 4B members in 9-byte multilinestring", b"\x01" + pack_u32(LE, 5) + pack_u32(LE, 0xFFFFFFFF), "UnexpectedEnd", None),
    ("untrusted 4B members in 9-byte multipolygon", b"\x01" + pack_u32(LE, 6) + pack_u32(LE, 0xFFFFFFFF), "UnexpectedEnd", None),
    ("untrusted 4B members in 9-byte collection", b"\x01" + pack_u32(LE, 7) + pack_u32(LE, 0xFFFFFFFF), "UnexpectedEnd", None),
    (
        "wrong member type in multipoint",
        enc_header(LE, 4, "Xy", ISO) + pack_u32(LE, 1) + enc_geom(("LineString", "Xy", None, [(0.0, 0.0)]), LE, ISO),
        "UnexpectedMemberType",
        (1, 2),
    ),
    (
        "wrong member type in multilinestring",
        enc_header(LE, 5, "Xy", ISO) + pack_u32(LE, 1) + enc_geom(("Point", "Xy", None, (0.0, 0.0)), LE, ISO),
        "UnexpectedMemberType",
        (2, 1),
    ),
    (
        "wrong member type in multipolygon",
        enc_header(LE, 6, "Xy", ISO) + pack_u32(LE, 1) + enc_geom(("LineString", "Xy", None, []), LE, ISO),
        "UnexpectedMemberType",
        (3, 2),
    ),
    (
        "mixed dimensions in multipoint",
        enc_header(LE, 4, "Xy", ISO) + pack_u32(LE, 1) + enc_geom(("Point", "Xyz", None, (1.0, 2.0, 3.0)), LE, ISO),
        "MixedDimensions",
        None,
    ),
    (
        "mixed dimensions in multilinestring",
        enc_header(LE, 5, "Xyz", ISO) + pack_u32(LE, 1) + enc_geom(("LineString", "Xy", None, []), LE, ISO),
        "MixedDimensions",
        None,
    ),
    (
        "mixed dimensions in multipolygon",
        enc_header(LE, 6, "Xym", ISO) + pack_u32(LE, 1) + enc_geom(("Polygon", "Xyzm", None, []), LE, ISO),
        "MixedDimensions",
        None,
    ),
    (
        "member srid differs from its multipoint",
        make_member_srid(4, 4326, ("Point", "Xy", 6677, (1.0, 2.0))),
        "MixedSrids",
        None,
    ),
    (
        "member srid in a multilinestring without one",
        make_member_srid(5, None, ("LineString", "Xy", 4326, [])),
        "MixedSrids",
        None,
    ),
    (
        "member srid differs from its multipolygon",
        make_member_srid(6, 4326, ("Polygon", "Xy", 3857, [])),
        "MixedSrids",
        None,
    ),
    ("nesting depth 33 exceeds limit 32", make_depth_bytes(33), "MaxDepthExceeded", None),
    ("trailing byte after point", enc_geom(("Point", "Xy", None, (1.0, 2.0)), LE, ISO) + b"\x00", "TrailingBytes", 1),
    ("trailing 3 bytes after empty linestring", enc_geom(("LineString", "Xy", None, []), LE, ISO) + b"\x01\x02\x03", "TrailingBytes", 3),
]


def load_geos():
    """Return a thin GEOS helper using shapely if installed, else libgeos_c via ctypes."""
    try:
        import shapely

        def roundtrip_geos(wkb_bytes, wkt, order, flavor, srid):
            g_from_wkb = shapely.from_wkb(wkb_bytes)
            g_from_wkt = shapely.from_wkt(wkt)
            if srid is not None:
                g_from_wkt = shapely.set_srid(g_from_wkt, srid)
            assert shapely.equals_exact(g_from_wkb, g_from_wkt, 0.0), (wkt, shapely.to_wkt(g_from_wkb))
            assert shapely.get_srid(g_from_wkb) == (srid or 0)
            geos_wkb = shapely.to_wkb(
                g_from_wkt,
                byte_order=1 if order == LE else 0,
                flavor="iso" if flavor == ISO else "extended",
                include_srid=(srid is not None and flavor == EXT),
                output_dimension=4,
            )
            assert geos_wkb == wkb_bytes, (wkt, geos_wkb.hex(), wkb_bytes.hex())

        return f"Shapely {shapely.__version__} / GEOS {'.'.join(map(str, shapely.geos_version))}", roundtrip_geos
    except ImportError:
        pass

    candidates = []
    if os.environ.get("GEOS_C_LIB"):
        candidates.append(os.environ["GEOS_C_LIB"])
    candidates.extend([
        "/tmp/geos-build/build/lib/libgeos_c.so",
        "libgeos_c.so.1",
        "libgeos_c.so",
    ])
    lib = None
    for path in candidates:
        try:
            lib = ctypes.CDLL(path)
            break
        except OSError:
            continue
    if lib is None:
        sys.exit("GEOS check requires shapely or libgeos_c.so (set GEOS_C_LIB)")

    lib.GEOS_init_r.restype = ctypes.c_void_p
    lib.GEOS_finish_r.argtypes = [ctypes.c_void_p]
    lib.GEOSversion.restype = ctypes.c_char_p
    lib.GEOSWKTReader_create_r.argtypes = [ctypes.c_void_p]
    lib.GEOSWKTReader_create_r.restype = ctypes.c_void_p
    lib.GEOSWKTReader_read_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_char_p]
    lib.GEOSWKTReader_read_r.restype = ctypes.c_void_p
    lib.GEOSWKTReader_destroy_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
    lib.GEOSWKBReader_create_r.argtypes = [ctypes.c_void_p]
    lib.GEOSWKBReader_create_r.restype = ctypes.c_void_p
    lib.GEOSWKBReader_read_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_char_p, ctypes.c_size_t]
    lib.GEOSWKBReader_read_r.restype = ctypes.c_void_p
    lib.GEOSWKBReader_destroy_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
    lib.GEOSWKBWriter_create_r.argtypes = [ctypes.c_void_p]
    lib.GEOSWKBWriter_create_r.restype = ctypes.c_void_p
    lib.GEOSWKBWriter_setOutputDimension_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_int]
    lib.GEOSWKBWriter_setByteOrder_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_int]
    lib.GEOSWKBWriter_setFlavor_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_int]
    lib.GEOSWKBWriter_setIncludeSRID_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_char]
    lib.GEOSWKBWriter_write_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p, ctypes.POINTER(ctypes.c_size_t)]
    lib.GEOSWKBWriter_write_r.restype = ctypes.POINTER(ctypes.c_ubyte)
    lib.GEOSWKBWriter_destroy_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
    lib.GEOSSetSRID_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_int]
    lib.GEOSGetSRID_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
    lib.GEOSGetSRID_r.restype = ctypes.c_int
    lib.GEOSEqualsIdentical_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p, ctypes.c_void_p]
    lib.GEOSEqualsIdentical_r.restype = ctypes.c_char
    lib.GEOSGeom_destroy_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
    lib.GEOSFree_r.argtypes = [ctypes.c_void_p, ctypes.c_void_p]

    version = f"GEOS {lib.GEOSversion().decode()}"

    def roundtrip_geos(wkb_bytes, wkt, order, flavor, srid):
        ctx = lib.GEOS_init_r()
        wkt_r = lib.GEOSWKTReader_create_r(ctx)
        wkb_r = lib.GEOSWKBReader_create_r(ctx)
        wkb_w = lib.GEOSWKBWriter_create_r(ctx)
        try:
            g_wkt = lib.GEOSWKTReader_read_r(ctx, wkt_r, wkt.encode())
            assert g_wkt, f"GEOS failed to parse WKT: {wkt}"
            if srid is not None:
                lib.GEOSSetSRID_r(ctx, g_wkt, srid)

            # 1) GEOS writes WKB -> must match our case bytes verbatim!
            lib.GEOSWKBWriter_setOutputDimension_r(ctx, wkb_w, 4)
            lib.GEOSWKBWriter_setByteOrder_r(ctx, wkb_w, 1 if order == LE else 0)
            lib.GEOSWKBWriter_setFlavor_r(ctx, wkb_w, 2 if flavor == ISO else 1)
            lib.GEOSWKBWriter_setIncludeSRID_r(ctx, wkb_w, 1 if (srid is not None and flavor == EXT) else 0)
            sz = ctypes.c_size_t(0)
            ptr = lib.GEOSWKBWriter_write_r(ctx, wkb_w, g_wkt, ctypes.byref(sz))
            assert ptr, f"GEOS failed to write WKB for {wkt}"
            geos_wkb = bytes(ptr[: sz.value])
            lib.GEOSFree_r(ctx, ptr)
            assert geos_wkb == wkb_bytes, (
                f"GEOS WKB mismatch for {wkt} ({order}, {flavor}, srid={srid}):\n"
                f"  GEOS: {geos_wkb.hex()}\n  OURS: {wkb_bytes.hex()}"
            )

            # 2) Our WKB bytes read back into GEOS -> identical geometry & SRID!
            g_wkb = lib.GEOSWKBReader_read_r(ctx, wkb_r, wkb_bytes, len(wkb_bytes))
            assert g_wkb, f"GEOS failed to read WKB for {wkt}"
            eq = lib.GEOSEqualsIdentical_r(ctx, g_wkt, g_wkb)
            assert eq == b"\x01", f"GEOS EqualsIdentical failed for {wkt}"
            got_srid = lib.GEOSGetSRID_r(ctx, g_wkb)
            assert got_srid == (srid or 0), f"SRID mismatch: {got_srid} != {srid or 0}"
            lib.GEOSGeom_destroy_r(ctx, g_wkb)
            lib.GEOSGeom_destroy_r(ctx, g_wkt)
        finally:
            lib.GEOSWKBWriter_destroy_r(ctx, wkb_w)
            lib.GEOSWKBReader_destroy_r(ctx, wkb_r)
            lib.GEOSWKTReader_destroy_r(ctx, wkt_r)
            lib.GEOS_finish_r(ctx)

    return version, roundtrip_geos


def fmt_bytes_blood(b):
    return "[" + ", ".join(f"0x{x:02x}u8" for x in b) + "]"


def fmt_bytes_rust(b):
    return "&[" + ", ".join(f"0x{x:02x}" for x in b) + "]"


REPEATED_SRID = make_member_srid(4, 4326, ("Point", "Xy", 4326, (1.0, 2.0)))
REPEATED_SRID_ONCE = enc_geom(("MultiPoint", "Xy", 4326, [(1.0, 2.0)]), LE, EXT)


def fmt_err_blood(kind, extra):
    if kind == "InvalidByteOrder":
        return f"WkbError.InvalidByteOrder {{ value: {extra}u8 }}"
    if kind == "UnknownGeometryType":
        return f"WkbError.UnknownGeometryType {{ code: 0x{extra:08x}u32 }}"
    if kind == "UnexpectedMemberType":
        return f"WkbError.UnexpectedMemberType {{ expected: {extra[0]}u32, found: {extra[1]}u32 }}"
    if kind == "TrailingBytes":
        return f"WkbError.TrailingBytes {{ count: {extra}u64 }}"
    return f"WkbError.{kind}"


def fmt_err_rust(kind, extra):
    if kind == "InvalidByteOrder":
        return f"WkbError::InvalidByteOrder {{ value: {extra} }}"
    if kind == "UnknownGeometryType":
        return f"WkbError::UnknownGeometryType {{ code: 0x{extra:08x} }}"
    if kind == "UnexpectedMemberType":
        return f"WkbError::UnexpectedMemberType {{ expected: {extra[0]}, found: {extra[1]} }}"
    if kind == "TrailingBytes":
        return f"WkbError::TrailingBytes {{ count: {extra} }}"
    return f"WkbError::{kind}"


def write_blood_tests():
    lines = [
        "// Generated by compare/wkb/cases.py — do not edit by hand.",
        "namespace plasma",
        "",
        "priv fn acc_check_roundtrip(raw: [u8], order: ByteOrder, flavor: WkbFlavor, dims: Dimensions, srid: Option<u32>) fails { WkbError } {",
        "    for cut in 0u64..raw.len() {",
        "        let tr = try read_wkb(raw[0u64..cut])",
        "        assert tr.err() == .Some(WkbError.UnexpectedEnd)",
        "    }",
        "    let g = read_wkb(raw)?",
        "    assert g.dims == dims",
        "    assert g.srid == srid",
        "    let out = write_wkb(g, WkbWriteOptions { byte_order: order, flavor })?",
        "    assert out.view_of() == raw",
        "}",
        "",
    ]
    for name, geom, order, flavor, _ in VALID_CASES:
        raw = enc_geom(geom, order, flavor)
        _, dims, srid, _ = geom
        srid_s = f".Some({srid}u32)" if srid is not None else ".None"
        lines.append(f'test "wkb acceptance valid: {name}" {{')
        lines.append(f"    let raw: Vec<u8> = {fmt_bytes_blood(raw)}")
        lines.append(f"    acc_check_roundtrip(raw.view_of(), ByteOrder.{order}, WkbFlavor.{flavor}, Dimensions.{dims}, {srid_s})?")
        lines.append("}")
        lines.append("")

    # Mixed byte order collection read + canonical LE ISO rewrite.
    mixed = make_mixed_order_collection()
    mixed_le = enc_geom(
        ("GeometryCollection", "Xy", None, [("Point", "Xy", None, (1.0, 2.0)), ("Point", "Xy", None, (3.0, 4.0))]),
        LE,
        ISO,
    )
    lines.append('test "wkb acceptance valid: mixed byte order inside collection" {')
    lines.append(f"    let raw: Vec<u8> = {fmt_bytes_blood(mixed)}")
    lines.append(f"    let want_le: Vec<u8> = {fmt_bytes_blood(mixed_le)}")
    lines.append("    let g = read_wkb(raw.view_of())?")
    lines.append("    let out = write_wkb(g, WkbWriteOptions { byte_order: ByteOrder.LittleEndian, flavor: WkbFlavor.Iso })?")
    lines.append("    assert out.view_of() == want_le.view_of()")
    lines.append("}")
    lines.append("")

    # Exact depth 32 succeeds.
    d32 = make_depth_bytes(32)
    lines.append('test "wkb acceptance valid: collection depth exactly 32" {')
    lines.append(f"    let raw: Vec<u8> = {fmt_bytes_blood(d32)}")
    lines.append("    let g = read_wkb(raw.view_of())?")
    lines.append("    let out = write_wkb(g, WkbWriteOptions { byte_order: ByteOrder.LittleEndian, flavor: WkbFlavor.Iso })?")
    lines.append("    assert out.view_of() == raw.view_of()")
    lines.append("}")
    lines.append("")

    # Empty points decode to Point(None), and a partial-NaN 3D point decodes to Point(Some).
    pt_empty_2d = enc_geom(("Point", "Xy", None, None), LE, ISO)
    pt_empty_3d = enc_geom(("Point", "Xyz", None, None), LE, ISO)
    pt_partial_nan = enc_geom(("Point", "Xyz", None, (1.0, 2.0, float("nan"))), LE, ISO)
    lines.append('test "wkb acceptance valid: empty point is None and partial NaN is Some" {')
    lines.append(f"    let e2: Vec<u8> = {fmt_bytes_blood(pt_empty_2d)}")
    lines.append("    let g2 = read_wkb(e2.view_of())?")
    lines.append("    assert g2.shape is WkbShape.Point(.None)")
    lines.append(f"    let e3: Vec<u8> = {fmt_bytes_blood(pt_empty_3d)}")
    lines.append("    let g3 = read_wkb(e3.view_of())?")
    lines.append("    assert g3.shape is WkbShape.Point(.None)")
    lines.append(f"    let pnan: Vec<u8> = {fmt_bytes_blood(pt_partial_nan)}")
    lines.append("    let gp = read_wkb(pnan.view_of())?")
    lines.append("    match gp.shape {")
    lines.append("        WkbShape.Point(.Some(c)) => {")
    lines.append("            assert c.x.to_bits() == 1.0f64.to_bits()")
    lines.append("            assert c.y.to_bits() == 2.0f64.to_bits()")
    lines.append("            assert c.z.is_nan()")
    lines.append("        }")
    lines.append("        _ => assert false,")
    lines.append("    }")
    lines.append("    let out = write_wkb(gp, WkbWriteOptions { byte_order: ByteOrder.LittleEndian, flavor: WkbFlavor.Iso })?")
    lines.append("    assert out.view_of() == pnan.view_of()")
    lines.append("}")
    lines.append("")

    # A member may repeat its parent's SRID. Writing it back names the SRID once.
    lines.append('test "wkb acceptance valid: multipoint member repeats its srid" {')
    lines.append(f"    let raw: Vec<u8> = {fmt_bytes_blood(REPEATED_SRID)}")
    lines.append(f"    let want: Vec<u8> = {fmt_bytes_blood(REPEATED_SRID_ONCE)}")
    lines.append("    let g = read_wkb(raw.view_of())?")
    lines.append("    assert g.srid == .Some(4326u32)")
    lines.append("    let out = write_wkb(g, WkbWriteOptions { byte_order: ByteOrder.LittleEndian, flavor: WkbFlavor.Extended })?")
    lines.append("    assert out.view_of() == want.view_of()")
    lines.append("}")
    lines.append("")

    # SRID not supported in ISO (top-level and nested inside collection).
    srid_raw = enc_geom(("Point", "Xy", 4326, (1.0, 2.0)), LE, EXT)
    nested_srid_raw = enc_geom(
        ("GeometryCollection", "Xy", None, [("Point", "Xy", 4326, (1.0, 2.0))]),
        LE,
        EXT,
    )
    lines.append('test "wkb acceptance error: srid refused when writing iso" {')
    lines.append(f"    let raw_top: Vec<u8> = {fmt_bytes_blood(srid_raw)}")
    lines.append("    let g_top = read_wkb(raw_top.view_of())?")
    lines.append("    assert (try write_wkb(g_top, WkbWriteOptions { byte_order: ByteOrder.LittleEndian, flavor: WkbFlavor.Iso })).err() == .Some(WkbError.SridNotSupportedInIso)")
    lines.append(f"    let raw_nested: Vec<u8> = {fmt_bytes_blood(nested_srid_raw)}")
    lines.append("    let g_nested = read_wkb(raw_nested.view_of())?")
    lines.append("    assert (try write_wkb(g_nested, WkbWriteOptions { byte_order: ByteOrder.LittleEndian, flavor: WkbFlavor.Iso })).err() == .Some(WkbError.SridNotSupportedInIso)")
    lines.append("}")
    lines.append("")

    for name, raw, kind, extra in ERROR_CASES:
        lines.append(f'test "wkb acceptance error: {name}" {{')
        lines.append(f"    let raw: Vec<u8> = {fmt_bytes_blood(raw)}")
        lines.append(f"    assert (try read_wkb(raw.view_of())).err() == .Some({fmt_err_blood(kind, extra)})")
        lines.append("}")
        lines.append("")

    BLOOD_TESTS.write_text("\n".join(lines))


def write_rust_tests():
    lines = [
        "// Generated by compare/wkb/cases.py — do not edit by hand.",
        "use plasma_wkb::{ByteOrder, Dimensions, WkbError, WkbFlavor, WkbShape, WkbWriteOptions, read_wkb, write_wkb};",
        "",
        "fn acc_check_roundtrip(raw: &[u8], order: ByteOrder, flavor: WkbFlavor, dims: Dimensions, srid: Option<u32>) {",
        "    for cut in 0..raw.len() {",
        "        assert_eq!(read_wkb(&raw[..cut]).unwrap_err(), WkbError::UnexpectedEnd, \"cut={cut}\");",
        "    }",
        "    let g = read_wkb(raw).expect(\"valid wkb\");",
        "    assert_eq!(g.dims, dims);",
        "    assert_eq!(g.srid, srid);",
        "    let out = write_wkb(&g, WkbWriteOptions { byte_order: order, flavor }).expect(\"write wkb\");",
        "    assert_eq!(out, raw);",
        "}",
        "",
    ]
    for idx, (name, geom, order, flavor, _) in enumerate(VALID_CASES):
        fn_name = "valid_" + "".join(c.lower() if c.isalnum() else "_" for c in name) + f"_{idx}"
        raw = enc_geom(geom, order, flavor)
        _, dims, srid, _ = geom
        srid_s = f"Some({srid})" if srid is not None else "None"
        lines.append("#[test]")
        lines.append(f"fn {fn_name}() {{")
        lines.append(f"    let raw: &[u8] = {fmt_bytes_rust(raw)};")
        lines.append(f"    acc_check_roundtrip(raw, ByteOrder::{order}, WkbFlavor::{flavor}, Dimensions::{dims}, {srid_s});")
        lines.append("}")
        lines.append("")

    mixed = make_mixed_order_collection()
    mixed_le = enc_geom(
        ("GeometryCollection", "Xy", None, [("Point", "Xy", None, (1.0, 2.0)), ("Point", "Xy", None, (3.0, 4.0))]),
        LE,
        ISO,
    )
    lines.append("#[test]")
    lines.append("fn valid_mixed_byte_order_collection() {")
    lines.append(f"    let raw: &[u8] = {fmt_bytes_rust(mixed)};")
    lines.append(f"    let want_le: &[u8] = {fmt_bytes_rust(mixed_le)};")
    lines.append("    let g = read_wkb(raw).unwrap();")
    lines.append("    let out = write_wkb(&g, WkbWriteOptions { byte_order: ByteOrder::LittleEndian, flavor: WkbFlavor::Iso }).unwrap();")
    lines.append("    assert_eq!(out, want_le);")
    lines.append("}")
    lines.append("")

    d32 = make_depth_bytes(32)
    lines.append("#[test]")
    lines.append("fn valid_collection_depth_32() {")
    lines.append(f"    let raw: &[u8] = {fmt_bytes_rust(d32)};")
    lines.append("    let g = read_wkb(raw).unwrap();")
    lines.append("    let out = write_wkb(&g, WkbWriteOptions { byte_order: ByteOrder::LittleEndian, flavor: WkbFlavor::Iso }).unwrap();")
    lines.append("    assert_eq!(out, raw);")
    lines.append("}")
    lines.append("")

    pt_empty_2d = enc_geom(("Point", "Xy", None, None), LE, ISO)
    pt_empty_3d = enc_geom(("Point", "Xyz", None, None), LE, ISO)
    pt_partial_nan = enc_geom(("Point", "Xyz", None, (1.0, 2.0, float("nan"))), LE, ISO)
    lines.append("#[test]")
    lines.append("fn valid_empty_point_none_and_partial_nan_some() {")
    lines.append(f"    let g2 = read_wkb({fmt_bytes_rust(pt_empty_2d)}).unwrap();")
    lines.append("    assert!(matches!(g2.shape, WkbShape::Point(None)));")
    lines.append(f"    let g3 = read_wkb({fmt_bytes_rust(pt_empty_3d)}).unwrap();")
    lines.append("    assert!(matches!(g3.shape, WkbShape::Point(None)));")
    lines.append(f"    let pnan: &[u8] = {fmt_bytes_rust(pt_partial_nan)};")
    lines.append("    let gp = read_wkb(pnan).unwrap();")
    lines.append("    match gp.shape {")
    lines.append("        WkbShape::Point(Some(c)) => {")
    lines.append("            assert_eq!(c.x.to_bits(), 1.0f64.to_bits());")
    lines.append("            assert_eq!(c.y.to_bits(), 2.0f64.to_bits());")
    lines.append("            assert!(c.z.is_nan());")
    lines.append("        }")
    lines.append("        _ => panic!(\"expected Point(Some)\"),")
    lines.append("    }")
    lines.append("    let out = write_wkb(&gp, WkbWriteOptions { byte_order: ByteOrder::LittleEndian, flavor: WkbFlavor::Iso }).unwrap();")
    lines.append("    assert_eq!(out, pnan);")
    lines.append("}")
    lines.append("")

    lines.append("#[test]")
    lines.append("fn valid_multipoint_member_repeats_its_srid() {")
    lines.append(f"    let g = read_wkb({fmt_bytes_rust(REPEATED_SRID)}).unwrap();")
    lines.append("    assert_eq!(g.srid, Some(4326));")
    lines.append("    let out = write_wkb(&g, WkbWriteOptions { byte_order: ByteOrder::LittleEndian, flavor: WkbFlavor::Extended }).unwrap();")
    lines.append(f"    assert_eq!(out, {fmt_bytes_rust(REPEATED_SRID_ONCE)});")
    lines.append("}")
    lines.append("")

    srid_raw = enc_geom(("Point", "Xy", 4326, (1.0, 2.0)), LE, EXT)
    nested_srid_raw = enc_geom(
        ("GeometryCollection", "Xy", None, [("Point", "Xy", 4326, (1.0, 2.0))]),
        LE,
        EXT,
    )
    lines.append("#[test]")
    lines.append("fn error_srid_refused_in_iso() {")
    lines.append(f"    let g_top = read_wkb({fmt_bytes_rust(srid_raw)}).unwrap();")
    lines.append("    assert_eq!(write_wkb(&g_top, WkbWriteOptions { byte_order: ByteOrder::LittleEndian, flavor: WkbFlavor::Iso }).unwrap_err(), WkbError::SridNotSupportedInIso);")
    lines.append(f"    let g_nested = read_wkb({fmt_bytes_rust(nested_srid_raw)}).unwrap();")
    lines.append("    assert_eq!(write_wkb(&g_nested, WkbWriteOptions { byte_order: ByteOrder::LittleEndian, flavor: WkbFlavor::Iso }).unwrap_err(), WkbError::SridNotSupportedInIso);")
    lines.append("}")
    lines.append("")

    for idx, (name, raw, kind, extra) in enumerate(ERROR_CASES):
        fn_name = "error_" + "".join(c.lower() if c.isalnum() else "_" for c in name) + f"_{idx}"
        lines.append("#[test]")
        lines.append(f"fn {fn_name}() {{")
        lines.append(f"    let raw: &[u8] = {fmt_bytes_rust(raw)};")
        lines.append(f"    assert_eq!(read_wkb(raw).unwrap_err(), {fmt_err_rust(kind, extra)});")
        lines.append("}")
        lines.append("")

    RUST_TESTS.parent.mkdir(parents=True, exist_ok=True)
    RUST_TESTS.write_text("\n".join(lines))


def main():
    check_geos = "--check" in sys.argv[1:]
    if check_geos:
        version, roundtrip_geos = load_geos()
        checked = 0
        for name, geom, order, flavor, wkt in VALID_CASES:
            if wkt is None:
                continue
            raw = enc_geom(geom, order, flavor)
            _, _, srid, _ = geom
            roundtrip_geos(raw, wkt, order, flavor, srid)
            checked += 1
        print(f"GEOS check OK ({version}): verified {checked} valid WKB cases bidirectionally")
    write_blood_tests()
    write_rust_tests()
    total = len(VALID_CASES) + 3 + 1 + 1 + len(ERROR_CASES)
    print(f"Wrote {total} acceptance cases to {BLOOD_TESTS.relative_to(HERE.parent.parent)} and {RUST_TESTS.relative_to(HERE.parent.parent)}")


if __name__ == "__main__":
    main()
