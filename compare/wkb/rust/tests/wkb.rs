use plasma_wkb::{
    ByteOrder, Coord, Dimensions, WKB_MAX_DEPTH, WkbError, WkbFlavor, WkbGeometry, WkbShape,
    WkbWriteOptions, coord_xy, coord_xyz, coord_xyzm, read_wkb, write_wkb,
};

fn coord_bits_eq(a: Coord, b: Coord, dims: Dimensions) -> bool {
    if a.x.to_bits() != b.x.to_bits() || a.y.to_bits() != b.y.to_bits() {
        return false;
    }
    match dims {
        Dimensions::Xy => true,
        Dimensions::Xyz => a.z.to_bits() == b.z.to_bits(),
        Dimensions::Xym => a.m.to_bits() == b.m.to_bits(),
        Dimensions::Xyzm => a.z.to_bits() == b.z.to_bits() && a.m.to_bits() == b.m.to_bits(),
    }
}

fn geom_bits_eq(a: &WkbGeometry, b: &WkbGeometry) -> bool {
    if a.dims != b.dims || a.srid != b.srid {
        return false;
    }
    match (&a.shape, &b.shape) {
        (WkbShape::Point(pa), WkbShape::Point(pb)) => match (*pa, *pb) {
            (None, None) => true,
            (Some(ca), Some(cb)) => coord_bits_eq(ca, cb, a.dims),
            _ => false,
        },
        (WkbShape::LineString(la), WkbShape::LineString(lb)) => {
            la.len() == lb.len()
                && la
                    .iter()
                    .zip(lb.iter())
                    .all(|(&x, &y)| coord_bits_eq(x, y, a.dims))
        }
        (WkbShape::GeometryCollection(ma), WkbShape::GeometryCollection(mb)) => {
            ma.len() == mb.len() && ma.iter().zip(mb.iter()).all(|(x, y)| geom_bits_eq(x, y))
        }
        _ => false,
    }
}

#[test]
fn roundtrip_all_flavors_orders_and_bits() {
    let sample = WkbGeometry {
        dims: Dimensions::Xyzm,
        srid: None,
        shape: WkbShape::LineString(vec![
            coord_xyzm(-0.0, 1.5, -2.25, f64::from_bits(1)),
            coord_xyzm(139.767125, 35.681236, 42.125, 1000.0),
        ]),
    };
    for order in [ByteOrder::LittleEndian, ByteOrder::BigEndian] {
        for flavor in [WkbFlavor::Iso, WkbFlavor::Extended] {
            let bytes = write_wkb(&sample, WkbWriteOptions { byte_order: order, flavor }).unwrap();
            for cut in 0..bytes.len() {
                assert_eq!(read_wkb(&bytes[..cut]).unwrap_err(), WkbError::UnexpectedEnd);
            }
            let back = read_wkb(&bytes).unwrap();
            assert!(geom_bits_eq(&sample, &back));
        }
    }

    let with_srid = WkbGeometry {
        dims: Dimensions::Xyz,
        srid: Some(6677),
        shape: WkbShape::Point(Some(coord_xyz(-5992.9196, -35363.2377, 12.5))),
    };
    assert_eq!(
        write_wkb(
            &with_srid,
            WkbWriteOptions {
                byte_order: ByteOrder::LittleEndian,
                flavor: WkbFlavor::Iso,
            }
        )
        .unwrap_err(),
        WkbError::SridNotSupportedInIso
    );
}

#[test]
fn untrusted_counts_fail_without_allocating() {
    for ty in 2u8..=7u8 {
        let bad = [1u8, ty, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF];
        assert_eq!(read_wkb(&bad).unwrap_err(), WkbError::UnexpectedEnd);
    }
}

#[test]
fn depth_limit_32_ok_33_err() {
    let opts = WkbWriteOptions {
        byte_order: ByteOrder::LittleEndian,
        flavor: WkbFlavor::Iso,
    };
    let mut g = WkbGeometry {
        dims: Dimensions::Xy,
        srid: None,
        shape: WkbShape::Point(Some(coord_xy(1.0, 2.0))),
    };
    for _ in 0..WKB_MAX_DEPTH {
        g = WkbGeometry {
            dims: Dimensions::Xy,
            srid: None,
            shape: WkbShape::GeometryCollection(vec![g]),
        };
    }
    let bytes = write_wkb(&g, opts).unwrap();
    let back = read_wkb(&bytes).unwrap();
    assert!(geom_bits_eq(&g, &back));

    let too_deep = WkbGeometry {
        dims: Dimensions::Xy,
        srid: None,
        shape: WkbShape::GeometryCollection(vec![g]),
    };
    assert_eq!(
        write_wkb(&too_deep, opts).unwrap_err(),
        WkbError::MaxDepthExceeded
    );
}
