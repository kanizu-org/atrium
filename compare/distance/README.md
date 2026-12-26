# Lengths of polylines on a sphere: Blood and plain Rust

The great-circle length of a GPS track, a flight path or a link in a road network, on a sphere of any radius. A router uses it as the cost of a link. [`SPEC.md`](SPEC.md) is the job, and [`../README.md`](../README.md) says how parts are scored. This part is scored on results and speed only: no agent tries, planted bugs or Kanizu version.

- **Blood:** [`packages/transfuse/sphere.blood`](../../packages/transfuse/sphere.blood): `great_circle_length` for one polyline, `great_circle_lengths` for many
- **Blood, plain first version:** [`blood_cabi/plain.blood`](blood_cabi/plain.blood), kept for timing
- **Plain Rust:** [`rust/src/lib.rs`](rust/src/lib.rs), with the first version in [`rust/src/plain.rs`](rust/src/plain.rs)

Measured on 2026-12-26 with Blood 0.0.23 (`#304e45c1`) and Rust 1.100.0 (`0ef1bc386`), on a shared 8-thread cloud machine (Intel Xeon, Linux 6.12.115 x86_64). Both build for `x86-64-v3` in release mode with overflow checks on.

## In short

- **Results:** 67 acceptance cases, the same in both languages, pass in both. Expected lengths come from a 60-digit reference that uses a different formula. In each language the plain and the tuned version give the same bits on every case and on every benchmark length.
- **Speed:** Tuned Blood takes 1.01–1.03 times as long as tuned Rust on links and GPS tracks, and 1.18 on flight tracks. Keeping each vertex's latitude sine and cosine for the next segment saves 17–31 % in Blood and 13–22 % in Rust on polylines of three or more vertices, and nothing on two-point links.
- **Not shown:** Kanizu, other libraries, more than one thread, other machines.

## Results

[`cases.py`](cases.py) writes the 67 cases as [`packages/transfuse/sphere_acceptance_tests.blood`](../../packages/transfuse/sphere_acceptance_tests.blood) and [`rust/tests/acceptance.rs`](rust/tests/acceptance.rs). It works out each expected length with Python's `decimal` module at 60 digits, from the angle between unit vectors, `atan2(|a × b|, a · b)`, with exact π. The code under test uses the spherical form of Vincenty's formula instead. `--check` compares the reference with every closed form in the table (quarter and half circles, an octant triangle, 720 steps along a parallel, a pole to a point), and with a float haversine.

```sh
python3 compare/distance/cases.py --check
```

The cases cover:

- empty, one-point and repeated-point polylines, which must give exactly 0
- the poles, opposite points, nearly opposite points and a step of a tenth of a millimetre
- the antimeridian, both stored and unwrapped, the 0 to 360 convention, and the limits ±540
- cities in both hemispheres, a rim on Mars, a traverse on the Moon, and seeded tracks across the south pole
- radii from `2^-1074`, the smallest `f64` (a quarter circle of it rounds to two of its units), up to 1e300
- 128 half turns of a unit sphere followed by 1000 steps of 1.5e-12 degrees, which a plain sum drops. A reviewer found this. The first versions used a plain sum and failed it in both languages, so all four versions now add with Neumaier's compensated sum.
- every error, the order of the errors, the lowest bad index, and many polylines with empty ones among them

Each length must be within `1e-14 · radius · segments + 2^-1074` of the reference. Before timing, the benchmark checks all four versions against a float version of the reference: the tuned lengths use at most 5.6 % of that bound. Lengths from Blood and Rust are up to 1.8e-10 apart, relatively, on short links (about a nanometre on a 10 m link), because Blood's `sin`, `cos` and `atan2` are its own and Rust's come from glibc.

