use capillary_route::{Link, Network, Path, RouteError};

#[test]
fn basic_one_way_two_way_closed_and_detour() {
    let links = [
        Link {
            from: 0,
            to: 1,
            cost: 2.0,
            one_way: false,
        },
        Link {
            from: 1,
            to: 2,
            cost: 3.0,
            one_way: true,
        },
        Link {
            from: 0,
            to: 2,
            cost: 10.0,
            one_way: false,
        },
        Link {
            from: 2,
            to: 3,
            cost: 1.5,
            one_way: false,
        },
    ];
    let net = Network::build(4, &links).unwrap();
    assert_eq!(net.node_count(), 4);
    assert_eq!(net.link_count(), 4);

    let p = net.shortest_path(&[0], 3, &[]).unwrap();
    assert_eq!(
        p,
        Some(Path {
            start: 0,
            target: 3,
            cost: 6.5,
            nodes: vec![0, 1, 2, 3],
            links: vec![0, 1, 3],
        })
    );

    let detour = net.shortest_path(&[0], 3, &[1]).unwrap();
    assert_eq!(
        detour,
        Some(Path {
            start: 0,
            target: 3,
            cost: 11.5,
            nodes: vec![0, 2, 3],
            links: vec![2, 3],
        })
    );

    assert_eq!(net.shortest_path(&[0], 3, &[]).unwrap(), p);

    let rev = net.shortest_path(&[2], 1, &[]).unwrap();
    assert_eq!(
        rev,
        Some(Path {
            start: 2,
            target: 1,
            cost: 12.0,
            nodes: vec![2, 0, 1],
            links: vec![2, 0],
        })
    );
}

#[test]
fn deterministic_tie_breaking() {
    let links = [
        Link {
            from: 0,
            to: 1,
            cost: 0.0,
            one_way: false,
        },
        Link {
            from: 0,
            to: 2,
            cost: 0.0,
            one_way: false,
        },
        Link {
            from: 1,
            to: 2,
            cost: 0.0,
            one_way: false,
        },
        Link {
            from: 2,
            to: 3,
            cost: 1.0,
            one_way: true,
        },
        Link {
            from: 2,
            to: 3,
            cost: 1.0,
            one_way: true,
        },
    ];
    let net = Network::build(4, &links).unwrap();

    let p = net.shortest_path(&[1, 0], 3, &[]).unwrap();
    assert_eq!(
        p,
        Some(Path {
            start: 0,
            target: 3,
            cost: 1.0,
            nodes: vec![0, 2, 3],
            links: vec![1, 3],
        })
    );

    let nt = net.nearest_target(&[0], &[3, 2, 1], &[]).unwrap();
    assert_eq!(
        nt,
        Some(Path {
            start: 0,
            target: 1,
            cost: 0.0,
            nodes: vec![0, 1],
            links: vec![0],
        })
    );
}

#[test]
fn validation_errors() {
    assert_eq!(
        Network::build(
            2,
            &[Link {
                from: 0,
                to: 1,
                cost: -0.1,
                one_way: false
            }]
        )
        .err(),
        Some(RouteError::InvalidCost { link: 0 })
    );
    assert_eq!(
        Network::build(
            2,
            &[Link {
                from: 0,
                to: 1,
                cost: f64::NAN,
                one_way: false
            }]
        )
        .err(),
        Some(RouteError::InvalidCost { link: 0 })
    );
    assert_eq!(
        Network::build(
            2,
            &[Link {
                from: 0,
                to: 1,
                cost: f64::INFINITY,
                one_way: false
            }]
        )
        .err(),
        Some(RouteError::InvalidCost { link: 0 })
    );
    assert_eq!(
        Network::build(
            2,
            &[Link {
                from: 0,
                to: 5,
                cost: 1.0,
                one_way: false
            }]
        )
        .err(),
        Some(RouteError::NodeOutOfRange { node: 5 })
    );
    let net = Network::build(
        3,
        &[Link {
            from: 0,
            to: 1,
            cost: 1.0,
            one_way: false,
        }],
    )
    .unwrap();
    assert_eq!(
        net.shortest_path(&[9], 0, &[]).err(),
        Some(RouteError::NodeOutOfRange { node: 9 })
    );
    assert_eq!(
        net.shortest_path(&[], 9, &[]).err(),
        Some(RouteError::NodeOutOfRange { node: 9 })
    );
    assert_eq!(
        net.shortest_path(&[0], 0, &[7]).err(),
        Some(RouteError::LinkOutOfRange { link: 7 })
    );
    assert_eq!(
        net.shortest_from(&[0], &[1]).err(),
        Some(RouteError::LinkOutOfRange { link: 1 })
    );
}
