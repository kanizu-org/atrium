---
id: A-19
title: atrium turns the floors and rooms of an IFC file into GeoJSON
status: claimed
waits_on: A-14, A-15, A-16, A-17, A-18
agent: Antigravity, 2026-12-26T05:46:43Z
---

# A-19: From IFC to GeoJSON

Good for Antigravity. It joins A-14 to A-18 and should add little of its own.

## Why

Checked at `1bbca96`: the `atrium` package, the building layer on top of `plasma`, is only planned. With A-14 to A-18 done, all the pieces are there and a user still has to put them together. This job gives a GIS user one step from a building model to a layer of rooms on the map, and gives a BIM user a list of floors and rooms with their outlines.

## Do

1. **New package `packages/atrium`**, with `plasma` and `transfuse` as its only dependencies. `compare/step/blood_cabi/package.blood` shows how one package names another.
2. **Floors and rooms**, in `rooms.blood`: from a `StepFile`, the floors in the order of the file, and for each its rooms with names, outline in the project's x and y in metres, and lowest height in metres. A room whose shape is missing or unsupported stays in the list, without an outline and with the reason.
3. **On the map**, in `rooms_geojson.blood`: write them with A-17. The caller chooses the position, and there is no default:
   - **From the file's map conversion**, with a `TransverseMercator` that the caller picks for the grid the file names.
   - **From the caller**, with a `Similarity2D` such as `fit_similarity` gives, and a `TransverseMercator`.
   - **From the site's latitude and longitude**, marked as rough. Put a `TransverseMercator` with scale 1 on that point, take each room point's distance from the site's own origin, and turn it by true north. For an IFC2X3 file the caller also says whether longitude counts east or west as positive.
4. **A small program** in `tools/ifc-to-geojson`, so that people who don't write Blood can use it: a file name in, GeoJSON out, and to the error output the counts and every room that was left without an outline, with the reason. It picks the projection for `EPSG:32601` to `32660` and `32701` to `32760` (UTM on WGS84) with `UtmZone.from_wgs84_epsg`. For other grids it takes the numbers of a transverse Mercator projection. The rough position needs an option that asks for it. Add the folder to `members` in `workspace.blood`. Blood's own site shows programs reading files through `std.sys.Fs`, so start at `blood guide std`. If 0.0.23 can't build such a program, say what is missing and leave it out.
5. **README:** the `atrium` row and the paragraph under the table, with a line on how to run the program.

**What a feature holds**

| | Floor | Room |
|---|---|---|
| `id` | `GlobalId` | `GlobalId` |
| `geometry` | `null` in this job | Polygon, MultiPolygon, or `null` |
| `kind` | `floor` | `room` |
| `name`, `long_name` | as in the file | as in the file |
| `elevation_m` | the storey's elevation, or null | the room's lowest height |
| `floor_id` | | `GlobalId` of its floor, or null |
| `outline` | | `footprint`, `body`, `uncut`, or why there is none |
| `position` | `map_conversion`, `caller` or `rough` | the same |

Things to get right:

- **Never make up a place.** A file without a map conversion, and a caller who gave no position, is an error that lists what the file does have.
- **Check the scale** with A-16's check before using a map conversion. When it doesn't fit the units, stop and say which scale would. A wrong scale can put rooms many kilometres away.
- **Units.** The map conversion works on the file's own unit and gives the map's unit, and `transfuse` wants metres. A grid whose unit isn't the metre must be turned into metres before the inverse.
- **Datums.** `transfuse` never shifts between datums, and GeoJSON wants WGS84. For a grid on another datum, the result is off by the difference between the two: well under a metre for some, around 100 metres for others, such as the British National Grid. Say this in the doc comment and in the program's help, and have the program print the grid's name and datum text.
- **World coordinate system.** If it isn't the plain origin and the position comes from a map conversion, stop with an error of its own. The standard can be read in two ways there.
- **Rooms in rooms, and rooms on a site.** A room's floor is the nearest storey above it in the tree. A room without one is still written, with `floor_id` null.
- **Overlapping polygons.** Several outlines of one room that overlap can't be one valid MultiPolygon. Say so in the doc comment. A-22 joins them.
- The order of features and every digit must be the same on each run.

## Reference values

Worked out on 2026-12-26 with a separate implementation of the Krüger series, which gives the UTM rows in A-6 to 0.1 mm. WGS84, longitude and then latitude, in degrees.

A room of 4 by 3 m in a file in millimetres. Map conversion to `EPSG:32633` with eastings 391000, northings 5817000, x axis (0.8, 0.6) and scale 0.001:

| Corner in the file | Longitude | Latitude |
|---|---:|---:|
| 1000, 2000 | 13.394519726 | 52.492255974 |
| 5000, 2000 | 13.394566054 | 52.492278182 |
| 5000, 5000 | 13.394538767 | 52.492299390 |
| 1000, 5000 | 13.394492440 | 52.492277183 |

A room of 30 by 30 feet in a file in feet. Map conversion to `EPSG:32756` with eastings 333000, northings 6253000, no x axis and scale 0.3048:

| Corner in the file | Longitude | Latitude |
|---|---:|---:|
| 10, 20 | 151.194933017 | -33.850034760 |
| 40, 20 | 151.195031811 | -33.850036207 |
| 40, 50 | 151.195033545 | -33.849953777 |
| 10, 50 | 151.194934751 | -33.849952330 |

A room of 30 by 20 feet in a file in feet with a rough position only: latitude (39,44,21,120000), longitude (-104,-59,-25,-500000), true north (0.5, 0.8660254037844386), and the site's placement at the origin:

| Corner in the file | Longitude | Latitude |
|---|---:|---:|
| 0, 0 | -104.990416667 | 39.739200000 |
| 30, 0 | -104.990324283 | 39.739241178 |
| 30, 20 | -104.990359841 | 39.739288727 |
| 0, 20 | -104.990452225 | 39.739247548 |

## Leave alone

- **Outlines for floors.** That is A-22, once A-20 can join shapes.
- Rooms whose shape is a mesh. They are listed with the reason until A-22 adds them.
- Walls, doors, stairs, networks, IMDF, and floor names in any language's own system.
- The public names of A-14 to A-18, unless something is wrong. Then say so in the PR.
- `compare/`. This job isn't scored.

## Done when

- The three reference rooms match to 0.000000002° (about 0.2 mm) before rounding, through the whole chain from file text to GeoJSON.
- One made-up building in each of IFC2X3, IFC4 and IFC4X3, of different kinds, goes through the program. At least one has two floors, a room in a room, and a room with an unsupported shape.
- The output opens in Python's `json`, and every polygon is valid in Shapely. Shapely may be installed in the agent's own cloud workspace for this check, and never becomes part of the repository.
- Each way of stopping above has a test.
- A made-up file with 10,000 rooms is done in a time you state in the PR.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- The program would need a dependency, or anything beyond reading one file and writing one.
- A property name in the table should follow a standard instead, such as IMDF or IndoorGML.
