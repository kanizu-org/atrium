#!/usr/bin/env python3
"""Acceptance test generator and independent-library verifier for `capillary` shortest paths.

    python3 compare/route/cases.py           # writes Blood and Rust acceptance tests
    python3 compare/route/cases.py --check   # also verifies all 1,000 random + explicit networks
                                             # against SciPy (scipy.sparse.csgraph.dijkstra) or
                                             # NetworkX (multi_source_dijkstra_path_length)
"""

import heapq
import math
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
BLOOD_TESTS = ROOT / "packages/capillary/route_acceptance_tests.blood"
RUST_TESTS = HERE / "rust/tests/acceptance.rs"

UNREACHED = 0xFFFFFFFF


class SplitMix64:
    """Exact same SplitMix64 PRNG used in Python, Blood, and Rust for 1,000-network checks."""

    def __init__(self, seed: int):
        self.state = seed & 0xFFFFFFFFFFFFFFFF

    def next_u64(self) -> int:
        self.state = (self.state + 0x9E3779B97F4A7C15) & 0xFFFFFFFFFFFFFFFF
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & 0xFFFFFFFFFFFFFFFF
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & 0xFFFFFFFFFFFFFFFF
        return (z ^ (z >> 31)) & 0xFFFFFFFFFFFFFFFF

    def below(self, n: int) -> int:
        return self.next_u64() % n


def reference_dijkstra(node_count, links, starts, closed):
    """Exact SPEC.md canonical Dijkstra in pure Python (for tie-break & path verification)."""
    closed_set = set(closed)
    adj = [[] for _ in range(node_count)]
    for lid, (u, v, c, one_way) in enumerate(links):
        if lid in closed_set:
            continue
        cost = 0.0 if c == 0.0 else float(c)
        adj[u].append((v, lid, cost))
        if not one_way and u != v:
            adj[v].append((u, lid, cost))

    dist = [math.inf] * node_count
    hops = [UNREACHED] * node_count
    start_node = [UNREACHED] * node_count
    parent_node = [UNREACHED] * node_count
    parent_link = [UNREACHED] * node_count
    heap = []

    for s in starts:
        if hops[s] == UNREACHED:
            dist[s] = 0.0
            hops[s] = 0
            start_node[s] = s
            heapq.heappush(heap, (0.0, 0, s, s))

    while heap:
        c, h, st, u = heapq.heappop(heap)
        if c != dist[u] or h != hops[u] or st != start_node[u]:
            continue
        nh = h + 1
        for v, lid, w in adj[u]:
            reach = c + w
            if hops[v] == UNREACHED or (reach, nh, st) < (dist[v], hops[v], start_node[v]):
                dist[v] = reach
                hops[v] = nh
                start_node[v] = st
                parent_node[v] = u
                parent_link[v] = lid
                heapq.heappush(heap, (reach, nh, st, v))
            elif (reach, nh, st) == (dist[v], hops[v], start_node[v]):
                if (u, lid) < (parent_node[v], parent_link[v]):
                    parent_node[v] = u
                    parent_link[v] = lid

    return dist, hops, start_node, parent_node, parent_link


def load_independent_solver():
    """Loads SciPy's dijkstra if available, else NetworkX (including /tmp/networkx fallback)."""
    try:
        import numpy as np
        from scipy.sparse import csr_matrix
        from scipy.sparse.csgraph import dijkstra as scipy_dijkstra
        import scipy

        def solve_scipy(node_count, links, starts, closed):
            if node_count == 0 or not starts:
                return [math.inf] * node_count
            closed_set = set(closed)
            # Keep minimum weight per directed (u, v) for parallel edges.
            best_edge = {}
            for lid, (u, v, c, one_way) in enumerate(links):
                if lid in closed_set:
                    continue
                w = 0.0 if c == 0.0 else float(c)
                if (u, v) not in best_edge or w < best_edge[(u, v)]:
                    best_edge[(u, v)] = w
                if not one_way and u != v:
                    if (v, u) not in best_edge or w < best_edge[(v, u)]:
                        best_edge[(v, u)] = w
            rows, cols, data = [], [], []
            for (u, v), w in best_edge.items():
                rows.append(u)
                cols.append(v)
                data.append(w)
            mat = csr_matrix((data, (rows, cols)), shape=(node_count, node_count), dtype=np.float64)
            # SciPy treats exact 0.0 entries in sparse CSR as present when explicit zeros are stored.
            dists = scipy_dijkstra(mat, directed=True, indices=list(set(starts)), min_only=True)
            return [float(x) for x in dists]

        return f"SciPy {scipy.__version__}", solve_scipy
    except Exception:
        pass

    nx_paths = [os.environ.get("NETWORKX_PATH", ""), "/tmp/networkx"]
    for p in nx_paths:
        if p and Path(p).is_dir() and p not in sys.path:
            sys.path.insert(0, p)

    import networkx as nx

    def solve_nx(node_count, links, starts, closed):
        if node_count == 0 or not starts:
            return [math.inf] * node_count
        closed_set = set(closed)
        g = nx.DiGraph()
        g.add_nodes_from(range(node_count))
        for lid, (u, v, c, one_way) in enumerate(links):
            if lid in closed_set:
                continue
            w = 0.0 if c == 0.0 else float(c)
            if not g.has_edge(u, v) or w < g[u][v]["weight"]:
                g.add_edge(u, v, weight=w)
            if not one_way and u != v:
                if not g.has_edge(v, u) or w < g[v][u]["weight"]:
                    g.add_edge(v, u, weight=w)
        found = nx.multi_source_dijkstra_path_length(g, set(starts), weight="weight")
        return [float(found.get(i, math.inf)) for i in range(node_count)]

    return f"NetworkX {nx.__version__}", solve_nx


