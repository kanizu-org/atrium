//! Acceptance tests for CHANGE.md (`read_wkb_with` and `WkbReadOptions`).

use plasma_wkb::{
    ByteOrder, Dimensions, WKB_MAX_DEPTH, WkbError, WkbFlavor, WkbGeometry, WkbReadOptions,
    WkbShape, WkbWriteOptions, coord_xy, read_wkb, read_wkb_with, write_wkb,
};

fn nested_collection(depth: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for _ in 0..depth {
        out.push(1u8);
        out.extend_from_slice(&7u32.to_le_bytes());
        out.extend_from_slice(&1u32.to_le_bytes());
    }
    out.push(1u8);
    out.extend_from_slice(&1u32.to_le_bytes());
    out.extend_from_slice(&1.0f64.to_bits().to_le_bytes());
    out.extend_from_slice(&2.0f64.to_bits().to_le_bytes());
    out
}

fn empty_collection() -> Vec<u8> {
    vec![1, 7, 0, 0, 0, 0, 0, 0, 0]
}

fn point_le_iso() -> Vec<u8> {
    let g = WkbGeometry {
        dims: Dimensions::Xy,
        srid: None,
        shape: WkbShape::Point(Some(coord_xy(3.5, -4.25))),
    };
    write_wkb(
        &g,
        WkbWriteOptions {
            byte_order: ByteOrder::LittleEndian,
            flavor: WkbFlavor::Iso,
        },
    )
    .unwrap()
}

#[test]
fn max_depth_zero_allows_point_and_empty_collection_refuses_non_empty() {
    let opts = WkbReadOptions {
        max_depth: 0,
        allow_trailing: false,
        force_srid: None,
    };
    let g_pt = read_wkb_with(&point_le_iso(), opts).unwrap();
    assert_eq!(g_pt.dims, Dimensions::Xy);

    let g_empty = read_wkb_with(&empty_collection(), opts).unwrap();
    assert!(matches!(g_empty.shape, WkbShape::GeometryCollection(_)));

    assert_eq!(
        read_wkb_with(&nested_collection(1), opts).unwrap_err(),
        WkbError::MaxDepthExceeded
    );
}

#[test]
fn custom_max_depth_boundary() {
    let opts = WkbReadOptions {
        max_depth: 2,
        allow_trailing: false,
        force_srid: None,
    };
    assert!(read_wkb_with(&nested_collection(2), opts).is_ok());
    assert_eq!(
        read_wkb_with(&nested_collection(3), opts).unwrap_err(),
        WkbError::MaxDepthExceeded
    );
}

#[test]
fn allow_trailing_toggles_extra_byte_handling() {
    let mut buf = point_le_iso();
    buf.extend_from_slice(&[0xAA, 0xBB, 0xCC]);

    let strict = WkbReadOptions {
        max_depth: WKB_MAX_DEPTH,
        allow_trailing: false,
        force_srid: None,
    };
    assert_eq!(
        read_wkb_with(&buf, strict).unwrap_err(),
        WkbError::TrailingBytes { count: 3 }
    );

    let lenient = WkbReadOptions {
        max_depth: WKB_MAX_DEPTH,
        allow_trailing: true,
        force_srid: None,
    };
    let g = read_wkb_with(&buf, lenient).unwrap();
    match g.shape {
        WkbShape::Point(Some(c)) => {
            assert_eq!(c.x.to_bits(), 3.5f64.to_bits());
            assert_eq!(c.y.to_bits(), (-4.25f64).to_bits());
        }
        _ => panic!("expected Point(Some)"),
    }
}

#[test]
fn force_srid_stamps_top_level_only_and_preserves_nested_srids() {
    let stamped = read_wkb_with(
        &point_le_iso(),
        WkbReadOptions {
            max_depth: WKB_MAX_DEPTH,
            allow_trailing: false,
            force_srid: Some(3857),
        },
    )
    .unwrap();
    assert_eq!(stamped.srid, Some(3857));

    let col = WkbGeometry {
        dims: Dimensions::Xy,
        srid: Some(4326),
        shape: WkbShape::GeometryCollection(vec![WkbGeometry {
            dims: Dimensions::Xy,
            srid: Some(6677),
            shape: WkbShape::Point(Some(coord_xy(1.0, 2.0))),
        }]),
    };
    let raw = write_wkb(
        &col,
        WkbWriteOptions {
            byte_order: ByteOrder::LittleEndian,
            flavor: WkbFlavor::Extended,
        },
    )
    .unwrap();
    let overridden = read_wkb_with(
        &raw,
        WkbReadOptions {
            max_depth: WKB_MAX_DEPTH,
            allow_trailing: false,
            force_srid: Some(3857),
        },
    )
    .unwrap();
    assert_eq!(overridden.srid, Some(3857));
    match overridden.shape {
        WkbShape::GeometryCollection(members) => {
            assert_eq!(members.len(), 1);
            assert_eq!(members[0].srid, Some(6677));
        }
        _ => panic!("expected GeometryCollection"),
    }
}

#[test]
fn force_srid_none_preserves_decoded_srid() {
    let pt = WkbGeometry {
        dims: Dimensions::Xy,
        srid: Some(4326),
        shape: WkbShape::Point(Some(coord_xy(1.0, 2.0))),
    };
    let raw = write_wkb(
        &pt,
        WkbWriteOptions {
            byte_order: ByteOrder::LittleEndian,
            flavor: WkbFlavor::Extended,
        },
    )
    .unwrap();
    let got = read_wkb_with(
        &raw,
        WkbReadOptions {
            max_depth: WKB_MAX_DEPTH,
            allow_trailing: false,
            force_srid: None,
        },
    )
    .unwrap();
    assert_eq!(got.srid, Some(4326));
}

#[test]
fn read_wkb_behavior_unchanged() {
    let mut buf = point_le_iso();
    buf.push(0x00);
    assert_eq!(
        read_wkb(&buf).unwrap_err(),
        WkbError::TrailingBytes { count: 1 }
    );
    assert_eq!(
        read_wkb(&nested_collection(33)).unwrap_err(),
        WkbError::MaxDepthExceeded
    );
}
