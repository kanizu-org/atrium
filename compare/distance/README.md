# Lengths of polylines on a sphere: Blood and plain Rust

This benchmark measures the great-circle length of GPS tracks, flight paths and road links on a sphere of any radius. See the [specification](SPEC.md) and [scoring rules](../README.md). The comparison covers accuracy and speed in Blood and plain Rust.

- **Blood:** [`packages/transfuse/sphere.blood`](../../packages/transfuse/sphere.blood): `great_circle_length` for one polyline, `great_circle_lengths` for many
- **Blood, plain first version:** [`blood_cabi/plain.blood`](blood_cabi/plain.blood), kept for timing
- **Plain Rust:** [`rust/src/lib.rs`](rust/src/lib.rs), with the first version in [`rust/src/plain.rs`](rust/src/plain.rs)

Measured on 2026-12-26 with Blood 0.0.23 (`#304e45c1`) and Rust 1.100.0 (`0ef1bc386`), on a shared 8-thread cloud machine (Intel Xeon, Linux 6.12.115 x86_64). Both build for `x86-64-v3` in release mode with overflow checks on.

## In short

- **Results** — 67 acceptance cases, the same in both languages, pass in both. Expected lengths come from a 60-digit reference that uses a different formula. In each language the plain and the tuned version give the same bits on every case and on every benchmark length.
- **Speed** — Tuned Blood took 1.01–1.04 times as long as tuned Rust across the four workloads. The tuned versions saved time on street links and long tracks. For two-point links, the plain versions were faster.

## Results

[`cases.py`](cases.py) writes the 67 cases as [`packages/transfuse/sphere_acceptance_tests.blood`](../../packages/transfuse/sphere_acceptance_tests.blood) and [`rust/tests/acceptance.rs`](rust/tests/acceptance.rs). It works out each expected length with Python's `decimal` module at 60 digits, from the angle between unit vectors, `atan2(|a × b|, a · b)`, using π to high precision. The code under test uses the spherical form of Vincenty's formula instead. `--check` compares the reference with every closed form in the table (quarter and half circles, an octant triangle, 720 steps along a parallel, a pole to a point), and with a float haversine.

```sh
python3 compare/distance/cases.py --check
```

The cases cover the following inputs and checks.

- empty, one-point and repeated-point polylines, which must give exactly 0
- the poles, opposite points, nearly opposite points and a step of a tenth of a millimetre
- the antimeridian, both stored and unwrapped, the 0 to 360 convention, and the limits ±540
- cities in both hemispheres, a rim on Mars, a traverse on the Moon, and seeded tracks across the south pole
- radii from `2^-1074`, the smallest `f64` (a quarter circle of it rounds to two of its units), up to 1e300
- 128 half turns of a unit sphere followed by 1000 steps of 1.5e-12 degrees, which a plain sum drops. A reviewer found this. The first versions used a plain sum and failed it in both languages, so all four versions now add with Neumaier's compensated sum.
- every error, the order of the errors, the lowest bad index, and many polylines with empty ones among them

The benchmark compares all four versions against a floating-point implementation of the reference before timing. The largest recorded error was 5.6% of the allowed `1e-14 · radius · max(segments, 1) + 2^-1074`. The greatest relative difference between the two languages was 1.4e-10 on street links.