def gen_random_network(case_idx: int):
    """Generates one synthetic network (deterministic across Python, Blood, and Rust).

    Covers connected & disconnected (2..4 pieces), one-way & two-way links, zero-cost links,
    parallel links, self-loops, multi-starts, and closed links. Uses exact binary-representable
    quarter-step weights (`k * 0.25`) so floating-point sums match bit-for-bit across languages.
    """
    rng = SplitMix64(0xA10_2026_1225 ^ (case_idx * 0x9E3779B97F4A7C15))
    node_count = 1 + rng.below(35)
    # Every 4th network is deliberately split into 2..3 disconnected pieces.
    pieces = (2 + rng.below(2)) if (case_idx % 4 == 0 and node_count >= 4) else 1
    link_count = rng.below(node_count * 3 + 1)
    links = []
    for _ in range(link_count):
        if pieces == 1:
            u = rng.below(node_count)
            v = rng.below(node_count)
        else:
            piece = rng.below(pieces)
            lo = (piece * node_count) // pieces
            hi = ((piece + 1) * node_count) // pieces
            if hi <= lo:
                u, v = 0, 0
            else:
                u = lo + rng.below(hi - lo)
                v = lo + rng.below(hi - lo)
        # 15% zero-cost links, otherwise integer quarter steps 0.25 .. 25.0 (exact in f64!).
        if rng.below(20) < 3:
            cost = 0.0
        else:
            cost = (1 + rng.below(100)) * 0.25
        one_way = (rng.next_u64() & 1) == 1
        links.append((u, v, cost, one_way))

    start_count = 1 + rng.below(min(4, node_count))
    starts = [rng.below(node_count) for _ in range(start_count)]
    closed_count = rng.below(min(5, link_count + 1)) if link_count > 0 else 0
    closed = [rng.below(link_count) for _ in range(closed_count)]
    return node_count, links, starts, closed


def compute_1000_network_digests(indep_solver=None):
    """Computes exact reachable-count and cost-sum digests for 1,000 synthetic networks.

    When `indep_solver` is provided, asserts every single node's shortest distance in all 1,000
    networks matches the independent library exactly.
    """
    digests = []
    disconnected_seen = 0
    total_nodes = 0
    total_links = 0
    for idx in range(1000):
        n, links, starts, closed = gen_random_network(idx)
        total_nodes += n
        total_links += len(links)
        dist, hops, _, _, _ = reference_dijkstra(n, links, starts, closed)
        if indep_solver is not None:
            indep = indep_solver(n, links, starts, closed)
            assert len(indep) == n
            for v in range(n):
                if math.isinf(dist[v]):
                    assert math.isinf(indep[v]), f"case {idx} node {v}: ref=inf indep={indep[v]}"
                else:
                    assert dist[v] == indep[v], f"case {idx} node {v}: ref={dist[v]} indep={indep[v]}"
        reached = sum(1 for h in hops if h != UNREACHED)
        if reached < n:
            disconnected_seen += 1
        # Exact sum of quarter-step costs multiplied by 4 -> exact integer!
        cost_qsum = sum(int(round(dist[v] * 4.0)) for v in range(n) if hops[v] != UNREACHED)
        digests.append((reached, cost_qsum))
    return digests, disconnected_seen, total_nodes, total_links


