//! Plain Rust C-ABI wrapper mirroring `compare/route/blood_cabi` for library size comparison.

use std::time::Instant;

use capillary_route::{Link, Network, Path, RouteError};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CabiLink {
    pub from: u32,
    pub to: u32,
    pub cost: f64,
    pub one_way: u8,
    pub _pad0: u8,
    pub _pad1: u8,
    pub _pad2: u8,
    pub _pad3: u32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct CabiBenchOut {
    pub build_ns: u64,
    pub sp_ns: u64,
    pub nt_ns: u64,
    pub closed_ns: u64,
    pub tree_ns: u64,
    pub graph_bytes: u64,
    pub peak_bytes: u64,
    pub checksum: u64,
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

fn err_code(e: RouteError) -> i32 {
    match e {
        RouteError::InvalidCost { .. } => -1,
        RouteError::NodeOutOfRange { .. } => -2,
        RouteError::LinkOutOfRange { .. } => -3,
        RouteError::TooLarge => -4,
    }
}

/// # Safety
/// All slices must point to valid memory for their given lengths, and `out` must be writable.
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn rust_route_bench(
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
) -> i32 {
    let (c_links, sp_starts, sp_targets, nt_starts, nt_targets, closed, tree_starts) = unsafe {
        (
            std::slice::from_raw_parts(c_links, c_links_len),
            std::slice::from_raw_parts(sp_starts, sp_starts_len),
            std::slice::from_raw_parts(sp_targets, sp_targets_len),
            std::slice::from_raw_parts(nt_starts, nt_starts_len),
            std::slice::from_raw_parts(nt_targets, nt_targets_len),
            std::slice::from_raw_parts(closed, closed_len),
            std::slice::from_raw_parts(tree_starts, tree_starts_len),
        )
    };
    let links: Vec<Link> = c_links
        .iter()
        .map(|cl| Link {
            from: cl.from,
            to: cl.to,
            cost: cl.cost,
            one_way: cl.one_way != 0,
        })
        .collect();
    let t0 = Instant::now();
    let net = match Network::build(node_count, &links) {
        Ok(n) => n,
        Err(e) => return err_code(e),
    };
    let build_ns = t0.elapsed().as_nanos() as u64;
    let mut checksum: u64 = 14695981039346656037;

    let s0 = Instant::now();
    for i in 0..sp_starts.len().min(sp_targets.len()) {
        match net.shortest_path(&[sp_starts[i]], sp_targets[i], &[]) {
            Ok(p) => checksum = hash_path(checksum, p),
            Err(e) => return err_code(e),
        }
    }
    let sp_ns = s0.elapsed().as_nanos() as u64;

    let n0 = Instant::now();
    for _ in 0..nt_reps {
        match net.nearest_target(nt_starts, nt_targets, &[]) {
            Ok(p) => checksum = hash_path(checksum, p),
            Err(e) => return err_code(e),
        }
    }
    let nt_ns = n0.elapsed().as_nanos() as u64;

    let c0 = Instant::now();
    for i in 0..sp_starts.len().min(sp_targets.len()) {
        match net.shortest_path(&[sp_starts[i]], sp_targets[i], closed) {
            Ok(p) => checksum = hash_path(checksum, p),
            Err(e) => return err_code(e),
        }
    }
    let closed_ns = c0.elapsed().as_nanos() as u64;

    let tr0 = Instant::now();
    for _ in 0..tree_reps {
        let tree = match net.shortest_from(tree_starts, &[]) {
            Ok(t) => t,
            Err(e) => return err_code(e),
        };
        let step = if node_count > 16 { node_count / 16 } else { 1 };
        let mut probe = 0u32;
        while probe < node_count {
            match tree.cost_to(probe) {
                Ok(None) => checksum = hash_u64(checksum, 0xFFFF),
                Ok(Some(c)) => checksum = hash_u64(checksum, c.to_bits()),
                Err(e) => return err_code(e),
            }
            probe += step;
        }
    }
    let tree_ns = tr0.elapsed().as_nanos() as u64;

    unsafe {
        *out = CabiBenchOut {
            build_ns,
            sp_ns,
            nt_ns,
            closed_ns,
            tree_ns,
            graph_bytes: 0,
            peak_bytes: 0,
            checksum,
        };
    }
    0
}
