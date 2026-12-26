---
id: A-36
title: Take the map grid from the text that GIS programs write
status: claimed
waits_on:
agent: Claude Code, 2026-12-26T10:43Z
---

# A-36: Read a coordinate system from its text

New files in `plasma` are its own. It also changes `packages/atrium/rooms_geojson.blood` and `tools/ifc-to-geojson/main.blood`, as A-33, A-37, A-39 and A-40 do. Run one of these five at a time.

## Why

Checked at `8d05120`: for a grid that isn't WGS84 UTM, the user of `ifc-to-geojson` has to look up seven or eight numbers and type them after `--tmerc`, `--lcc1` or `--lcc2`, in metres even if the grid is in feet. One wrong digit puts the building somewhere else. Every GIS program and every `.prj` file has the same numbers in a standard text, WKT for coordinate systems.

## Do

1. **Read the text** in new files `packages/plasma/crs_wkt.blood` and `crs_wkt_tests.blood`. It gives the names of the system and its datum, the ellipsoid, the prime meridian, the projection method with its parameters in degrees and metres, metres for each unit of the grid, the order and direction of the axes, and the EPSG code if there is one. It reads three forms:
   - **WKT2** (ISO 19162), as `PROJCRS[...]`,
   - **WKT1** as GDAL writes it,
   - **WKT1 as Esri writes it**, which is what `.prj` files hold.
2. **Make the grid.** Turn the methods that `transfuse` has into a `TransverseMercator` or `LambertConformalConic`. This goes into `atrium`, since `plasma` doesn't depend on `transfuse`.
3. **In the program**, `--crs <FILE>` takes the grid from a file with such a text. It goes with the file's own map conversion or with `--similarity`, like the options that are there. Stderr says which grid and datum it took.

| Method | WKT2, with EPSG's number | WKT1 of GDAL | WKT1 of Esri |
|---|---|---|---|
| Transverse Mercator | `Transverse Mercator`, 9807 | `Transverse_Mercator` | `Transverse_Mercator` |
| Lambert, one parallel | `Lambert Conic Conformal (1SP)`, 9801 | `Lambert_Conformal_Conic_1SP` | `Lambert_Conformal_Conic` with one parallel, or with two that are the same |
| Lambert, two parallels | `Lambert Conic Conformal (2SP)`, 9802 | `Lambert_Conformal_Conic_2SP` | `Lambert_Conformal_Conic` |

Things to get right:

- **Units.** In WKT1, the projection's lengths are in the grid's unit and its angles in the unit of the geographic part, which can be grads. In WKT2 each parameter can have its own unit. The value for the US survey foot is cut to 15 digits (`0.304800609601219`), so false eastings in feet come out a few nanometres off. That is fine.
- **Rounded parallels.** `40.9666666666667` stands for 40°58′. Use the number as it is and test to 0.1 mm.
- **The prime meridian** isn't always Greenwich. The central meridian counts from it, in the unit of the geographic part. EPSG 27572 (Paris, grads) tests both.
- WKT2 also names methods and parameters in other ways, and gives EPSG numbers in `ID[...]`. The numbers count more than the names. Names are compared without regard to case, blanks, underscores and hyphens.
- Axes can be northing first, or point south or west. If they aren't easting and northing, the grid still works from its parameters, but say so.
- A compound system (`COMPD_CS`, `COMPOUNDCRS`) has a horizontal part. Use it.
- A `BOUNDCRS` or `TOWGS84` holds a datum shift. Keep its numbers in the result, and don't apply them.
- Any other method is an "unsupported" error with its name. A geographic system without a projection is an error of its own.
- Texts can have quotes doubled inside strings, brackets of both kinds, and line ends anywhere. The input is not trusted.
- If the IFC file names an EPSG code and the text another, warn and go on.

## Leave alone

- PROJJSON, PROJ strings, and looking up a grid by its EPSG code.
- Datum shifts (A-44) and new projections (A-42, A-43).
- `--epsg`, `--tmerc`, `--lcc1` and `--lcc2`.

## Done when

- Tests by hand cover each form and method, grads, feet, a prime meridian, a compound system, and each error.
- For every projected system that pyproj lists with one of the three methods (`pyproj.database.query_crs_info`), all three texts that `CRS.to_wkt` writes give a grid that puts ten points in its area of use where PROJ puts them, to 0.1 mm. List the ones that don't, with the reason. The texts don't go into the repository.
- A made-up IFC file on Lambert-93, on Pennsylvania South in US survey feet and on British National Grid lands at the same place with `--crs` as with the numbers typed in.
- `blood test --fuzz` finds no trap in 60 seconds.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- More than 1 in 100 of those systems can't be read for a reason other than its method.