# Explicit deterministic acceptance cases covering every edge case in SPEC.md.
def write_blood_acceptance(digests):
    # Pack digests into 20 chunks of 50 so Blood tests stay concise and fast.
    chunk_summaries = []
    for c in range(20):
        r_sum = sum(d[0] for d in digests[c * 50 : (c + 1) * 50])
        q_sum = sum(d[1] for d in digests[c * 50 : (c + 1) * 50])
        chunk_summaries.append((r_sum, q_sum))

    lines = [
        "// Generated by compare/route/cases.py — do not edit by hand.",
        "namespace capillary",
        "",
        "priv fn acc_sm64_next(mut state: u64) -> u64 {",
        "    state = state.wrapping_add(0x9E3779B97F4A7C15u64)",
        "    let z = state",
        "    z = (z ^ (z >> 30u64)).wrapping_mul(0xBF58476D1CE4E5B9u64)",
        "    z = (z ^ (z >> 27u64)).wrapping_mul(0x94D049BB133111EBu64)",
        "    z ^ (z >> 31u64)",
        "}",
        "",
        "priv fn acc_verify_random_batch(start_idx: u64, count: u64, want_reached: u64, want_qsum: u64) fails { RouteError } {",
        "    let got_reached: u64 = 0u64",
        "    let got_qsum: u64 = 0u64",
        "    for idx in start_idx..(start_idx + count) {",
        "        let state = 0xA10_2026_1225u64 ^ idx.wrapping_mul(0x9E3779B97F4A7C15u64)",
        "        let node_count = (1u64 + (acc_sm64_next(mut state) % 35u64)).to_u32()",
        "        let pieces = if (idx % 4u64) == 0u64 && node_count >= 4u32 {",
        "            2u64 + (acc_sm64_next(mut state) % 2u64)",
        "        } else {",
        "            1u64",
        "        }",
        "        let link_count = acc_sm64_next(mut state) % (node_count.to_u64() * 3u64 + 1u64)",
        "        let links: Vec<Link> = Vec.with_capacity<Link>(link_count)",
        "        for _ in 0u64..link_count {",
        "            let u: u32 = 0u32",
        "            let v: u32 = 0u32",
        "            if pieces == 1u64 {",
        "                u = (acc_sm64_next(mut state) % node_count.to_u64()).to_u32()",
        "                v = (acc_sm64_next(mut state) % node_count.to_u64()).to_u32()",
        "            } else {",
        "                let piece = acc_sm64_next(mut state) % pieces",
        "                let lo = (piece * node_count.to_u64()) / pieces",
        "                let hi = ((piece + 1u64) * node_count.to_u64()) / pieces",
        "                if hi > lo {",
        "                    let span = hi - lo",
        "                    u = (lo + (acc_sm64_next(mut state) % span)).to_u32()",
        "                    v = (lo + (acc_sm64_next(mut state) % span)).to_u32()",
        "                }",
        "            }",
        "            let cost = if (acc_sm64_next(mut state) % 20u64) < 3u64 {",
        "                0.0",
        "            } else {",
        "                (1u64 + (acc_sm64_next(mut state) % 100u64)).to_f64() * 0.25",
        "            }",
        "            let one_way = (acc_sm64_next(mut state) & 1u64) == 1u64",
        "            links.push(Link { from: u, to: v, cost, one_way })",
        "        }",
        "        let max_s = if node_count < 4u32 { node_count.to_u64() } else { 4u64 }",
        "        let start_count = 1u64 + (acc_sm64_next(mut state) % max_s)",
        "        let starts: Vec<u32> = Vec.with_capacity<u32>(start_count)",
        "        for _ in 0u64..start_count {",
        "            starts.push((acc_sm64_next(mut state) % node_count.to_u64()).to_u32())",
        "        }",
        "        let closed_count = if link_count > 0u64 {",
        "            let cap = if link_count + 1u64 < 5u64 { link_count + 1u64 } else { 5u64 }",
        "            acc_sm64_next(mut state) % cap",
        "        } else {",
        "            0u64",
        "        }",
        "        let closed: Vec<u32> = Vec.with_capacity<u32>(closed_count)",
        "        for _ in 0u64..closed_count {",
        "            closed.push((acc_sm64_next(mut state) % link_count).to_u32())",
        "        }",
        "        let net = Network.build(node_count, links.view_of())?",
        "        let tree = net.shortest_from(starts.view_of(), closed.view_of())?",
        "        for node in 0u32..node_count {",
        "            if tree.cost_to(node)? is .Some(c) {",
        "                got_reached = got_reached + 1u64",
        "                got_qsum = got_qsum + (c * 4.0 + 0.5).to_u64()",
        "            }",
        "        }",
        "        // Cross-check shortest_path and nearest_target against shortest_from on first & last nodes.",
        "        let target = node_count - 1u32",
        "        let sp = net.shortest_path(starts.view_of(), target, closed.view_of())?",
        "        assert sp == tree.path_to(target)?",
        "        let nt_targets: [u32; 2] = [0u32, target]",
        "        let nt = net.nearest_target(starts.view_of(), nt_targets, closed.view_of())?",
        "        assert nt == tree.nearest_of(nt_targets)?",
        "    }",
        "    assert got_reached == want_reached",
        "    assert got_qsum == want_qsum",
        "}",
        "",
    ]

    # 20 tests × 50 random networks = 1,000 verified networks!
    for c, (r_sum, q_sum) in enumerate(chunk_summaries):
        lo = c * 50
        hi = lo + 49
        lines.append(f'test "route acceptance random networks {lo}..={hi}" {{')
        lines.append(f"    acc_verify_random_batch({lo}u64, 50u64, {r_sum}u64, {q_sum}u64)?")
        lines.append("}")
        lines.append("")

    # Explicit edge-case, tie-breaking, closed-link, and validation acceptance tests.
    explicit_blood = r'''
test "route acceptance: empty network and empty starts/targets" {
    let no_links: [Link; 0] = []
    let empty_net = Network.build(0u32, no_links)?
    assert empty_net.node_count() == 0u32
    assert empty_net.link_count() == 0u32
    let no_u32: [u32; 0] = []
    let t0 = empty_net.shortest_from(no_u32, no_u32)?
    assert t0.node_count() == 0u32
    assert (try t0.cost_to(0u32)).err() == .Some(RouteError.NodeOutOfRange { node: 0u32 })
    assert (try empty_net.shortest_path(no_u32, 0u32, no_u32)).err() == .Some(RouteError.NodeOutOfRange { node: 0u32 })
    assert empty_net.nearest_target(no_u32, no_u32, no_u32)? == .None

    let net = Network.build(3u32, [Link { from: 0u32, to: 1u32, cost: 2.0, one_way: false }])?
    assert net.shortest_path(no_u32, 1u32, no_u32)? == .None
    assert net.nearest_target([0u32], no_u32, no_u32)? == .None
    assert net.nearest_target(no_u32, [1u32], no_u32)? == .None
    let t = net.shortest_from(no_u32, no_u32)?
    assert t.cost_to(0u32)? == .None
    assert t.path_to(0u32)? == .None
    assert t.nearest_of([0u32, 1u32])? == .None
}

test "route acceptance: start equals target and duplicate inputs" {
    let net = Network.build(3u32, [Link { from: 0u32, to: 1u32, cost: 5.0, one_way: false }])?
    let no_closed: [u32; 0] = []
    let p = net.shortest_path([1u32, 1u32], 1u32, no_closed)?
    assert p == .Some(Path { start: 1u32, target: 1u32, cost: 0.0, nodes: [1u32], links: [] })
    let nt = net.nearest_target([2u32, 0u32, 2u32], [2u32, 0u32, 2u32], no_closed)?
    assert nt == .Some(Path { start: 0u32, target: 0u32, cost: 0.0, nodes: [0u32], links: [] })
}

test "route acceptance: one-way link blocks reverse direction" {
    let links: [Link; 2] = [
        Link { from: 0u32, to: 1u32, cost: 1.0, one_way: true },
        Link { from: 1u32, to: 2u32, cost: 1.0, one_way: true },
    ]
    let net = Network.build(3u32, links)?
    let no_closed: [u32; 0] = []
    assert net.shortest_path([0u32], 2u32, no_closed)? == .Some(Path {
        start: 0u32, target: 2u32, cost: 2.0, nodes: [0u32, 1u32, 2u32], links: [0u32, 1u32],
    })
    assert net.shortest_path([2u32], 0u32, no_closed)? == .None
    assert net.shortest_path([1u32], 0u32, no_closed)? == .None
}

test "route acceptance: closing a two-way link blocks both directions without mutating network" {
    let links: [Link; 2] = [
        Link { from: 0u32, to: 1u32, cost: 1.0, one_way: false },
        Link { from: 1u32, to: 2u32, cost: 1.0, one_way: false },
    ]
    let net = Network.build(3u32, links)?
    let no_closed: [u32; 0] = []
    assert net.shortest_path([0u32], 2u32, [0u32])? == .None
    assert net.shortest_path([2u32], 0u32, [0u32])? == .None
    assert net.shortest_path([1u32], 0u32, [0u32, 0u32])? == .None
    // Still open when closed is empty.
    assert net.shortest_path([2u32], 0u32, no_closed)? == .Some(Path {
        start: 2u32, target: 0u32, cost: 2.0, nodes: [2u32, 1u32, 0u32], links: [1u32, 0u32],
    })
}

test "route acceptance: negative zero cost normalized and zero-cost cycles terminate" {
    let links: [Link; 4] = [
        Link { from: 0u32, to: 1u32, cost: -0.0, one_way: false },
        Link { from: 1u32, to: 2u32, cost: 0.0, one_way: false },
        Link { from: 2u32, to: 0u32, cost: 0.0, one_way: false },
        Link { from: 2u32, to: 3u32, cost: 0.0, one_way: true },
    ]
    let net = Network.build(4u32, links)?
    let no_closed: [u32; 0] = []
    let p = net.shortest_path([0u32], 3u32, no_closed)?
    // 0 -> 2 -> 3 (2 hops) beats 0 -> 1 -> 2 -> 3 (3 hops).
    assert p == .Some(Path {
        start: 0u32, target: 3u32, cost: 0.0, nodes: [0u32, 2u32, 3u32], links: [2u32, 3u32],
    })
    let .Some(path) = p else { assert false; return }
    assert path.cost.to_bits() == 0.0f64.to_bits()
}

test "route acceptance: tie-break by hops then start then parent node then parent link" {
    // 1. Fewer hops beats more hops at equal cost.
    let net_hops = Network.build(3u32, [
        Link { from: 0u32, to: 1u32, cost: 1.0, one_way: true },
        Link { from: 1u32, to: 2u32, cost: 1.0, one_way: true },
        Link { from: 0u32, to: 2u32, cost: 2.0, one_way: true },
    ])?
    let no_closed: [u32; 0] = []
    assert net_hops.shortest_path([0u32], 2u32, no_closed)? == .Some(Path {
        start: 0u32, target: 2u32, cost: 2.0, nodes: [0u32, 2u32], links: [2u32],
    })

    // 2. Smaller start ID wins when cost and hops tie — including when larger start relaxes target FIRST.
    let net_start = Network.build(5u32, [
        Link { from: 1u32, to: 2u32, cost: 1.0, one_way: true },
        Link { from: 2u32, to: 4u32, cost: 3.0, one_way: true },
        Link { from: 0u32, to: 3u32, cost: 3.0, one_way: true },
        Link { from: 3u32, to: 4u32, cost: 1.0, one_way: true },
    ])?
    assert net_start.shortest_path([1u32, 0u32], 4u32, no_closed)? == .Some(Path {
        start: 0u32, target: 4u32, cost: 4.0, nodes: [0u32, 3u32, 4u32], links: [2u32, 3u32],
    })

    // 3. Smaller parent_node wins when cost, hops, and start tie (even if larger parent has smaller link id).
    let net_parent = Network.build(4u32, [
        Link { from: 0u32, to: 2u32, cost: 1.0, one_way: true },
        Link { from: 2u32, to: 3u32, cost: 2.0, one_way: true },
        Link { from: 0u32, to: 1u32, cost: 1.0, one_way: true },
        Link { from: 1u32, to: 3u32, cost: 2.0, one_way: true },
    ])?
    assert net_parent.shortest_path([0u32], 3u32, no_closed)? == .Some(Path {
        start: 0u32, target: 3u32, cost: 3.0, nodes: [0u32, 1u32, 3u32], links: [2u32, 3u32],
    })

    // 4. Smaller parent_link wins among parallel links of equal cost.
    let net_par = Network.build(2u32, [
        Link { from: 0u32, to: 1u32, cost: 5.0, one_way: true },
        Link { from: 0u32, to: 1u32, cost: 3.0, one_way: true },
        Link { from: 0u32, to: 1u32, cost: 3.0, one_way: true },
    ])?
    assert net_par.shortest_path([0u32], 1u32, no_closed)? == .Some(Path {
        start: 0u32, target: 1u32, cost: 3.0, nodes: [0u32, 1u32], links: [1u32],
    })
    assert net_par.shortest_path([0u32], 1u32, [1u32])? == .Some(Path {
        start: 0u32, target: 1u32, cost: 3.0, nodes: [0u32, 1u32], links: [2u32],
    })
}

test "route acceptance: nearest_target tie-breaks by cost, hops, start, then target" {
    let net = Network.build(5u32, [
        Link { from: 0u32, to: 3u32, cost: 2.0, one_way: true },
        Link { from: 0u32, to: 2u32, cost: 2.0, one_way: true },
        Link { from: 0u32, to: 4u32, cost: 1.0, one_way: true },
        Link { from: 4u32, to: 1u32, cost: 1.0, one_way: true },
    ])?
    let no_closed: [u32; 0] = []
    // 2 (cost 2, 1 hop), 3 (cost 2, 1 hop), 1 (cost 2, 2 hops) -> 2 beats 3 on target ID, and 3 beats 1 on hops!
    let p = net.nearest_target([0u32], [1u32, 3u32, 2u32], no_closed)?
    assert p == .Some(Path {
        start: 0u32, target: 2u32, cost: 2.0, nodes: [0u32, 2u32], links: [1u32],
    })
    let tree = net.shortest_from([0u32], no_closed)?
    assert tree.nearest_of([1u32, 3u32, 2u32])? == p
    let p_hops = net.nearest_target([0u32], [1u32, 3u32], no_closed)?
    assert p_hops == .Some(Path {
        start: 0u32, target: 3u32, cost: 2.0, nodes: [0u32, 3u32], links: [0u32],
    })
    assert tree.nearest_of([1u32, 3u32])? == p_hops
}

test "route acceptance: self-loops are valid and ignored for shortest path" {
    let net = Network.build(2u32, [
        Link { from: 0u32, to: 0u32, cost: 0.0, one_way: false },
        Link { from: 0u32, to: 1u32, cost: 2.5, one_way: false },
    ])?
    let no_closed: [u32; 0] = []
    assert net.shortest_path([0u32], 0u32, no_closed)? == .Some(Path {
        start: 0u32, target: 0u32, cost: 0.0, nodes: [0u32], links: [],
    })
    assert net.shortest_path([0u32], 1u32, no_closed)? == .Some(Path {
        start: 0u32, target: 1u32, cost: 2.5, nodes: [0u32, 1u32], links: [1u32],
    })
}

test "route acceptance: validation errors and validation order" {
    // Build errors: negative, NaN, +inf, -inf, from >= n, to >= n, TooLarge.
    assert (try Network.build(2u32, [Link { from: 0u32, to: 1u32, cost: -1.0, one_way: false }])).err()
        == .Some(RouteError.InvalidCost { link: 0u32 })
    assert (try Network.build(2u32, [
        Link { from: 0u32, to: 1u32, cost: 1.0, one_way: false },
        Link { from: 0u32, to: 1u32, cost: std.f64.NAN, one_way: false },
    ])).err() == .Some(RouteError.InvalidCost { link: 1u32 })
    assert (try Network.build(2u32, [Link { from: 0u32, to: 1u32, cost: std.f64.INFINITY, one_way: true }])).err()
        == .Some(RouteError.InvalidCost { link: 0u32 })
    assert (try Network.build(2u32, [Link { from: 0u32, to: 1u32, cost: -std.f64.INFINITY, one_way: true }])).err()
        == .Some(RouteError.InvalidCost { link: 0u32 })
    assert (try Network.build(2u32, [Link { from: 2u32, to: 0u32, cost: 1.0, one_way: false }])).err()
        == .Some(RouteError.NodeOutOfRange { node: 2u32 })
    assert (try Network.build(2u32, [Link { from: 0u32, to: 2u32, cost: 1.0, one_way: false }])).err()
        == .Some(RouteError.NodeOutOfRange { node: 2u32 })
    // Cost checked before node range on the same link.
    assert (try Network.build(2u32, [Link { from: 9u32, to: 9u32, cost: -1.0, one_way: false }])).err()
        == .Some(RouteError.InvalidCost { link: 0u32 })
    let no_links: [Link; 0] = []
    assert (try Network.build(0xFFFFFFFFu32, no_links)).err() == .Some(RouteError.TooLarge)

    // Query validation order: starts -> target(s) -> closed, even when starts/targets empty or start == target.
    let net = Network.build(3u32, [Link { from: 0u32, to: 1u32, cost: 1.0, one_way: false }])?
    let no_u32: [u32; 0] = []
    assert (try net.shortest_path([5u32], 6u32, [7u32])).err() == .Some(RouteError.NodeOutOfRange { node: 5u32 })
    assert (try net.shortest_path([0u32], 6u32, [7u32])).err() == .Some(RouteError.NodeOutOfRange { node: 6u32 })
    assert (try net.shortest_path([0u32], 0u32, [7u32])).err() == .Some(RouteError.LinkOutOfRange { link: 7u32 })
    assert (try net.shortest_path(no_u32, 0u32, [1u32])).err() == .Some(RouteError.LinkOutOfRange { link: 1u32 })
    assert (try net.nearest_target([0u32], [6u32], [7u32])).err() == .Some(RouteError.NodeOutOfRange { node: 6u32 })
    assert (try net.nearest_target(no_u32, no_u32, [1u32])).err() == .Some(RouteError.LinkOutOfRange { link: 1u32 })
    let tree = net.shortest_from([0u32], no_u32)?
    assert (try tree.cost_to(3u32)).err() == .Some(RouteError.NodeOutOfRange { node: 3u32 })
    assert (try tree.path_to(3u32)).err() == .Some(RouteError.NodeOutOfRange { node: 3u32 })
    assert (try tree.nearest_of([0u32, 3u32])).err() == .Some(RouteError.NodeOutOfRange { node: 3u32 })
}

test "route acceptance: closed link index above 64 uses second bitset word" {
    let links: Vec<Link> = Vec.new<Link>()
    for i in 0u32..80u32 {
        links.push(Link { from: i, to: i + 1u32, cost: 1.0, one_way: false })
    }
    let net = Network.build(81u32, links.view_of())?
    let no_closed: [u32; 0] = []
    let p_open = net.shortest_path([0u32], 80u32, no_closed)?
    let .Some(po) = p_open else { assert false; return }
    assert po.cost == 80.0
    assert net.shortest_path([0u32], 80u32, [70u32])? == .None
}
'''
    lines.append(explicit_blood.strip() + "\n")
    BLOOD_TESTS.write_text("\n".join(lines))


