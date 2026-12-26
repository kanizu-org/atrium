---
id: A-16
title: plasma reads where an IFC file says it stands on the map
status: claimed
waits_on:
agent: Antigravity, 2026-12-26T04:16:20Z
---

# A-16: Read an IFC file's place on the map

Good for Antigravity. A-14 to A-17 and A-20 can all run at once.

## Why

Checked at `1bbca96`: nothing in Atrium can tell where on Earth an IFC model belongs. That is the most common question when BIM meets GIS, and files answer it in different ways or not at all:

- **A map conversion** (from IFC4): an exact move, turn and scale into a named map grid.
- **A latitude and longitude on the site** (every version): one point, often only roughly right. Many programs fill it with the city.
- **Nothing**, or only a direction for true north.

A user needs to know which of these a file has, and how far to trust it.

## Do

Work in new files `packages/plasma/ifc_map.blood` and `ifc_map_tests.blood`. Everything reads a `StepFile`.

1. **Map conversion.** Read `IFCMAPCONVERSION` and `IFCMAPCONVERSIONSCALED` with their target grid: its name as written, the EPSG code when the name is exactly `EPSG:` and digits, the datum and zone texts, and the record number of its map unit if it has one.
2. **Apply it.** A point in the file's unit goes in, and a point in the map's unit comes out: scale, then the three factors if there are any, then turn, then move.
3. **Site position.** For every `IFCSITE` with one: the latitude and longitude in decimal degrees on WGS84, the elevation, and the record numbers of the site and its placement. The standard ties the position to the origin of the site's own placement.
4. **True north** of the 3D model context as a direction in the file's x and y, and whether the file gave it or it is the default (0,1).
5. **World coordinate system** of that context: whether it is the plain origin with plain axes.

Positions of the attributes, counted from 1:

| Record | Positions |
|---|---|
| `IFCMAPCONVERSION` | 1 SourceCRS, 2 TargetCRS, 3 Eastings, 4 Northings, 5 OrthogonalHeight, 6 XAxisAbscissa, 7 XAxisOrdinate, 8 Scale |
| `IFCMAPCONVERSIONSCALED` | the same, then 9 FactorX, 10 FactorY, 11 FactorZ |
| `IFCPROJECTEDCRS` | 1 Name, 2 Description, 3 GeodeticDatum, 4 VerticalDatum, 5 MapProjection, 6 MapZone, 7 MapUnit |
| `IFCGEOMETRICREPRESENTATIONCONTEXT` | 1 ContextIdentifier, 2 ContextType, 3 CoordinateSpaceDimension, 4 Precision, 5 WorldCoordinateSystem, 6 TrueNorth |
| `IFCSITE` | 6 ObjectPlacement, 10 RefLatitude, 11 RefLongitude, 12 RefElevation |

Things to get right:

- **Scale is where files go wrong.** It turns the project's unit into the map's, and is 1 when left out. A file in millimetres with a map in metres must say 0.001, and some don't. Follow the file, but give the caller a check that takes both units in metres and says whether the scale fits them to within 1%. A true scale is rarely exact, because grids stretch distances a little.
- **Eastings, northings and height are in the map's unit.** When the grid names no unit, that is the project's.
- **The turn** is counter-clockwise from the map's east to the file's x axis. `XAxisAbscissa` and `XAxisOrdinate` need not have length 1. Both left out means no turn. Only one, or two zeros, is an error.
- **Angles come in parts**: degrees, minutes, seconds and maybe millionths of a second. All parts of a negative angle are negative. `(-33,-51,0)` is 33.85 degrees south.
- **The sign of longitude changed.** The published text of IFC2X3 counts west as positive, and IFC4 and later count east as positive. Many programs write IFC2X3 files the later way. So give the number with the sign that the file has, say this in the doc comment, and don't turn it round. A-19 lets the caller decide.
- **A map conversion beats true north** when a file has both and they disagree.
- **Several conversions** that differ, or a target that isn't a projected grid, are errors of their own.
- Accept a whole number where the standard wants a real.

## Leave alone

- Turning an EPSG code into a projection, datums, and latitude and longitude from a grid. Those are in `transfuse`, and A-19 joins the two.
- `IFCRIGIDOPERATION` and grids given as well-known text (IFC4X3): an error of their own. Property sets such as `ePSet_MapConversion`, which some IFC2X3 files use.
- Choosing which position to trust. Report all that the file has.
- `step.blood`, `lib.blood` and `README.md`. Private helpers may repeat what A-14 and A-15 have. Start their names with `ifc_map_`, so that the jobs can't clash.
- A comparison against Rust. This job isn't scored.

## Reference values

Worked out on 2026-12-26 from the formula in the IFC4.3 documentation. Map metres, rounded to 0.1 mm.

| File unit, Scale | X axis | Eastings, northings | Point in the file | Map point |
|---|---|---|---|---|
| mm, 0.001 | (0.8, 0.6) | 391000, 5817000 | (1000, 2000) | 390999.6, 5817002.2 |
| mm, 0.001 | (0.8, 0.6) | 391000, 5817000 | (5000, 5000) | 391001.0, 5817007.0 |
| foot, 0.3048 | left out | 333000, 6253000 | (10, 20) | 333003.048, 6253006.096 |
| foot, 0.3048 | left out | 333000, 6253000 | (40, 50) | 333012.192, 6253015.24 |

## Done when

- The reference values match, and a conversion with three factors has a test of its own.
- Files in IFC2X3, IFC4 and IFC4X3 have tests, with places north and south of the equator and east and west of Greenwich.
- A file with nothing gives a clear "nothing", not an error.
- The scale check passes for 0.001 and 0.0009996 with millimetres and metres, and fails for 1.
- Every other error above has a test, and no damaged file traps.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- You find real programs that write map conversions in a way these rules would misread.
