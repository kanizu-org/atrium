//! Acceptance tests for CHANGE.md (`RouteOptions` and `shortest_from_with`).

use capillary_route::{Link, Network, Path, RouteError, RouteOptions};

fn chain_net() -> Network {
    Network::build(
        5,
        &[
            Link { from: 0, to: 1, cost: 0.0, one_way: false },
            Link { from: 1, to: 2, cost: 2.5, one_way: false },
            Link { from: 2, to: 3, cost: 2.5, one_way: false },
            Link { from: 3, to: 4, cost: 5.0, one_way: false },
        ],
    )
    .unwrap()
}

#[test]
fn inclusive_boundary_and_cutoff() {
    let net = chain_net();
    let tree = net
        .shortest_from_with(&[0], &[], RouteOptions { max_cost: 5.0 })
        .unwrap();
    assert_eq!(tree.cost_to(0).unwrap(), Some(0.0));
    assert_eq!(tree.cost_to(1).unwrap(), Some(0.0));
    assert_eq!(tree.cost_to(2).unwrap(), Some(2.5));
    assert_eq!(tree.cost_to(3).unwrap(), Some(5.0));
    assert_eq!(tree.cost_to(4).unwrap(), None);
    assert_eq!(tree.path_to(4).unwrap(), None);
    assert_eq!(
        tree.path_to(3).unwrap(),
        Some(Path {
            start: 0,
            target: 3,
            cost: 5.0,
            nodes: vec![0, 1, 2, 3],
            links: vec![0, 1, 2],
        })
    );
}

#[test]
fn zero_budget_reaches_starts_and_zero_cost_neighbors_only() {
    let net = chain_net();
    let tree = net
        .shortest_from_with(&[0], &[], RouteOptions { max_cost: 0.0 })
        .unwrap();
    assert_eq!(tree.cost_to(0).unwrap(), Some(0.0));
    assert_eq!(tree.cost_to(1).unwrap(), Some(0.0));
    assert_eq!(tree.cost_to(2).unwrap(), None);
    assert_eq!(tree.cost_to(3).unwrap(), None);
}

#[test]
fn infinity_matches_shortest_from() {
    let net = chain_net();
    let t_inf = net
        .shortest_from_with(&[0], &[], RouteOptions { max_cost: f64::INFINITY })
        .unwrap();
    let t_all = net.shortest_from(&[0], &[]).unwrap();
    for i in 0..5 {
        assert_eq!(t_inf.path_to(i).unwrap(), t_all.path_to(i).unwrap());
    }
}

#[test]
fn closed_links_interact_with_budget() {
    let net = Network::build(
        3,
        &[
            Link { from: 0, to: 1, cost: 2.0, one_way: false },
            Link { from: 1, to: 2, cost: 2.0, one_way: false },
            Link { from: 0, to: 2, cost: 7.0, one_way: false },
        ],
    )
    .unwrap();
    let t_open = net
        .shortest_from_with(&[0], &[], RouteOptions { max_cost: 5.0 })
        .unwrap();
    assert_eq!(t_open.cost_to(2).unwrap(), Some(4.0));
    let t_closed = net
        .shortest_from_with(&[0], &[1], RouteOptions { max_cost: 5.0 })
        .unwrap();
    assert_eq!(t_closed.cost_to(2).unwrap(), None);
    let t_closed_big = net
        .shortest_from_with(&[0], &[1], RouteOptions { max_cost: 7.0 })
        .unwrap();
    assert_eq!(t_closed_big.cost_to(2).unwrap(), Some(7.0));
}

#[test]
fn tie_breaking_preserved_at_exact_budget() {
    let net = Network::build(
        4,
        &[
            Link { from: 0, to: 2, cost: 2.0, one_way: true },
            Link { from: 2, to: 3, cost: 3.0, one_way: true },
            Link { from: 0, to: 1, cost: 2.0, one_way: true },
            Link { from: 1, to: 3, cost: 3.0, one_way: true },
        ],
    )
    .unwrap();
    let tree = net
        .shortest_from_with(&[0], &[], RouteOptions { max_cost: 5.0 })
        .unwrap();
    assert_eq!(
        tree.path_to(3).unwrap(),
        Some(Path {
            start: 0,
            target: 3,
            cost: 5.0,
            nodes: vec![0, 1, 3],
            links: vec![2, 3],
        })
    );
}

#[test]
fn invalid_options_and_validation_order() {
    let net = chain_net();
    for bad in [-0.1, -10.0, f64::NAN, f64::NEG_INFINITY] {
        assert_eq!(
            net.shortest_from_with(&[0], &[], RouteOptions { max_cost: bad })
                .err(),
            Some(RouteError::InvalidOptions)
        );
    }
    assert_eq!(
        net.shortest_from_with(&[99], &[99], RouteOptions { max_cost: -1.0 })
            .err(),
        Some(RouteError::NodeOutOfRange { node: 99 })
    );
    assert_eq!(
        net.shortest_from_with(&[0], &[99], RouteOptions { max_cost: -1.0 })
            .err(),
        Some(RouteError::LinkOutOfRange { link: 99 })
    );
}
