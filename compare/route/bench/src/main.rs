//! Times and measures memory of shortest-path search in Blood, plain Rust, and Kanizu,
//! including a 1,000,000-node grid.

mod kanizu;

use std::alloc::{GlobalAlloc, Layout, System};
use std::collections::{BTreeMap, BTreeSet};
use std::hint::black_box;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use capillary_route::{Link, Network, Path};
use kanizu::route::{Graph as KGraph, RouteOptions as KOpts, edge_length_m, shortest, shortest_excluding};
use kanizu::{Edge as KEdge, EdgeId as KEdgeId, Network as KNetwork, Node as KNode, NodeId as KNodeId, Ordinal};

const SEED: u64 = 0xA10_2026_1225;

// Byte-exact live heap tracker for Rust and Kanizu allocations.
struct TrackingAlloc;

static LIVE_BYTES: AtomicUsize = AtomicUsize::new(0);
static PEAK_BYTES: AtomicUsize = AtomicUsize::new(0);

unsafe impl GlobalAlloc for TrackingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            let cur = LIVE_BYTES.fetch_add(layout.size(), Ordering::Relaxed) + layout.size();
            PEAK_BYTES.fetch_max(cur, Ordering::Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE_BYTES.fetch_sub(layout.size(), Ordering::Relaxed);
        unsafe { System.dealloc(ptr, layout) };
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_ptr = unsafe { System.realloc(ptr, layout, new_size) };
        if !new_ptr.is_null() {
            if new_size >= layout.size() {
                let diff = new_size - layout.size();
                let cur = LIVE_BYTES.fetch_add(diff, Ordering::Relaxed) + diff;
                PEAK_BYTES.fetch_max(cur, Ordering::Relaxed);
            } else {
                LIVE_BYTES.fetch_sub(layout.size() - new_size, Ordering::Relaxed);
            }
        }
        new_ptr
    }
}

#[global_allocator]
static ALLOC: TrackingAlloc = TrackingAlloc;

fn reset_peak() -> usize {
    let cur = LIVE_BYTES.load(Ordering::Relaxed);
    PEAK_BYTES.store(cur, Ordering::Relaxed);
    cur
}

fn peak_delta(base: usize) -> u64 {
    PEAK_BYTES.load(Ordering::Relaxed).saturating_sub(base) as u64
}

fn live_delta(base: usize) -> u64 {
    LIVE_BYTES.load(Ordering::Relaxed).saturating_sub(base) as u64
}

