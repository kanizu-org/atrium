# Repeating the speed comparisons

Start from a clean checkout. Run each part's `run.sh` three times in separate processes on the same quiet machine. Keep the inputs, build flags and CPU assignment fixed. Save each log with the date, Git revision, CPU, operating system, compiler versions, CPU target and command. Keep the results of the correctness checks alongside the times. Use CI for correctness checks and keep timing thresholds out of CI.

For each operation, input size and thread count, report each language's **median and range (minimum to maximum)** over the three runs, in the original unit. Most scripts report the fastest of 15 repeats after two warm-ups. Three suites vary this procedure.

- **Plane** reports the median of 15 after two warm-ups. Keep PROJ setup time separate.
- **Route** uses one warm-up and the fastest of seven for the district or three for the million-node grid.
- **Cover** uses the fastest of five, with Rust first each time.

Divide the Blood median by the Rust median. Treat a ratio from **0.95 through 1.05**, or any overlap between the two ranges, as **inconclusive**. Otherwise a lower time wins on that input. This is a reporting convention. Three runs cannot establish statistical significance.

## Synthetic inputs

The links lead to the generators. Each uses SplitMix64. A suite draws its groups in order from one seed, except that cover restarts the generator for each map. Record a new series when the generator or distribution changes, even if the seed stays the same. Keep previous scores with their original revision.

| Generator | Seed | Distribution and size |
|---|---|---|
| [Plane](plane/rust_bench/src/main.rs) | `0xA3_2026_1225_0001` | 10,000 points in each of 19 Japanese plane zones. Independent uniform offsets within ±2° of the origin in latitude and longitude, with heights from −2,000 to 2,000 m. |
| [Label](label/bench/src/main.rs) | `0xA8_2026_1225` | Randomly rotated and translated shapes. 1,000 rooms drawn from four outlines, 100 floors with 16 holes, 50 parcels or lakes with 540 corners, two 20,000-corner coastlines and 50 rectangular corridors. Tolerances in order are 0.01, 0.01, 0.1, 10 and 0.05 m. |
| [WKB](wkb/bench/src/main.rs) | `0xA9_2026_1225` | Little-endian ISO inputs include 2,000 points, 500 polygons with two holes, 100 XYZ lines of 200 vertices, 20 four-part coastlines of 5,000 vertices and 200 nested collections. Also 500 big-endian XYZM polygons with SRIDs and 10,000 reads cycling through seven malformed inputs. Round trips include a byte checksum. |
| [Route](route/bench/src/main.rs) | `0xA10_2026_1225` | Four grids of 25×40, 100×100, 200×250 and 1,000×1,000 nodes. Horizontal and vertical links have uniform cost multipliers from 0.75 to 2.25 and one-way probabilities of 10%, 15%, 15% and 0%. Single-pair queries use 40, 20 and 10 random pairs, then one corner-to-corner pair on the largest grid. |
| [STEP](step/bench/src/main.rs) | `0xA11_2026_1226` | Four IFC text files. The first mixes 40,000 points with 20,000 four-point loops. The second contains four lists of 12,000 XYZ points. The last two each have 30,000 records, one mixing walls and properties and one cycling through three text encodings. |
| [Join](join/bench/src/main.rs) | `0xA12_2026_1226` | Jittered 100 m cells with holes in one tenth of them. Test 400,000 uniformly placed points on 40,000 parcels and 100,000 on 400 districts using 1, 2 and 4 threads. Separately query 200,000 random boxes with 20,000 square windows. |
| [Mesh](mesh/bench/src/main.rs) | `0xA13_2026_1226` | A ragged island of 65,536 corners, 5,000 floor slabs with two to five bays and one or two shafts each, and a fixed sheet with a 100×100 grid of square holes. |
| [Cover](cover/data.py) | `1` | Square plots of 25 m in rows. Each corner gets independent integer offsets from −20 to 20 mm on both axes. The maximum gap is 100 mm. Run `./compare/cover/run.sh parcels-2000` for 2,000 plots or pass `parcels-40000` for 40,000. The default also downloads [real maps](cover/DATA.md). |
| [Distance](distance/bench/src/main.rs) | `0xD15_2026_1226` | Starts uniform by area between about 85° S and 85° N on a sphere of radius 6,371,008.8 m. Uniform step lengths of 10–2,000 m on 500,000 two-point links, 5–120 m on 200,000 street links of 2–8 vertices, 1–12 m on 20 GPS tracks of 50,000 vertices and 2–20 km on 200 flights of 5,000 vertices. |

[Distance now follows great-circle arcs](distance/README.md#generating-the-tracks). The old generator clipped tracks near the poles, changing the latitude distribution and step lengths. Compare plain with plain and tuned with tuned on the same generator.

The [label](label/run.sh), [WKB](wkb/run.sh) and [route](route/run.sh) scripts pin Kanizu source files by commit and SHA-256. Keep those pins with the results. Kanizu rebuilds the graph for each single-pair query and runs at most five pairs per grid. All three implementations reuse the graph for the full-tree comparison. The largest grid omits Kanizu.
