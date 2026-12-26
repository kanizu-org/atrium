---
id: A-43
title: transfuse converts grids that keep areas true
status: claimed
waits_on:
agent: Claude Code, 2026-12-26T10:43Z
---

# A-43: Equal-area grids

New files only, so it can run beside every other job.

## Why

Checked at `8d05120`: the projections in `transfuse` keep angles, not areas. For statistics, land cover, forests, sea ice or a fair comparison of regions, the area has to be right. The EU's grid for statistics, the national maps of the US and Australia, and the polar grids of ice research use two projections that Atrium lacks.

## Do

Two new files, each with its tests, in the form of `lcc.blood`: a checked value with forward, inverse, factors, and both batches, in degrees and metres and with the names that EPSG uses.

1. **`laea.blood`**, Lambert azimuthal equal area (EPSG method 9820): ellipsoid, latitude and longitude of the origin, false easting and northing. All three cases: a pole, the equator, and anywhere between.
2. **`albers.blood`**, Albers equal area (EPSG method 9822): ellipsoid, latitude and longitude of the false origin, two standard parallels, easting and northing at the false origin.

Things to get right:

- Both work with the authalic latitude, the one of a sphere with the same area. The formula has a term that loses digits near the equator and for a nearly round ellipsoid. Use a form that doesn't.
- For the point opposite the origin, LAEA has no answer. That is an error.
- At the origin itself, and at the pole, formulas divide 0 by 0.
- Albers with parallels in the southern hemisphere has a negative constant. With one parallel, or two that are the same, it still works. With two at the same distance on both sides of the equator it doesn't, and that is an error.
- The inverse of a point off the map is an error, not NaN.
- The map isn't conformal, so there are two scales, along the meridian and along the parallel. Their product is 1 for Albers. For LAEA away from the origin the two directions aren't at right angles on the map, so only the area scale is 1.

## Reference values

Made with PROJ 9.8.1 on 2026-12-26, each from its own geographic system, so there is no datum shift. Metres and degrees.

| Grid | EPSG | Latitude | Longitude | Easting | Northing | Scale along the parallel | Along the meridian | Convergence |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| ETRS89 / LAEA Europe | 3035 | 48.8566 | 2.3522 | 3760771.8648 | 2889484.8019 | 0.999521988 | 1.000480795 | -5.82543681 |
| ETRS89 / LAEA Europe | 3035 | 37.98 | 23.73 | 5528703.9827 | 1764368.6100 | 1.005308753 | 0.994896623 | 9.23747470 |
| WGS 84 / EASE-Grid 2.0 South | 6932 | -77.85 | 166.67 | 312255.0815 | -1317849.4462 | 1.005646932 | 0.994384776 | |
| WGS 84 / EASE-Grid 2.0 North | 6931 | 78.22 | 15.65 | 354263.6483 | -1264568.2051 | 1.005306775 | 0.994721238 | 15.65000000 |
| NAD83 / Conus Albers | 5070 | 38.9 | -77.03 | 1619096.3414 | 1925838.0437 | 0.990450636 | 1.009641433 | 11.43706553 |
| NAD83 / Conus Albers | 5070 | 47.6 | -122.33 | -1968025.5403 | 3008409.0761 | 1.006770243 | 0.993275285 | -15.87442991 |
| GDA94 / Australian Albers | 3577 | -33.85 | 151.2 | 1760449.3357 | -3826548.0427 | 0.994481495 | 1.005549128 | -8.61079675 |
| GDA94 / Australian Albers | 3577 | -12.46 | 130.84 | -128368.2194 | -1314806.1986 | 1.017930166 | 0.982385662 | 0.52023564 |

| Grid | Ellipsoid | Origin | Parallels | False easting | False northing |
|---|---|---|---|---:|---:|
| LAEA Europe | GRS80 | 52, 10 | | 4321000 | 3210000 |
| EASE-Grid 2.0 North, South | WGS84 | 90, 0 and -90, 0 | | 0 | 0 |
| Conus Albers | GRS80 | 23, -96 | 29.5 and 45.5 | 0 | 0 |
| Australian Albers | GRS80 | 0, 132 | -18 and -36 | 0 | 0 |

## Leave alone

- The files of the other projections, and options for them in `ifc-to-geojson`.
- Datum shifts.

## Done when

- The reference values match to 0.1 mm in both directions, and the factors to the digits shown.
- 100,000 random places on each of 20 random grids of both kinds agree with PROJ to 0.1 mm, and come back to where they started. For LAEA, stay 5° away from the point opposite the origin, and say how the error grows beyond.
- The area of a cell of 1° by 1° on the map is its area on the ellipsoid, to 1 part in 10⁶. `pyproj.Geod` gives that one.
- Bad ellipsoids, parallels and origins have a stated, tested error.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- Nothing here should need it.
