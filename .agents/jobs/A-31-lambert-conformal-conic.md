---
id: A-31
title: transfuse converts Lambert conformal conic grids
status: claimed
waits_on:
agent: Claude (2026-12-26T07:35Z)
---

# A-31: Convert Lambert conformal conic grids

Good for Antigravity. It has the same form as A-6 and touches none of its code.

## Why

Checked at `a8560a4`: `transfuse` knows transverse Mercator grids only. About half of the US state plane zones, France's Lambert-93, Belgium, much of Canada and the national grids of many other countries are Lambert conformal conic. Revit writes such a grid into an IFC file when that is what the project uses, and `ifc-to-geojson` then has to stop: it can't put the building on the map from its own map conversion.

## Do

1. **The projection** in new files `packages/transfuse/lcc.blood` and `lcc_tests.blood`. A checked `LambertConformalConic` value, made in one of two ways, with the names that EPSG uses:
   - **Two standard parallels** (EPSG method 9802): ellipsoid, latitude and longitude of the false origin, first and second standard parallel, easting and northing at the false origin.
   - **One standard parallel** (EPSG method 9801): ellipsoid, latitude and longitude of the natural origin, scale factor, false easting and northing.

   All in degrees and metres. It has the same operations as `TransverseMercator`: forward, inverse, factors, and both batches.
2. **In the program**, two options beside `--tmerc`: `--lcc2 <A,INV_F,LATF,LONF,LAT1,LAT2,EF,NF>` and `--lcc1 <A,INV_F,LAT0,LON0,K0,FE,FN>`, in metres and degrees. `PositionSource` in `packages/atrium/rooms_geojson.blood` takes a `TransverseMercator` today. Find the smallest change that lets it take either, and say in the PR what it does to callers.
3. **README:** the `transfuse` row and the paragraph under the table.

Things to get right:

- The two parallels may come in either order, and may be the same one. Then the cone is that of one parallel, and the usual formula for it divides 0 by 0.
- Parallels on both sides of the equator at the same distance make no cone. That is an error.
- In the southern hemisphere the cone opens the other way and its constant is negative. The third grid below tests it.
- The inverse finds the latitude by repeating a step. Give it a fixed limit, and an error if it hasn't settled.
- The pole that the cone points to is a point on the map, the other one isn't.
- A grid in feet has its false easting in feet. Say in the help that the options are in metres, and which foot matters: 1,968,500 US survey feet are 600,000 m, and the same number of international feet are 1.2 m less.

## Reference values

Made with PROJ 9.8.1 on 2026-12-26, from each grid's own geographic system, so there is no datum shift. A separate implementation of the EPSG formulas agreed to 0.0001 of the grid's unit in all of them.

| Grid | EPSG | Latitude | Longitude | Easting | Northing | Unit | Convergence (°) | Grid scale |
|---|---|---:|---:|---:|---:|---|---:|---:|
| NAD83 / Pennsylvania South | 2272 | 39.95 | -75.17 | 2691742.7504 | 235208.8416 | US survey foot | 1.67388633 | 0.999997436 |
| NAD83 / Pennsylvania South | 2272 | 40.45 | -80 | 1342383.7365 | 414764.2289 | US survey foot | -1.45978459 | 0.999959500 |
| RGF93 / Lambert-93 | 2154 | 48.8566 | 2.3522 | 652469.0227 | 6862035.2594 | metre | -0.47004871 | 0.999892586 |
| RGF93 / Lambert-93 | 2154 | 43.3 | 5.37 | 892394.7774 | 6247424.6458 | metre | 1.71969040 | 1.000595002 |
| GDA94 / Geoscience Australia Lambert | 3112 | -33.85 | 151.2 | 1578430.9698 | -3920757.9058 | metre | -7.84178881 | 0.994700185 |
| GDA94 / Geoscience Australia Lambert | 3112 | -25 | 120 | -1394041.0190 | -2919587.5425 | metre | 6.38285135 | 0.988415322 |
| JAD69 / Jamaica National Grid | 24200 | 18 | -76.8 | 271181.2981 | 150011.4238 | metre | 0.06180340 | 1.000000000 |
| JAD69 / Jamaica National Grid | 24200 | 18.45 | -77.9 | 154926.2694 | 200035.9538 | metre | -0.27811529 | 1.000030681 |

Their numbers. The last grid has one parallel, with scale 1:

| Grid | Ellipsoid | Origin latitude | Origin longitude | Parallels | False easting | False northing |
|---|---|---:|---:|---|---:|---:|
| Pennsylvania South | GRS80 | 39°20′ | -77.75 | 40°58′ and 39°56′ | 1968500 ft | 0 |
| Lambert-93 | GRS80 | 46.5 | 3 | 49 and 44 | 700000 | 6600000 |
| Geoscience Australia Lambert | GRS80 | 0 | 134 | -18 and -36 | 0 | 0 |
| Jamaica National Grid | Clarke 1866 (6378206.4, 294.9786982138982) | 18 | -77 | 18 | 250000 | 150000 |

## Leave alone

- Shifts between datums, and looking up a grid by its EPSG code.
- Web Mercator (EPSG:3857) and other projections.
- `tmerc.blood`, `utm.blood` and `plane.blood`.

## Done when

- The reference values match to 0.1 mm in both directions, and the factors to the digits shown.
- A property test over the named ellipsoids, random parallels in both hemispheres and points within 10° of the origin returns to its start within 0.1 mm.
- Bad ellipsoids, parallels and scales have a stated, tested error.
- A made-up IFC file with a map conversion to Lambert-93, and one to Pennsylvania South with its map unit in US survey feet, go through the program and land where PROJ puts them, to 0.1 mm.
- A-19's reference rooms still match.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- `PositionSource` can't take both projections without breaking callers.
