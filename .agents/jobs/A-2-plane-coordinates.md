---
id: A-2
title: transfuse converts between latitude and longitude and Japan's plane zones
status: claimed
waits_on: A-1
agent: Antigravity, 2026-12-25T12:15:04Z
---

# A-2: Convert to Japan's plane coordinates and back

Good for Antigravity.

## Why

Checked at `1ca7626`: `packages/transfuse` has coordinate types but no conversion. This is the first real piece of the package, and the one to compare with Kanizu in A-3.

## Do

Work in `packages/transfuse`, in new files `plane.blood` and `plane_tests.blood`. Keep it pure Blood, with no dependencies and no host services.

1. **Zones:** a checked zone number, 1 to 19, with its origin. EPSG codes are 6669 to 6687. An invalid zone is an error, not a default.
2. **Forward and inverse:** `GeoCoord` to `ProjectedCoord` and back, on the GRS80 ellipsoid with scale 0.9999 on the central meridian. Use the series that the Geospatial Information Authority of Japan (GSI) publishes for plane rectangular coordinates (Kawase), up to the fifth order in `n`.
3. **Meridian convergence and grid scale** at a point.
4. **Batches:** forward and inverse over a slice, writing into a buffer the caller gives, so A-3 can time them without allocations.
5. **Benchmarks:** one public `bench_*` function each for forward and inverse.

Things to get right:

- `x` is easting and `y` is northing, as `lib.blood` says. Japanese survey documents use X for north.
- Say the sign of the convergence in its doc comment. Here it is positive east of the central meridian, as in the PROJ values below. Kanizu has one function with this sign and one with the opposite.
- At 0.0.23, Blood's `f64` has `sinh`, `cosh`, `tanh` and `log1p`, but no `asinh` or `atanh`. Build those from `log1p` and test them near zero.
- Heights pass through unchanged. The geoid is a separate job.

Then replace the sample in `lib.blood`'s test. It pairs a latitude and longitude near Tokyo Station with `-6197.0, -35432.0`, which is about 215 m from where zone IX puts that point.

## Reference values

Made with PROJ 9.8.1 (EPSG:4326 to the zone) on 2026-12-25. A separate implementation of the series agreed on easting and northing to under 0.001 mm. Eastings and northings are rounded to 0.1 mm.

| Zone | Latitude | Longitude | Easting (m) | Northing (m) | PROJ convergence (°) | Grid scale |
|---|---|---|---|---|---|---|
| 9 | 35.681236 | 139.767125 | -5992.9196 | -35363.2377 | -0.03861769 | 0.999900442 |
| 6 | 34.702485 | 135.495951 | -46175.2301 | -143825.4140 | -0.28696782 | 0.999926271 |
| 12 | 43.068661 | 141.350755 | -73236.4925 | -103071.8787 | -0.61409850 | 0.999965961 |
| 15 | 26.212313 | 127.679153 | 17902.2523 | 23532.0873 | 0.07913185 | 0.999903956 |

## Leave alone

- The other planned packages, the C interface and WebAssembly.
- Old datums, such as Tokyo Datum, and movement of the ground over time.

## Done when

- Every zone's origin gives 0, 0, and the reference values match to 0.1 mm in both directions.
- A property test over points within 2° of each origin returns to its start within 0.1 mm.
- Invalid zones, values that aren't finite and points far outside the zone have a stated, tested result.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
blood bench -k plane
```

## Ask Daniel first if

- A public type in `lib.blood` would have to change.
- The series doesn't reach 0.1 mm.