The hand-written tests cover properties in [`sphere_tests.blood`](../../packages/transfuse/sphere_tests.blood) and [`rust/tests/sphere.rs`](rust/tests/sphere.rs) (direction doesn't matter, exact scaling with the radius, sum of segments, many equal to one at a time, triangle inequality), and plain against tuned on 200 seeded inputs with bad points and overflows in both languages.

## Generating the tracks

The [generator](bench/src/main.rs) draws starting locations uniformly by area between about 85° south and north. Each step follows a great circle for the requested distance. The next turn starts from the bearing **on arrival**, so a northbound track that crosses the north pole can continue south on the opposite meridian. A regression test covers that crossing.

The previous approximation clipped latitudes at ±89.9° and converted eastward steps into longitude using the new latitude. It trapped tracks near the poles and distorted step lengths. With the same seed, 52.93% of flight vertices were beyond 80° north or south. The corrected tracks have 1.60% there. The timings below replace all runs with the old generator.

Before timing, the generator measures every stored segment independently with the haversine formula. The run stops if the measured and drawn lengths differ by more than 100 nm. The logs give each group's actual step range, maximum discrepancy and count of vertices beyond 80°. Flight steps measured 2,000.025–19,999.968 m. The largest discrepancy across all four groups was 8.92 nm.

## Speed

[`run.sh`](run.sh) builds both and times one batched call per group and version, never one call per vertex or polyline. It uses seeded synthetic data. Times are nanoseconds per vertex, the fastest of 15 runs after 2 warm-ups, with the four versions taking turns on one thread. The timing holds `/tmp/atrium-bench-timing.lock`, so that other timing runs on the machine wait. Ranges are lowest to highest over three whole runs ([`results/`](results/)).

| Group | Polylines | Vertices | Blood plain | Blood tuned | Rust plain | Rust tuned |
|---|---:|---:|---:|---:|---:|---:|
| Two-point links, 10 m to 2 km | 500,000 | 1,000,000 | 26.22–26.91 | 26.84–26.97 | 24.85–25.33 | 26.37–26.62 |
| Street links, 2 to 8 vertices 5–120 m apart | 200,000 | 1,000,307 | 38.49–38.93 | 31.60–32.04 | 36.27–37.39 | 31.07–31.41 |
| GPS tracks, 1–12 m steps | 20 | 1,000,000 | 44.66–46.39 | 33.42–33.65 | 41.97–43.08 | 32.86–32.99 |
| Flight tracks, 2–20 km steps | 200 | 1,000,000 | 46.19–46.85 | 33.99–34.22 | 42.19–43.36 | 32.89–32.96 |

| Group | Blood ÷ Rust, plain | Blood ÷ Rust, tuned | Tuned ÷ plain, Blood | Tuned ÷ plain, Rust |
|---|---:|---:|---:|---:|
| Two-point links | 1.06 | 1.01–1.02 | 1.00–1.02 | 1.05–1.07 |
| Street links | 1.04–1.06 | 1.01–1.03 | 0.81–0.83 | 0.84–0.86 |
| GPS tracks | 1.06–1.08 | 1.02 | 0.73–0.75 | 0.77–0.78 |
| Flight tracks | 1.08–1.10 | 1.03–1.04 | 0.73–0.74 | 0.76–0.78 |

```sh
./compare/distance/run.sh
```

### The tuning

Plain versions check every vertex in a separate pass, then compute `sin_cos` for both latitudes and the longitude difference on every segment. Tuned versions validate each vertex as they go and keep its latitude sine and cosine for the next segment. These two changes were measured together. Both versions use compensated summation.

- On street links, GPS tracks and flight tracks, the combined changes saved about 17–27% in Blood and 14–24% in Rust.
- A two-point link has no intermediate vertex to reuse. On this workload tuning increased elapsed time by up to 2.4% in Blood and 7.2% in Rust.

## Limitations

- The model measures distance on a sphere. Ellipsoidal geodesics give different lengths.
- The API accepts longitudes within ±540°.
- All workloads are synthetic and ran on a single thread on one Linux machine. Each group has a particular distribution of latitudes, headings and step lengths. Small timing differences may vary across systems and workloads.

## For Kanizu

This comparison suggests testing reuse of latitude calculations where many segments share a vertex. For a routing network made of short links, that could mean storing values per node. Measure the cost of preparing and storing those values along with the time spent searching. This benchmark covers only polyline lengths.

## Files

| File | What it is |
|---|---|
| [`SPEC.md`](SPEC.md) | The job, written before the code |
| [`cases.py`](cases.py) | Acceptance cases and the 60-digit reference |
| [`blood_cabi/`](blood_cabi/) | C entry points for both Blood versions, the plain version and a test that it gives the same bits |
| [`rust/`](rust/) | Plain Rust, both versions, with tests |
| [`bench/`](bench/) | The timing program, with its own float reference |
| [`run.sh`](run.sh) | Builds and times everything |
| [`results/`](results/) | Raw output of the three runs |