Also tested: hand-written properties in [`sphere_tests.blood`](../../packages/transfuse/sphere_tests.blood) and [`rust/tests/sphere.rs`](rust/tests/sphere.rs) (direction doesn't matter, exact scaling with the radius, sum of segments, many equal to one at a time, triangle inequality), and plain against tuned on 200 seeded inputs with bad points and overflows in both languages.

## Speed

[`run.sh`](run.sh) builds both and times one batched call per group and version, never one call per vertex or polyline. It uses seeded synthetic data. Times are nanoseconds per vertex, the fastest of 15 runs after 2 warm-ups, with the four versions taking turns on one thread. The timing holds `/tmp/atrium-bench-timing.lock`, so that other timing runs on the machine wait. Ranges are lowest to highest over three whole runs ([`results/`](results/)).

| Group | Polylines | Vertices | Blood plain | Blood tuned | Rust plain | Rust tuned |
|---|---:|---:|---:|---:|---:|---:|
| Two-point links, 10 m to 2 km | 500,000 | 1,000,000 | 25.90–25.99 | 26.53–26.71 | 24.45–24.53 | 26.07–26.14 |
| Street links, 2 to 8 vertices 5–120 m apart | 200,000 | 1,000,307 | 37.85–38.39 | 31.53–31.76 | 35.62–35.77 | 30.79–30.83 |
| GPS tracks, 1–12 m steps | 20 | 1,000,000 | 43.58–44.82 | 33.27–33.46 | 41.80–41.96 | 32.84–32.93 |
| Flight tracks, 2–20 km steps | 200 | 1,000,000 | 59.22–60.34 | 41.59–41.79 | 43.61–43.73 | 35.33–35.38 |

| Group | Blood ÷ Rust, plain | Blood ÷ Rust, tuned | Tuned ÷ plain, Blood | Tuned ÷ plain, Rust |
|---|---:|---:|---:|---:|
| Two-point links | 1.06 | 1.02 | 1.02–1.03 | 1.06–1.07 |
| Street links | 1.06–1.07 | 1.02–1.03 | 0.83 | 0.86–0.87 |
| GPS tracks | 1.04–1.07 | 1.01–1.02 | 0.74–0.77 | 0.78–0.79 |
| Flight tracks | 1.36–1.38 | 1.18 | 0.69–0.70 | 0.81 |

```sh
./compare/distance/run.sh
```

### The tuning

Plain versions check every vertex in a pass of their own, then take `sin_cos` of both latitudes and of the longitude difference for each segment. Tuned versions check each vertex as the loop reaches it, and keep the sine and cosine of a vertex's latitude for the next segment. That is two `sin_cos` a segment instead of three. Both give the same bits.

- On street links, GPS tracks and flight tracks this saves 17–31 % in Blood and 13–22 % in Rust. Blood saves more because its plain version cost more.
- On two-point links it saves nothing, since no vertex is shared, and the tuned loop is 2–7 % slower. A network that stores each node once would have to keep the node's sine and cosine to gain anything.
- Compensated summation cost about 2–4 ns a vertex. One earlier run with a plain sum, otherwise the same, gave 29.6 (Blood) and 30.8 (Rust) ns for tuned GPS tracks, against 33.3 and 32.9 here. That was a single run, so read it as a rough size.

### Where Blood falls behind

Flight tracks are the one group where Blood is slower: 1.36–1.38 times Rust's time plain and 1.18 tuned. The extra time sits mostly in the latitude `sin_cos` that tuning removes: tuning saves Blood about 18 ns a vertex there and Rust about 8. A probe of `sin_cos` alone, outside this repository, timed 2 million random arguments in one order (fastest of 7):

| Arguments, radians | Blood | Rust (glibc) |
|---|---:|---:|
| 0 to 0.1 | 4.2 ns | 6.6 ns |
| 0 to π/4 | 4.1 ns | 8.4 ns |
| 0 to 1.6 | 13.5 ns | 14.5 ns |
| 0 to 6.3 | 22.0 ns | 23.8 ns |

So Blood's `sin_cos` is no slower on its own, and faster for small arguments. Why flight tracks cost Blood more was not found. A test that kept the tracks away from the poles was set up wrongly and showed nothing, so it isn't reported.

## Limitations

- A sphere, not an ellipsoid. On WGS 84 the error is up to about 0.5 %.
- Vincenty's formula has an absolute error of a few units of `radius · 2^-53` a segment. On a 10 m link that is a relative error of about 1e-10. The haversine would be more precise relatively on very short links, but loses digits near opposite points.
- Longitudes past ±540 are refused, not wrapped.
- Data is synthetic. Only one machine, one thread, and x86-64 with glibc.
- Speed and results only. No agent tries, mutants or Kanizu code.

## For Kanizu

These are general findings. No Kanizu code or data was used.

- **Keep each vertex's trigonometry.** For any per-segment formula on latitudes, `sin` and `cos` of a vertex can serve both segments it belongs to. That saved a fifth to a third of the time on tracks. For a road network, keep them per node, since links share nodes and not vertices.
- **Use the `atan2` form of Vincenty's formula on a sphere.** It is accurate from millimetres to opposite points, where the haversine loses digits. Its speed against the haversine wasn't measured here.
- **Add long sums with compensation.** A plain sum of many short steps after a long way loses them all. Neumaier's sum cost roughly a tenth of the time here.
- **Batch, with an `ends` array.** One call for many polylines keeps per-call costs out, and errors can carry the index of the bad vertex.
- **Check while computing.** Checking in the same loop avoids a second pass over the data. Its share of the tuned version's gain wasn't measured apart.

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