#[repr(C)]
#[derive(Copy, Clone)]
struct CabiLink {
    from: u32,
    to: u32,
    cost: f64,
    one_way: u8,
    _pad0: u8,
    _pad1: u8,
    _pad2: u8,
    _pad3: u32,
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct CabiBenchOut {
    build_ns: u64,
    sp_ns: u64,
    nt_ns: u64,
    closed_ns: u64,
    tree_ns: u64,
    graph_bytes: u64,
    peak_bytes: u64,
    checksum: u64,
}

unsafe extern "C" {
    fn blood_thread_enter() -> i32;
    fn blood_thread_leave();
    fn blood_last_trap_code() -> i32;
    fn atrium_route_bench(
        node_count: u32,
        c_links: *const CabiLink,
        c_links_len: usize,
        sp_starts: *const u32,
        sp_starts_len: usize,
        sp_targets: *const u32,
        sp_targets_len: usize,
        nt_starts: *const u32,
        nt_starts_len: usize,
        nt_targets: *const u32,
        nt_targets_len: usize,
        nt_reps: u32,
        closed: *const u32,
        closed_len: usize,
        tree_starts: *const u32,
        tree_starts_len: usize,
        tree_reps: u32,
        out: *mut CabiBenchOut,
    ) -> i32;
}

struct Random(u64);

impl Random {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }

    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn hash_u64(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(1099511628211)
}

fn hash_path(h: u64, opt: Option<Path>) -> u64 {
    match opt {
        None => hash_u64(h, 0xDEAD),
        Some(p) => {
            let mut acc = hash_u64(h, p.start as u64);
            acc = hash_u64(acc, p.target as u64);
            acc = hash_u64(acc, p.cost.to_bits());
            acc = hash_u64(acc, p.nodes.len() as u64);
            hash_u64(acc, p.links.len() as u64)
        }
    }
}

struct Workload {
    name: &'static str,
    node_count: u32,
    links: Vec<Link>,
    c_links: Vec<CabiLink>,
    sp_starts: Vec<u32>,
    sp_targets: Vec<u32>,
    nt_starts: Vec<u32>,
    nt_targets: Vec<u32>,
    nt_reps: u32,
    closed: Vec<u32>,
    tree_starts: Vec<u32>,
    tree_reps: u32,
    kanizu: Option<KNetwork>,
    warmups: usize,
    runs: usize,
}

fn make_grid_workload(
    name: &'static str,
    rows: u32,
    cols: u32,
    one_way_pct: u64,
    sp_count: usize,
    nt_reps: u32,
    closed_count: usize,
    tree_reps: u32,
    with_kanizu: bool,
    warmups: usize,
    runs: usize,
    r: &mut Random,
) -> Workload {
    let node_count = rows * cols;
    let mut knet = if with_kanizu {
        let mut nodes = BTreeMap::new();
        for row in 0..rows {
            for col in 0..cols {
                let id = (row * cols + col) as u64;
                // 10 m grid spacing near (0, 0).
                nodes.insert(
                    KNodeId(id),
                    KNode {
                        at: [col as f64 * 0.0001, row as f64 * 0.0001],
                        floor: Ordinal(0),
                    },
                );
            }
        }
        Some(KNetwork {
            nodes,
            edges: BTreeMap::new(),
        })
    } else {
        None
    };

    let est_links = ((rows - 1) * cols + rows * (cols - 1)) as usize;
    let mut links = Vec::with_capacity(est_links);
    let mut add_link = |u: u32, v: u32, factor: f64, one_way: bool| {
        let eid = links.len() as u64;
        let cost = if let Some(kn) = knet.as_mut() {
            kn.edges.insert(
                KEdgeId(eid),
                KEdge {
                    from: KNodeId(u as u64),
                    to: KNodeId(v as u64),
                    via: Vec::new(),
                    one_way,
                    accessible: true,
                    width_limited: false,
                    connector: None,
                    in_floor_steps: None,
                    cost: factor,
                },
            );
            edge_length_m(kn, KEdgeId(eid)).unwrap() * factor
        } else {
            10.0 * factor
        };
        links.push(Link {
            from: u,
            to: v,
            cost,
            one_way,
        });
    };

    for row in 0..rows {
        for col in 0..cols {
            let u = row * cols + col;
            if col + 1 < cols {
                let factor = 0.75 + 1.5 * r.unit();
                let one_way = r.below(100) < one_way_pct;
                add_link(u, u + 1, factor, one_way);
            }
            if row + 1 < rows {
                let factor = 0.75 + 1.5 * r.unit();
                let one_way = r.below(100) < one_way_pct;
                add_link(u, u + cols, factor, one_way);
            }
        }
    }

    let c_links: Vec<CabiLink> = links
        .iter()
        .map(|l| CabiLink {
            from: l.from,
            to: l.to,
            cost: l.cost,
            one_way: if l.one_way { 1 } else { 0 },
            _pad0: 0,
            _pad1: 0,
            _pad2: 0,
            _pad3: 0,
        })
        .collect();

    let mut sp_starts = Vec::with_capacity(sp_count);
    let mut sp_targets = Vec::with_capacity(sp_count);
    if sp_count == 1 {
        sp_starts.push(0);
        sp_targets.push(node_count - 1);
    } else {
        for _ in 0..sp_count {
            sp_starts.push(r.below(node_count as u64) as u32);
            sp_targets.push(r.below(node_count as u64) as u32);
        }
    }

    let nt_starts = vec![0, cols - 1, (rows - 1) * cols, node_count - 1];
    let mid_r = rows / 2;
    let mid_c = cols / 2;
    let nt_targets = vec![
        mid_r * cols + mid_c,
        (mid_r / 2) * cols + mid_c,
        mid_r * cols + (mid_c / 2),
        (mid_r + mid_r / 2) * cols + mid_c,
    ];

    let mut closed = Vec::with_capacity(closed_count);
    let mid_link = links.len() / 2;
    for i in 0..closed_count {
        closed.push(((mid_link + i * 7) % links.len()) as u32);
    }

    let tree_starts = vec![0, node_count / 2, node_count - 1];

    Workload {
        name,
        node_count,
        links,
        c_links,
        sp_starts,
        sp_targets,
        nt_starts,
        nt_targets,
        nt_reps,
        closed,
        tree_starts,
        tree_reps,
        kanizu: knet,
        warmups,
        runs,
    }
}

fn run_blood(w: &Workload) -> CabiBenchOut {
    let mut out = CabiBenchOut::default();
    let rc = unsafe {
        atrium_route_bench(
            w.node_count,
            w.c_links.as_ptr(),
            w.c_links.len(),
            w.sp_starts.as_ptr(),
            w.sp_starts.len(),
            w.sp_targets.as_ptr(),
            w.sp_targets.len(),
            w.nt_starts.as_ptr(),
            w.nt_starts.len(),
            w.nt_targets.as_ptr(),
            w.nt_targets.len(),
            w.nt_reps,
            w.closed.as_ptr(),
            w.closed.len(),
            w.tree_starts.as_ptr(),
            w.tree_starts.len(),
            w.tree_reps,
            &mut out,
        )
    };
    if rc != 0 {
        panic!(
            "blood error rc={rc}, trap={}",
            unsafe { blood_last_trap_code() }
        );
    }
    out
}

fn run_rust(w: &Workload) -> CabiBenchOut {
    let base = reset_peak();
    let t0 = Instant::now();
    let net = Network::build(w.node_count, &w.links).unwrap();
    let build_ns = t0.elapsed().as_nanos() as u64;
    let graph_bytes = live_delta(base);

    let mut checksum: u64 = 14695981039346656037;

    let s0 = Instant::now();
    for (&s, &t) in w.sp_starts.iter().zip(&w.sp_targets) {
        let p = net.shortest_path(&[s], t, &[]).unwrap();
        checksum = hash_path(checksum, p);
    }
    let sp_ns = s0.elapsed().as_nanos() as u64;

    let n0 = Instant::now();
    for _ in 0..w.nt_reps {
        let p = net.nearest_target(&w.nt_starts, &w.nt_targets, &[]).unwrap();
        checksum = hash_path(checksum, p);
    }
    let nt_ns = n0.elapsed().as_nanos() as u64;

    let c0 = Instant::now();
    for (&s, &t) in w.sp_starts.iter().zip(&w.sp_targets) {
        let p = net.shortest_path(&[s], t, &w.closed).unwrap();
        checksum = hash_path(checksum, p);
    }
    let closed_ns = c0.elapsed().as_nanos() as u64;

    let tr0 = Instant::now();
    for _ in 0..w.tree_reps {
        let tree = net.shortest_from(&w.tree_starts, &[]).unwrap();
        let step = if w.node_count > 16 {
            w.node_count / 16
        } else {
            1
        };
        let mut probe = 0u32;
        while probe < w.node_count {
            match tree.cost_to(probe).unwrap() {
                None => checksum = hash_u64(checksum, 0xFFFF),
                Some(c) => checksum = hash_u64(checksum, c.to_bits()),
            }
            probe += step;
        }
    }
    let tree_ns = tr0.elapsed().as_nanos() as u64;
    let peak_bytes = peak_delta(base);
    drop(net);

    CabiBenchOut {
        build_ns,
        sp_ns,
        nt_ns,
        closed_ns,
        tree_ns,
        graph_bytes,
        peak_bytes,
        checksum,
    }
}

struct KanizuOut {
    build_ns: u64,
    sp_ns: u64,
    closed_ns: u64,
    tree_ns: u64,
    graph_bytes: u64,
    peak_bytes: u64,
    tree_costs: Vec<Option<f64>>,
    sp_costs: Vec<Option<f64>>,
}

fn run_kanizu(w: &Workload) -> Option<KanizuOut> {
    let knet = w.kanizu.as_ref()?;
    let opts = KOpts::default();
    let base = reset_peak();
    let t0 = Instant::now();
    let graph = KGraph::build(knet, opts);
    let build_ns = t0.elapsed().as_nanos() as u64;
    let graph_bytes = live_delta(base);

    // Kanizu's `shortest` rebuilds its graph on each call; run the first min(5, len) queries so
    // large graphs stay fast, then scale to per-query time.
    let sp_n = w.sp_starts.len().min(5);
    let mut sp_costs = Vec::with_capacity(sp_n);
    let s0 = Instant::now();
    for i in 0..sp_n {
        let r = shortest(
            knet,
            KNodeId(w.sp_starts[i] as u64),
            KNodeId(w.sp_targets[i] as u64),
            opts,
        );
        sp_costs.push(r.map(|x| x.cost));
    }
    let sp_ns = (s0.elapsed().as_nanos() as u64) * (w.sp_starts.len() as u64) / (sp_n as u64);

    let excluded: BTreeSet<KEdgeId> = w.closed.iter().map(|&c| KEdgeId(c as u64)).collect();
    let c0 = Instant::now();
    for i in 0..sp_n {
        black_box(shortest_excluding(
            knet,
            KNodeId(w.sp_starts[i] as u64),
            KNodeId(w.sp_targets[i] as u64),
            opts,
            &excluded,
        ));
    }
    let closed_ns = (c0.elapsed().as_nanos() as u64) * (w.sp_starts.len() as u64) / (sp_n as u64);

    let k_starts: Vec<KNodeId> = w.tree_starts.iter().map(|&s| KNodeId(s as u64)).collect();
    let mut tree_costs = Vec::new();
    let tr0 = Instant::now();
    for rep in 0..w.tree_reps {
        let tree = graph.shortest_from(knet, &k_starts);
        if rep == 0 {
            let step = if w.node_count > 16 {
                w.node_count / 16
            } else {
                1
            };
            let mut probe = 0u32;
            while probe < w.node_count {
                tree_costs.push(tree.to(KNodeId(probe as u64)).map(|tr| tr.cost));
                probe += step;
            }
        }
        black_box(tree);
    }
    let tree_ns = tr0.elapsed().as_nanos() as u64;
    let peak_bytes = peak_delta(base);
    drop(graph);

    Some(KanizuOut {
        build_ns,
        sp_ns,
        closed_ns,
        tree_ns,
        graph_bytes,
        peak_bytes,
        tree_costs,
        sp_costs,
    })
}

fn fmt_mb(bytes: u64) -> String {
    format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
}

fn main() {
    assert_eq!(unsafe { blood_thread_enter() }, 0);
    let mut r = Random(SEED);

    let workloads = vec![
        make_grid_workload("Building (1k nodes, 2k links)", 25, 40, 10, 40, 20, 10, 5, true, 2, 15, &mut r),
        make_grid_workload("City grid (10k nodes, 20k links)", 100, 100, 15, 20, 10, 20, 3, true, 2, 15, &mut r),
        make_grid_workload("District (50k nodes, 100k links)", 200, 250, 15, 10, 5, 40, 2, true, 1, 7, &mut r),
        make_grid_workload("Mega grid (1,000,000 nodes, 2M links)", 1000, 1000, 0, 1, 1, 100, 1, false, 1, 3, &mut r),
    ];

    for w in &workloads {
        // Verify exact bit-for-bit agreement between Blood and Plain Rust, and cost agreement with Kanizu.
        let b0 = run_blood(w);
        let r0 = run_rust(w);
        assert_eq!(
            b0.checksum, r0.checksum,
            "Blood vs Plain Rust checksum mismatch on {}",
            w.name
        );

        if let Some(k0) = run_kanizu(w) {
            let net = Network::build(w.node_count, &w.links).unwrap();
            for (i, k_cost) in k0.sp_costs.iter().enumerate() {
                let r_cost = net
                    .shortest_path(&[w.sp_starts[i]], w.sp_targets[i], &[])
                    .unwrap()
                    .map(|p| p.cost);
                match (r_cost, *k_cost) {
                    (None, None) => {}
                    (Some(a), Some(b)) => {
                        assert!(
                            (a - b).abs() <= 1e-9 * a.abs().max(1.0),
                            "Kanizu sp mismatch on {} q={i}: rust={a} kanizu={b}",
                            w.name
                        );
                    }
                    _ => panic!("Kanizu reachability mismatch on {} q={i}", w.name),
                }
            }
            let tree = net.shortest_from(&w.tree_starts, &[]).unwrap();
            let step = if w.node_count > 16 {
                w.node_count / 16
            } else {
                1
            };
            let mut idx = 0;
            let mut probe = 0u32;
            while probe < w.node_count {
                let rc = tree.cost_to(probe).unwrap();
                let kc = k0.tree_costs[idx];
                match (rc, kc) {
                    (None, None) => {}
                    (Some(a), Some(b)) => {
                        assert!(
                            (a - b).abs() <= 1e-9 * a.abs().max(1.0),
                            "Kanizu tree mismatch on {} node={probe}: rust={a} kanizu={b}",
                            w.name
                        );
                    }
                    _ => panic!("Kanizu tree reachability mismatch on {} node={probe}", w.name),
                }
                idx += 1;
                probe += step;
            }
        }

        // Interleaved timing rounds, keeping fastest of `w.runs`.
        let mut best_b = CabiBenchOut {
            build_ns: u64::MAX,
            sp_ns: u64::MAX,
            nt_ns: u64::MAX,
            closed_ns: u64::MAX,
            tree_ns: u64::MAX,
            graph_bytes: b0.graph_bytes,
            peak_bytes: b0.peak_bytes,
            checksum: b0.checksum,
        };
        let mut best_r = CabiBenchOut {
            build_ns: u64::MAX,
            sp_ns: u64::MAX,
            nt_ns: u64::MAX,
            closed_ns: u64::MAX,
            tree_ns: u64::MAX,
            graph_bytes: r0.graph_bytes,
            peak_bytes: r0.peak_bytes,
            checksum: r0.checksum,
        };
        let mut best_k_build = u64::MAX;
        let mut best_k_sp = u64::MAX;
        let mut best_k_closed = u64::MAX;
        let mut best_k_tree = u64::MAX;
        let mut k_graph_bytes = 0u64;
        let mut k_peak_bytes = 0u64;

        for round in 0..(w.warmups + w.runs) {
            let b = run_blood(w);
            let r_out = run_rust(w);
            let k_out = run_kanizu(w);
            if round >= w.warmups {
                best_b.build_ns = best_b.build_ns.min(b.build_ns);
                best_b.sp_ns = best_b.sp_ns.min(b.sp_ns);
                best_b.nt_ns = best_b.nt_ns.min(b.nt_ns);
                best_b.closed_ns = best_b.closed_ns.min(b.closed_ns);
                best_b.tree_ns = best_b.tree_ns.min(b.tree_ns);
                best_b.graph_bytes = b.graph_bytes;
                best_b.peak_bytes = b.peak_bytes;

                best_r.build_ns = best_r.build_ns.min(r_out.build_ns);
                best_r.sp_ns = best_r.sp_ns.min(r_out.sp_ns);
                best_r.nt_ns = best_r.nt_ns.min(r_out.nt_ns);
                best_r.closed_ns = best_r.closed_ns.min(r_out.closed_ns);
                best_r.tree_ns = best_r.tree_ns.min(r_out.tree_ns);
                best_r.graph_bytes = r_out.graph_bytes;
                best_r.peak_bytes = r_out.peak_bytes;

                if let Some(k) = k_out {
                    best_k_build = best_k_build.min(k.build_ns);
                    best_k_sp = best_k_sp.min(k.sp_ns);
                    best_k_closed = best_k_closed.min(k.closed_ns);
                    best_k_tree = best_k_tree.min(k.tree_ns);
                    k_graph_bytes = k.graph_bytes;
                    k_peak_bytes = k.peak_bytes;
                }
            }
        }

        let sp_div = w.sp_starts.len() as f64;
        let nt_div = w.nt_reps as f64;
        let tr_div = w.tree_reps as f64;
        let to_ms = |ns: u64, div: f64| (ns as f64 / 1e6) / div;

        println!("=== {} (fastest of {}, bit-exact verified) ===", w.name, w.runs);
        println!(
            "{:<26} {:>11} {:>11} {:>11} {:>11}",
            "Operation", "Blood (ms)", "Rust (ms)", "Kanizu (ms)", "Blood/Rust"
        );
        let row = |label: &str, b_ms: f64, r_ms: f64, k_ms: Option<f64>| {
            let ks = k_ms
                .map(|v| format!("{v:>11.3}"))
                .unwrap_or_else(|| format!("{:>11}", "—"));
            println!(
                "{:<26} {:>11.3} {:>11.3} {} {:>10.2}x",
                label,
                b_ms,
                r_ms,
                ks,
                b_ms / r_ms
            );
        };
        let has_k = w.kanizu.is_some();
        row("build graph", to_ms(best_b.build_ns, 1.0), to_ms(best_r.build_ns, 1.0), has_k.then(|| to_ms(best_k_build, 1.0)));
        row("shortest_path (per q)", to_ms(best_b.sp_ns, sp_div), to_ms(best_r.sp_ns, sp_div), has_k.then(|| to_ms(best_k_sp, sp_div)));
        row("nearest_target (per q)", to_ms(best_b.nt_ns, nt_div), to_ms(best_r.nt_ns, nt_div), None);
        row("closed links sp (per q)", to_ms(best_b.closed_ns, sp_div), to_ms(best_r.closed_ns, sp_div), has_k.then(|| to_ms(best_k_closed, sp_div)));
        row("shortest_from tree", to_ms(best_b.tree_ns, tr_div), to_ms(best_r.tree_ns, tr_div), has_k.then(|| to_ms(best_k_tree, tr_div)));
        if has_k {
            println!(
                "memory (graph / peak):     Blood {} / {} | Rust {} / {} | Kanizu {} / {}",
                fmt_mb(best_b.graph_bytes),
                fmt_mb(best_b.peak_bytes),
                fmt_mb(best_r.graph_bytes),
                fmt_mb(best_r.peak_bytes),
                fmt_mb(k_graph_bytes),
                fmt_mb(k_peak_bytes),
            );
        } else {
            println!(
                "memory (graph / peak):     Blood {} / {} | Rust {} / {}",
                fmt_mb(best_b.graph_bytes),
                fmt_mb(best_b.peak_bytes),
                fmt_mb(best_r.graph_bytes),
                fmt_mb(best_r.peak_bytes),
            );
        }
        println!();
    }

    unsafe { blood_thread_leave() };
}
