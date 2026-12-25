---
id: A-6
title: transfuse converts any transverse Mercator grid, with Japan's zones as a preset
status: claimed
waits_on:
agent: Antigravity, 2026-12-25T13:46:01Z
---

# A-6: Convert to any transverse Mercator grid

Good for Antigravity.

## Why

Checked at `b7f1f5f`: `packages/transfuse/plane.blood` works only for Japan. The GRS80 ellipsoid and the 0.9999 scale are constants, the 19 origins are a fixed table, and there is no false easting or northing.

The series itself is general. UTM, the British National Grid, many US state plane zones and Germany's Gauss-Krüger zones use the same formula with other numbers. Opening it up makes the conversion useful to people outside Japan, and changes nothing for those who use the plane zones now.

## Do

Work in `packages/transfuse`.

1. **General projection** in new files `tmerc.blood` and `tmerc_tests.blood`. A checked `TransverseMercator` value takes an ellipsoid (semi-major axis and inverse flattening), latitude and longitude of origin, scale factor, false easting and false northing, all in degrees and metres. It has the same operations as `PlaneZone`: forward, inverse, factors, and both batches.
2. **Ellipsoids** as named values: GRS80, WGS84, Airy 1830 and Bessel 1841. A caller can also give their own.
3. **UTM** in its own file, `utm.blood`: a checked zone 1 to 60, a hemisphere and an ellipsoid. The caller picks the zone.
4. **Japan's zones** stay in `plane.blood` as a preset over the general projection. Keep its public names, and results that pass the tests there now.
5. In `lib.blood`, say in `GeoCoord`'s doc comment that the datum is whatever the caller's data uses, and that these conversions never shift between datums.

Things to get right:

- The series coefficients depend on the ellipsoid. Work them out once, when the projection is made, not for every point.
- Take the false easting and northing off before the range checks in the inverse.
- The convergence is positive east of the central meridian only in the northern hemisphere. South of the equator the sign turns, as the UTM 56S row below shows. Say so in the doc comments, `plane.blood`'s included.
- `compare/plane/blood_cabi` matches the variants of `PlaneError` by name, so a new variant there needs a line in that file.

## Reference values

Made with PROJ 9.8.1 on 2026-12-25, from each grid's own geographic system, so there is no datum shift. A separate implementation of the fifth-order series agreed on easting and northing to under 0.0001 mm in all of them. Eastings and northings are rounded to 0.1 mm.

| Grid | EPSG | Latitude | Longitude | Easting (m) | Northing (m) | PROJ convergence (°) | Grid scale |
|---|---|---|---|---|---|---|---|
| WGS 84 / UTM 33N | 32633 | 52.5 | 13.4 | 391390.7313 | 5817855.2408 | -1.26948854 | 0.999744793 |
| WGS 84 / UTM 56S | 32756 | -33.85 | 151.2 | 333471.8149 | 6253018.1693 | 1.00286778 | 0.999941874 |
| WGS 84 / UTM 19S | 32719 | -33.45 | -70.65 | 346642.6950 | 6297606.8325 | 0.90967251 | 0.999889957 |
| British National Grid | 27700 | 51.5 | -0.1 | 531866.1304 | 179660.9048 | 1.48716838 | 0.999814805 |
| NAD83 / New York East | 32115 | 42.65 | -73.75 | 211495.6901 | 424067.2674 | 0.50815443 | 0.999946512 |
| DHDN / Gauss-Krüger zone 3 | 31467 | 48.8 | 9.2 | 3514691.0718 | 5406852.9759 | 0.15048325 | 1.000002651 |

The last three are test cases, not presets. Their numbers:

| Grid | Ellipsoid | Origin latitude | Origin longitude | Scale | False easting | False northing |
|---|---|---|---|---|---|---|
| British National Grid | Airy 1830 (6377563.396, 299.3249646) | 49 | -2 | 0.9996012717 | 400000 | -100000 |
| NAD83 / New York East | GRS80 | 38°50′ | -74.5 | 0.9999 | 150000 | 0 |
| DHDN / Gauss-Krüger zone 3 | Bessel 1841 (6377397.155, 299.1528128) | 0 | 9 | 1 | 3500000 | 0 |

## Leave alone

- Shifts between datums, and looking up a grid by EPSG code beyond UTM and Japan's zones.
- Other projections, such as Lambert conformal conic. Grids in feet.
- The comparison's numbers in `compare/plane/README.md`.

## Done when

- The reference values match to 0.1 mm in both directions, and the factors to the digits shown.
- Every existing test in `plane_tests.blood` passes without a change to its expected values.
- A property test over the named ellipsoids, random origins in both hemispheres and points within 3° of the central meridian, returns to its start within 0.1 mm.
- Invalid ellipsoids, scales and UTM zones have a stated, tested error.
- `blood bench -k plane` before and after is in the PR.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
blood bench -k plane
```

## Ask Daniel first if

- A public name in `plane.blood` or a field in `lib.blood` would have to change.
- The plane zones get more than 10% slower.
