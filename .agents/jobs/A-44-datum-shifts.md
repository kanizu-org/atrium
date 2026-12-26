---
id: A-44
title: transfuse shifts between datums
status: claimed
waits_on:
agent: Claude Code, 2026-12-26T10:43Z
---

# A-44: Shift between datums

New files only, so it can run beside every other job. Using it in `ifc-to-geojson` is a job for later.

## Why

Checked at `8d05120`: `transfuse` never changes the datum. Its help says so, and names around 100 m for the British National Grid. GeoJSON and nearly all web maps expect WGS84, so anything on an older national datum lands down the street. Published numbers bring that to a few metres for a whole country, which is enough for a map.

## Do

Work in new files `packages/transfuse/datum.blood` and `datum_tests.blood`.

1. **To the earth's centre and back.** Latitude, longitude and ellipsoidal height to X, Y, Z (EPSG method 9602), for any `Ellipsoid`.
2. **The shift itself**, as a checked `DatumShift` value, made in one of three ways:
   - three translations (EPSG method 9603),
   - seven parameters as a **position vector** transformation (9606),
   - seven parameters as a **coordinate frame** rotation (9607).

   Translations are in metres, rotations in arc-seconds and the scale in parts per million.
3. **From place to place.** With the two ellipsoids and a `DatumShift`, turn a place on one datum into the place on the other. There, back, and in batches.
4. **Presets** in a file of their own, `datum_presets.blood`, for the four shifts below, each named after its EPSG number, with the area that it is meant for and its stated accuracy.

Things to get right:

- **The two ways with seven parameters differ only in the sign of the rotations**, and mixing them up is the classic mistake. So there is no constructor that takes seven numbers without saying which.
- EPSG's formula takes the rotations as small and leaves out their products. Do the same.
- For the way back, solve the three equations exactly instead of turning the signs around. A place comes back to where it was. PROJ turns the signs, and is up to a few hundredths of a millimetre off with the British shift.
- Without a height, the place is taken to lie on the first ellipsoid, and the height that comes out means nothing. Say so, and give the caller a way to ask for latitude and longitude only.
- The way back from X, Y, Z has to be good at the poles, at the equator, far below the ground, and 10,000 km up. At the earth's centre it is an error.
- The numbers have an accuracy, and the result can't be better. The type carries it, if it is known.

## Reference values

Made with PROJ 9.8.1, with the numbers and the way of EPSG's entry.

| Shift | EPSG | From: latitude, longitude, height | To: latitude, longitude, height |
|---|---|---|---|
| OSGB36 to WGS84 | 1314 | 51.5, -0.12, 50 | 51.5005112966, -0.1216068716, 96.1056 |
| OSGB36 to WGS84 | 1314 | 57.15, -2.1, 0 | 57.1498146458, -2.1016224004, 51.0249 |
| GDA94 to GDA2020 | 8048 | -33.85, 151.2, 30 | -33.8499873159, 151.2000054337, 29.9050 |
| GDA94 to GDA2020 | 8048 | -31.95, 115.86, 0 | -31.9499866068, 115.8600107054, -0.0781 |
| Tokyo to JGD2000 | 15483 | 35.68, 139.77, 0 | 35.6832390968, 139.7667658317, 36.6124 |
| Tokyo to JGD2000 | 15483 | 43.06, 141.35, 0 | 43.0624223433, 141.3462585801, 70.7942 |
| NAD27 to WGS84 | 1173 | 40.7, -74, 0 | 40.7000003962, -73.9995691668, -35.0773 |
| NAD27 to WGS84 | 1173 | 34.05, -118.25, 0 | 34.0500194134, -118.2508965449, -20.1094 |

| EPSG | Way | X, Y, Z (m) | Rotations (″) | Scale (ppm) | From and to ellipsoid |
|---|---|---|---|---:|---|
| 1314 | position vector | 446.448, -125.157, 542.06 | 0.15, 0.247, 0.842 | -20.489 | Airy 1830, WGS84 |
| 8048 | coordinate frame | 0.06155, -0.01087, -0.04019 | -0.0394924, -0.0327221, -0.0328979 | -0.009994 | GRS80, GRS80 |
| 15483 | translations | -146.414, 507.337, 680.507 | | | Bessel 1841, GRS80 |
| 1173 | translations | -8, 160, 176 | | | Clarke 1866 (6378206.4, 294.9786982138982), WGS84 |

On WGS84, 51.5, -0.12, 50 m is X 3978670.9302, Y -8332.9211, Z 4968401.5877. And -33.85, 151.2, 8848 m is X -4653094.2323, Y 2558060.2013, Z -3537569.2633.

## Leave alone

- Shifts from grids of numbers (NTv2, NADCON), which are more exact and need large files. Shifts that change with time.
- Heights above the sea.
- `lib.blood`, `ifc-to-geojson`, and its help.

## Done when

- The reference values match to 0.1 mm on the ground, and heights to 0.1 mm.
- 100,000 random places and random shifts of realistic size agree with PROJ to 0.1 mm, and come back to 0.001 mm.
- A test shows that the same seven numbers taken the other way give the other result.
- Every error is stated and tested.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- A preset's numbers here don't match the ones that pyproj has for its EPSG entry.