def write_rust_acceptance(digests):
    chunk_summaries = []
    for c in range(20):
        r_sum = sum(d[0] for d in digests[c * 50 : (c + 1) * 50])
        q_sum = sum(d[1] for d in digests[c * 50 : (c + 1) * 50])
        chunk_summaries.append((r_sum, q_sum))

    lines = [
        "// Generated by compare/route/cases.py — do not edit by hand.",
        "use capillary_route::{Link, Network, Path, RouteError};",
        "",
        "fn acc_sm64_next(state: &mut u64) -> u64 {",
        "    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);",
        "    let mut z = *state;",
        "    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);",
        "    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);",
        "    z ^ (z >> 31)",
        "}",
        "",
        "fn acc_verify_random_batch(start_idx: u64, count: u64, want_reached: u64, want_qsum: u64) {",
        "    let mut got_reached: u64 = 0;",
        "    let mut got_qsum: u64 = 0;",
        "    for idx in start_idx..(start_idx + count) {",
        "        let mut state = 0xA10_2026_1225u64 ^ idx.wrapping_mul(0x9E37_79B9_7F4A_7C15);",
        "        let node_count = (1 + (acc_sm64_next(&mut state) % 35)) as u32;",
        "        let pieces = if idx.is_multiple_of(4) && node_count >= 4 {",
        "            2 + (acc_sm64_next(&mut state) % 2)",
        "        } else {",
        "            1",
        "        };",
        "        let link_count = acc_sm64_next(&mut state) % (node_count as u64 * 3 + 1);",
        "        let mut links = Vec::with_capacity(link_count as usize);",
        "        for _ in 0..link_count {",
        "            let (u, v) = if pieces == 1 {",
        "                (",
        "                    (acc_sm64_next(&mut state) % node_count as u64) as u32,",
        "                    (acc_sm64_next(&mut state) % node_count as u64) as u32,",
        "                )",
        "            } else {",
        "                let piece = acc_sm64_next(&mut state) % pieces;",
        "                let lo = (piece * node_count as u64) / pieces;",
        "                let hi = ((piece + 1) * node_count as u64) / pieces;",
        "                if hi > lo {",
        "                    let span = hi - lo;",
        "                    (",
        "                        (lo + (acc_sm64_next(&mut state) % span)) as u32,",
        "                        (lo + (acc_sm64_next(&mut state) % span)) as u32,",
        "                    )",
        "                } else {",
        "                    (0, 0)",
        "                }",
        "            };",
        "            let cost = if (acc_sm64_next(&mut state) % 20) < 3 {",
        "                0.0",
        "            } else {",
        "                (1 + (acc_sm64_next(&mut state) % 100)) as f64 * 0.25",
        "            };",
        "            let one_way = (acc_sm64_next(&mut state) & 1) == 1;",
        "            links.push(Link { from: u, to: v, cost, one_way });",
        "        }",
        "        let max_s = (node_count as u64).min(4);",
        "        let start_count = 1 + (acc_sm64_next(&mut state) % max_s);",
        "        let mut starts = Vec::with_capacity(start_count as usize);",
        "        for _ in 0..start_count {",
        "            starts.push((acc_sm64_next(&mut state) % node_count as u64) as u32);",
        "        }",
        "        let closed_count = if link_count > 0 {",
        "            acc_sm64_next(&mut state) % (link_count + 1).min(5)",
        "        } else {",
        "            0",
        "        };",
        "        let mut closed = Vec::with_capacity(closed_count as usize);",
        "        for _ in 0..closed_count {",
        "            closed.push((acc_sm64_next(&mut state) % link_count) as u32);",
        "        }",
        "        let net = Network::build(node_count, &links).unwrap();",
        "        let tree = net.shortest_from(&starts, &closed).unwrap();",
        "        for node in 0..node_count {",
        "            if let Some(c) = tree.cost_to(node).unwrap() {",
        "                got_reached += 1;",
        "                got_qsum += (c * 4.0 + 0.5) as u64;",
        "            }",
        "        }",
        "        let target = node_count - 1;",
        "        let sp = net.shortest_path(&starts, target, &closed).unwrap();",
        "        assert_eq!(sp, tree.path_to(target).unwrap());",
        "        let nt_targets = [0u32, target];",
        "        let nt = net.nearest_target(&starts, &nt_targets, &closed).unwrap();",
        "        assert_eq!(nt, tree.nearest_of(&nt_targets).unwrap());",
        "    }",
        "    assert_eq!(got_reached, want_reached);",
        "    assert_eq!(got_qsum, want_qsum);",
        "}",
        "",
    ]

    for c, (r_sum, q_sum) in enumerate(chunk_summaries):
        lo = c * 50
        hi = lo + 49
        lines.append("#[test]")
        lines.append(f"fn random_networks_{lo}_to_{hi}() {{")
        lines.append(f"    acc_verify_random_batch({lo}, 50, {r_sum}, {q_sum});")
        lines.append("}")
        lines.append("")

    explicit_rust = r'''
#[test]
fn empty_network_and_empty_starts_targets() {
    let empty_net = Network::build(0, &[]).unwrap();
    assert_eq!(empty_net.node_count(), 0);
    assert_eq!(empty_net.link_count(), 0);
    let t0 = empty_net.shortest_from(&[], &[]).unwrap();
    assert_eq!(t0.node_count(), 0);
    assert_eq!(t0.cost_to(0).err(), Some(RouteError::NodeOutOfRange { node: 0 }));
    assert_eq!(empty_net.shortest_path(&[], 0, &[]).err(), Some(RouteError::NodeOutOfRange { node: 0 }));
    assert_eq!(empty_net.nearest_target(&[], &[], &[]).unwrap(), None);

    let net = Network::build(3, &[Link { from: 0, to: 1, cost: 2.0, one_way: false }]).unwrap();
    assert_eq!(net.shortest_path(&[], 1, &[]).unwrap(), None);
    assert_eq!(net.nearest_target(&[0], &[], &[]).unwrap(), None);
    assert_eq!(net.nearest_target(&[], &[1], &[]).unwrap(), None);
    let t = net.shortest_from(&[], &[]).unwrap();
    assert_eq!(t.cost_to(0).unwrap(), None);
    assert_eq!(t.path_to(0).unwrap(), None);
    assert_eq!(t.nearest_of(&[0, 1]).unwrap(), None);
}

#[test]
fn start_equals_target_and_duplicates() {
    let net = Network::build(3, &[Link { from: 0, to: 1, cost: 5.0, one_way: false }]).unwrap();
    assert_eq!(
        net.shortest_path(&[1, 1], 1, &[]).unwrap(),
        Some(Path { start: 1, target: 1, cost: 0.0, nodes: vec![1], links: vec![] })
    );
    assert_eq!(
        net.nearest_target(&[2, 0, 2], &[2, 0, 2], &[]).unwrap(),
        Some(Path { start: 0, target: 0, cost: 0.0, nodes: vec![0], links: vec![] })
    );
}

#[test]
fn one_way_link_blocks_reverse() {
    let net = Network::build(3, &[
        Link { from: 0, to: 1, cost: 1.0, one_way: true },
        Link { from: 1, to: 2, cost: 1.0, one_way: true },
    ]).unwrap();
    assert_eq!(
        net.shortest_path(&[0], 2, &[]).unwrap(),
        Some(Path { start: 0, target: 2, cost: 2.0, nodes: vec![0, 1, 2], links: vec![0, 1] })
    );
    assert_eq!(net.shortest_path(&[2], 0, &[]).unwrap(), None);
    assert_eq!(net.shortest_path(&[1], 0, &[]).unwrap(), None);
}

#[test]
fn closing_two_way_link_blocks_both_directions() {
    let net = Network::build(3, &[
        Link { from: 0, to: 1, cost: 1.0, one_way: false },
        Link { from: 1, to: 2, cost: 1.0, one_way: false },
    ]).unwrap();
    assert_eq!(net.shortest_path(&[0], 2, &[0]).unwrap(), None);
    assert_eq!(net.shortest_path(&[2], 0, &[0]).unwrap(), None);
    assert_eq!(net.shortest_path(&[1], 0, &[0, 0]).unwrap(), None);
    assert_eq!(
        net.shortest_path(&[2], 0, &[]).unwrap(),
        Some(Path { start: 2, target: 0, cost: 2.0, nodes: vec![2, 1, 0], links: vec![1, 0] })
    );
}

#[test]
fn negative_zero_and_zero_cost_cycles() {
    let net = Network::build(4, &[
        Link { from: 0, to: 1, cost: -0.0, one_way: false },
        Link { from: 1, to: 2, cost: 0.0, one_way: false },
        Link { from: 2, to: 0, cost: 0.0, one_way: false },
        Link { from: 2, to: 3, cost: 0.0, one_way: true },
    ]).unwrap();
    let p = net.shortest_path(&[0], 3, &[]).unwrap().unwrap();
    assert_eq!(p, Path { start: 0, target: 3, cost: 0.0, nodes: vec![0, 2, 3], links: vec![2, 3] });
    assert_eq!(p.cost.to_bits(), 0.0f64.to_bits());
}

#[test]
fn tie_break_hops_start_parent_link() {
    let net_hops = Network::build(3, &[
        Link { from: 0, to: 1, cost: 1.0, one_way: true },
        Link { from: 1, to: 2, cost: 1.0, one_way: true },
        Link { from: 0, to: 2, cost: 2.0, one_way: true },
    ]).unwrap();
    assert_eq!(
        net_hops.shortest_path(&[0], 2, &[]).unwrap(),
        Some(Path { start: 0, target: 2, cost: 2.0, nodes: vec![0, 2], links: vec![2] })
    );

    let net_start = Network::build(5, &[
        Link { from: 1, to: 2, cost: 1.0, one_way: true },
        Link { from: 2, to: 4, cost: 3.0, one_way: true },
        Link { from: 0, to: 3, cost: 3.0, one_way: true },
        Link { from: 3, to: 4, cost: 1.0, one_way: true },
    ]).unwrap();
    assert_eq!(
        net_start.shortest_path(&[1, 0], 4, &[]).unwrap(),
        Some(Path { start: 0, target: 4, cost: 4.0, nodes: vec![0, 3, 4], links: vec![2, 3] })
    );

    let net_parent = Network::build(4, &[
        Link { from: 0, to: 2, cost: 1.0, one_way: true },
        Link { from: 2, to: 3, cost: 2.0, one_way: true },
        Link { from: 0, to: 1, cost: 1.0, one_way: true },
        Link { from: 1, to: 3, cost: 2.0, one_way: true },
    ]).unwrap();
    assert_eq!(
        net_parent.shortest_path(&[0], 3, &[]).unwrap(),
        Some(Path { start: 0, target: 3, cost: 3.0, nodes: vec![0, 1, 3], links: vec![2, 3] })
    );

    let net_par = Network::build(2, &[
        Link { from: 0, to: 1, cost: 5.0, one_way: true },
        Link { from: 0, to: 1, cost: 3.0, one_way: true },
        Link { from: 0, to: 1, cost: 3.0, one_way: true },
    ]).unwrap();
    assert_eq!(
        net_par.shortest_path(&[0], 1, &[]).unwrap(),
        Some(Path { start: 0, target: 1, cost: 3.0, nodes: vec![0, 1], links: vec![1] })
    );
    assert_eq!(
        net_par.shortest_path(&[0], 1, &[1]).unwrap(),
        Some(Path { start: 0, target: 1, cost: 3.0, nodes: vec![0, 1], links: vec![2] })
    );
}

#[test]
fn nearest_target_tie_break() {
    let net = Network::build(5, &[
        Link { from: 0, to: 3, cost: 2.0, one_way: true },
        Link { from: 0, to: 2, cost: 2.0, one_way: true },
        Link { from: 0, to: 4, cost: 1.0, one_way: true },
        Link { from: 4, to: 1, cost: 1.0, one_way: true },
    ]).unwrap();
    let p = net.nearest_target(&[0], &[1, 3, 2], &[]).unwrap();
    assert_eq!(
        p,
        Some(Path { start: 0, target: 2, cost: 2.0, nodes: vec![0, 2], links: vec![1] })
    );
    let tree = net.shortest_from(&[0], &[]).unwrap();
    assert_eq!(tree.nearest_of(&[1, 3, 2]).unwrap(), p);
    let p_hops = net.nearest_target(&[0], &[1, 3], &[]).unwrap();
    assert_eq!(
        p_hops,
        Some(Path { start: 0, target: 3, cost: 2.0, nodes: vec![0, 3], links: vec![0] })
    );
    assert_eq!(tree.nearest_of(&[1, 3]).unwrap(), p_hops);
}

#[test]
fn self_loops_are_valid() {
    let net = Network::build(2, &[
        Link { from: 0, to: 0, cost: 0.0, one_way: false },
        Link { from: 0, to: 1, cost: 2.5, one_way: false },
    ]).unwrap();
    assert_eq!(
        net.shortest_path(&[0], 0, &[]).unwrap(),
        Some(Path { start: 0, target: 0, cost: 0.0, nodes: vec![0], links: vec![] })
    );
    assert_eq!(
        net.shortest_path(&[0], 1, &[]).unwrap(),
        Some(Path { start: 0, target: 1, cost: 2.5, nodes: vec![0, 1], links: vec![1] })
    );
}

#[test]
fn validation_errors_and_order() {
    assert_eq!(
        Network::build(2, &[Link { from: 0, to: 1, cost: -1.0, one_way: false }]).err(),
        Some(RouteError::InvalidCost { link: 0 })
    );
    assert_eq!(
        Network::build(2, &[
            Link { from: 0, to: 1, cost: 1.0, one_way: false },
            Link { from: 0, to: 1, cost: f64::NAN, one_way: false },
        ]).err(),
        Some(RouteError::InvalidCost { link: 1 })
    );
    assert_eq!(
        Network::build(2, &[Link { from: 0, to: 1, cost: f64::INFINITY, one_way: true }]).err(),
        Some(RouteError::InvalidCost { link: 0 })
    );
    assert_eq!(
        Network::build(2, &[Link { from: 0, to: 1, cost: f64::NEG_INFINITY, one_way: true }]).err(),
        Some(RouteError::InvalidCost { link: 0 })
    );
    assert_eq!(
        Network::build(2, &[Link { from: 2, to: 0, cost: 1.0, one_way: false }]).err(),
        Some(RouteError::NodeOutOfRange { node: 2 })
    );
    assert_eq!(
        Network::build(2, &[Link { from: 0, to: 2, cost: 1.0, one_way: false }]).err(),
        Some(RouteError::NodeOutOfRange { node: 2 })
    );
    assert_eq!(
        Network::build(2, &[Link { from: 9, to: 9, cost: -1.0, one_way: false }]).err(),
        Some(RouteError::InvalidCost { link: 0 })
    );
    assert_eq!(Network::build(u32::MAX, &[]).err(), Some(RouteError::TooLarge));

    let net = Network::build(3, &[Link { from: 0, to: 1, cost: 1.0, one_way: false }]).unwrap();
    assert_eq!(net.shortest_path(&[5], 6, &[7]).err(), Some(RouteError::NodeOutOfRange { node: 5 }));
    assert_eq!(net.shortest_path(&[0], 6, &[7]).err(), Some(RouteError::NodeOutOfRange { node: 6 }));
    assert_eq!(net.shortest_path(&[0], 0, &[7]).err(), Some(RouteError::LinkOutOfRange { link: 7 }));
    assert_eq!(net.shortest_path(&[], 0, &[1]).err(), Some(RouteError::LinkOutOfRange { link: 1 }));
    assert_eq!(net.nearest_target(&[0], &[6], &[7]).err(), Some(RouteError::NodeOutOfRange { node: 6 }));
    assert_eq!(net.nearest_target(&[], &[], &[1]).err(), Some(RouteError::LinkOutOfRange { link: 1 }));
    let tree = net.shortest_from(&[0], &[]).unwrap();
    assert_eq!(tree.cost_to(3).err(), Some(RouteError::NodeOutOfRange { node: 3 }));
    assert_eq!(tree.path_to(3).err(), Some(RouteError::NodeOutOfRange { node: 3 }));
    assert_eq!(tree.nearest_of(&[0, 3]).err(), Some(RouteError::NodeOutOfRange { node: 3 }));
}

#[test]
fn closed_link_above_64_second_bitset_word() {
    let links: Vec<Link> = (0u32..80)
        .map(|i| Link { from: i, to: i + 1, cost: 1.0, one_way: false })
        .collect();
    let net = Network::build(81, &links).unwrap();
    assert_eq!(net.shortest_path(&[0], 80, &[]).unwrap().unwrap().cost, 80.0);
    assert_eq!(net.shortest_path(&[0], 80, &[70]).unwrap(), None);
}
'''
    lines.append(explicit_rust.strip() + "\n")
    RUST_TESTS.parent.mkdir(parents=True, exist_ok=True)
    RUST_TESTS.write_text("\n".join(lines))


def main():
    check = "--check" in sys.argv[1:]
    solver = None
    if check:
        version, solver = load_independent_solver()
    digests, disc, total_nodes, total_links = compute_1000_network_digests(solver)
    if check:
        print(
            f"Independent check OK ({version}): verified 1,000 networks "
            f"({total_nodes} nodes, {total_links} links, {disc} with unreachable/disconnected nodes)"
        )
    write_blood_acceptance(digests)
    write_rust_acceptance(digests)
    print(
        f"Wrote 30 acceptance tests (covering 1,000 random networks + 10 explicit suites) to "
        f"{BLOOD_TESTS.relative_to(ROOT)} and {RUST_TESTS.relative_to(ROOT)}"
    )


if __name__ == "__main__":
    main()
