# Plane Coordinate Comparison: Blood vs. Plain Rust vs. PROJ

Repeatable accuracy, single-threaded speed, and stripped binary size comparison for Japan Plane Rectangular Coordinate System conversions (JGD2011 / GRS80, Zones I–XIX, EPSG:6669–6687) across three implementations:

1. **Blood (`atrium_plane_cabi`)** — Atrium's pure-Blood `transfuse` batch functions (`PlaneZone.forward_batch`, `PlaneZone.inverse_batch`), called from Rust through a C shared library built with `blood build --release --emit cdylib --emit-header`.
2. **Plain Rust (`kawase.rs`)** — the same 5th-order Kawase (GSI) Gauss-Krüger series written directly in Rust from the published formulas.
3. **PROJ (`proj = "=0.31.0"`)** — bundled PROJ 9.6.2 (matching Kanizu's `Cargo.toml`), called the way Kanizu's `convert_points` calls it: one kept `Proj::new_known_crs("EPSG:4326", "EPSG:66xx", None)` per zone and direction, converting one point at a time.

## How to repeat

One command builds the Blood `cdylib` + C header, builds a standalone plain-Rust `cdylib` for apples-to-apples size comparison, compiles the benchmark (including bundled PROJ from source on first run), prints stripped artifact sizes, and runs all accuracy and timing measurements:

```sh
./compare/plane/run.sh
```

Requirements: Blood `0.0.23` on `PATH`, Rust/Cargo, Clang/C++ compiler, `cmake`, `pkg-config`, `libsqlite3-dev`, `sqlite3`, and `strip`.

## Environment and build flags

Recorded on 2026-12-25 UTC (two consecutive runs of `./compare/plane/run.sh`):

- **CPU:** Intel(R) Xeon(R) CPU @ 2.30GHz (x86-64-v3 / AVX2, 1 thread used for all runs)
- **OS:** Linux 6.18.65 `x86_64`
- **Blood:** `blood 0.0.23 (#304e45c1, store vintage #ce5d0f30)`
  - Flags: `BLOOD_CPU=x86-64-v3`, `blood build atrium_plane_cabi --release --emit cdylib --emit-header ...` (overflow checks enabled by default)
- **Rust:** `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0`
  - Flags: `RUSTFLAGS="-C target-cpu=x86-64-v3 -C overflow-checks=yes"`, `--release` (`opt-level = 3`, `overflow-checks = true`)
- **PROJ:** `proj = "=0.31.0"` (`default-features = false`, `features = ["bundled_proj"]`), bundled PROJ `9.6.2` (EPSG `v12.013`, built via CMake Release)
- **Dataset:** fixed seed `0x00a3202612250001`, 10,000 points per zone × 19 zones = 190,000 points, uniformly sampled within ±2° latitude and ±2° longitude of each zone's origin. All three implementations receive the exact same points.

## Accuracy

Maximum Euclidean error across 10,000 points per zone (190,000 points total), in **millimetres**:

| Zone | Blood vs. PROJ (mm) | Rust vs. PROJ (mm) | Blood vs. Rust (mm) | Blood RT (mm) | Rust RT (mm) | PROJ RT (mm) |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 0.000004 | 0.000004 | 0.000002 | 0.000005 | 0.000005 | 0.000003 |
| 2 | 0.000004 | 0.000004 | 0.000002 | 0.000004 | 0.000004 | 0.000003 |
| 3 | 0.000033 | 0.000033 | 0.000002 | 0.000005 | 0.000004 | 0.000003 |
| 4 | 0.000004 | 0.000003 | 0.000002 | 0.000004 | 0.000005 | 0.000003 |
| 5 | 0.000032 | 0.000032 | 0.000002 | 0.000005 | 0.000004 | 0.000004 |
| 6 | 0.000004 | 0.000004 | 0.000002 | 0.000004 | 0.000005 | 0.000003 |
| 7 | 0.000032 | 0.000032 | 0.000002 | 0.000005 | 0.000004 | 0.000003 |
| 8 | 0.000004 | 0.000004 | 0.000002 | 0.000005 | 0.000004 | 0.000003 |
| 9 | 0.000033 | 0.000033 | 0.000002 | 0.000004 | 0.000004 | 0.000004 |
| 10 | 0.000031 | 0.000031 | 0.000003 | 0.000005 | 0.000006 | 0.000003 |
| 11 | 0.000004 | 0.000004 | 0.000003 | 0.000005 | 0.000006 | 0.000003 |
| 12 | 0.000004 | 0.000004 | 0.000003 | 0.000005 | 0.000006 | 0.000003 |
| 13 | 0.000004 | 0.000004 | 0.000003 | 0.000005 | 0.000006 | 0.000003 |
| 14 | 0.000002 | 0.000002 | 0.000002 | 0.000002 | 0.000003 | 0.000003 |
| 15 | 0.000002 | 0.000002 | 0.000001 | 0.000002 | 0.000003 | 0.000003 |
| 16 | 0.000002 | 0.000002 | 0.000002 | 0.000002 | 0.000003 | 0.000002 |
| 17 | 0.000003 | 0.000003 | 0.000001 | 0.000003 | 0.000002 | 0.000003 |
| 18 | 0.000003 | 0.000003 | 0.000001 | 0.000002 | 0.000002 | 0.000003 |
| 19 | 0.000003 | 0.000003 | 0.000002 | 0.000002 | 0.000003 | 0.000003 |
| **Max** | **0.000033** | **0.000033** | **0.000003** | **0.000005** | **0.000006** | **0.000004** |

Both Blood and plain Rust agree with PROJ to **≤ 0.000033 mm (33 nm)** across all 19 zones, and with each other to **≤ 0.000003 mm (3 nm)**. The tiny 31–33 nm bump on Zones 3, 5, 7, 9, and 10 comes from repeating fractional-degree central meridians (10', 20', 50') differing by ~1 ULP from `proj.db`'s decimal representation; the other 14 zones match PROJ to 2–4 nm. Round-trip errors (`geo -> plane -> geo`) are ≤ 6 nm for all three.

## Speed

Single-threaded throughput over 190,000 points (median of 15 timed runs after 2 warm-ups, pre-allocated output buffers). Two full invocations of `./compare/plane/run.sh` held within ~1–3%:

| Benchmark | Run 1 (pts/s) | Run 1 (ns/pt) | Run 2 (pts/s) | Run 2 (ns/pt) |
|---|---:|---:|---:|---:|
| **Blood forward** | 2,575,132 | 388.3 | 2,656,152 | 376.5 |
| **Rust forward** | 3,602,374 | 277.6 | 3,524,459 | 283.7 |
| **PROJ forward** | 3,805,408 | 262.8 | 3,817,527 | 261.9 |
| **Blood inverse** | 2,904,472 | 344.3 | 2,990,928 | 334.3 |
| **Rust inverse** | 4,248,103 | 235.4 | 4,299,208 | 232.6 |
| **PROJ inverse** | 3,429,387 | 291.6 | 3,452,291 | 289.7 |

**PROJ cold setup time (separate from per-point runs):**

- Creating all 38 `Proj::new_known_crs` transforms (19 forward + 19 inverse, opening `proj.db`): **264.6 ms** (Run 1, 6.96 ms/transform) / **268.1 ms** (Run 2, 7.06 ms/transform).
- Blood and plain Rust have zero database startup cost (`< 1 µs` to compute `ZoneParams`).

## Size (stripped)

| Artifact | Stripped size | Notes |
|---|---:|---|
| **Blood `cdylib`** (`libatrium_plane.so`) | **124,960 B (122.0 KiB)** | `strip --strip-unneeded`, includes hidden Blood runtime + `transfuse` |
| **Plain Rust `cdylib`** (`librust_plane.so`) | **317,840 B (310.4 KiB)** | `strip --strip-unneeded`, zero external crates (`std` only) |
| **PROJ static archive** (`libproj.a`) | **22,550,378 B (21.5 MiB)** | `strip --strip-debug` |
| **PROJ database** (`proj.db`) | **9,400,320 B (9.0 MiB)** | Required at runtime alongside PROJ |
| **PROJ combined (`libproj.a` + `proj.db`)** | **31,950,698 B (30.5 MiB)** | Static archive + database |
| **Linked `plane-compare` binary** | **13,507,552 B (12.9 MiB)** | `strip --strip-unneeded`, links `libproj.a` + `libsqlite3` + Blood FFI (still needs 9.0 MiB `proj.db` on disk → ~21.9 MiB total) |

## Effort (writing this in Blood)

Writing the math and C-ABI wrapper in Blood `0.0.23` was mostly straightforward, with a few rough edges worth noting:

- **Missing inverse hyperbolics:** `std.f64` provides `sinh`, `cosh`, `tanh`, and `log1p`, but not `asinh` or `atanh`, so both had to be implemented manually from `log1p` and tested carefully near zero.
- **Const-eval limits:** `sqrt` is not available in `const` expressions, so the first eccentricity `e` had to be written as a full-precision float literal and verified against `e^2` in tests.
- **Workspace & FFI boilerplate:** A local `.Path` dependency must live in the root `workspace.blood`, every `@export` symbol must be listed explicitly in `package.blood`'s `ffi.symbols`, and C callers must call `blood_thread_enter()` / `blood_thread_leave()` and check `blood_last_trap_code()`. In return, `blood build --emit-header` automatically generated a clean C11 header with `_Static_assert` layout checks.
- **Software math in stdlib:** Blood's `std.f64` trig/hyperbolic/log routines are pure-Blood software implementations rather than glibc's AVX2 `libm`, which accounts for most of the ~1.35–1.45× steady-state speed gap versus plain Rust running the identical Kawase recurrence.

## What the numbers mean for Kanizu

- **Accuracy is a non-issue:** The 5th-order Kawase series matches PROJ to 33 nm across all 19 zones (more than 3,000× tighter than 0.1 mm), so replacing PROJ for JGD2011 plane zones introduces zero practical error.
- **Startup and packaging are the big wins:** Initializing a single PROJ transform costs ~7 ms (the same time Blood takes to forward-convert ~18,000 points), and shipping PROJ + SQLite + `proj.db` adds ~22 MiB on disk versus **122 KiB** for Blood's stripped `cdylib` (or **310 KiB** for a standalone Rust `cdylib`) with no external database files to deploy or locate.
- **Steady-state throughput:** Blood's C-ABI batch call runs at ~2.6–3.0M pts/s (~330–390 ns/pt), which is ~0.7× of PROJ forward and ~0.85× of PROJ inverse, while plain Rust running the same Kawase formula reaches ~3.5–4.3M pts/s (faster than PROJ on inverse, within 7% on forward). For typical Kanizu CAD/floorplan sizes (hundreds to tens of thousands of vertices), all three finish in well under 10 ms once initialized.

## What the numbers don't show

- **Windows support:** These measurements are Linux `x86_64` only. Building and calling Blood's `cdylib` from Rust on Windows (MSVC/Clang) is untested here and belongs to job A-5.
- **General GIS / datum shifts:** PROJ handles arbitrary EPSG/WKT projections, datum shifts, and grid-shift files (such as TKY2JGD / PatchJGD). `transfuse` only implements JGD2011 / GRS80 Zones I–XIX and passes heights through unchanged (no geoid model).
- **Kanizu's full pipeline:** `kanizu-core`'s `convert_points` allocates a temporary `Vec` per call and walks nested `Geometry` structures, whereas this harness reuses pre-allocated contiguous slices for all three implementations.
- **Multi-threading and SIMD:** Everything here runs on one scalar thread; neither Blood nor plain Rust uses explicit SIMD or parallel chunking.
