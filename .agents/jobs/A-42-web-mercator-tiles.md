---
id: A-42
title: transfuse knows Web Mercator and its map tiles
status: claimed
waits_on:
agent: Claude Code, 2026-12-26T10:43Z
---

# A-42: Web Mercator and map tiles

New files only, so it can run beside every other job.

## Why

Checked at `8d05120`: `transfuse` has no Web Mercator (EPSG:3857). Nearly every map on the web is drawn in it, and map tiles are addressed in it. Without it, results of Atrium can't be laid over such a map.

## Do

Work in new files `packages/transfuse/web_mercator.blood` and `web_mercator_tests.blood`.

1. **The projection**, forward and inverse, single and in batches, with the names that `TransverseMercator` uses. It takes WGS84 degrees and gives metres. Add the grid scale and the area scale at a place.
2. **Tiles.** Which tile of zoom 0 to 30 holds a place, in the numbering that OpenStreetMap, Google and most others use (from the north-west), with the position inside the tile. The bounds of a tile, in metres and in degrees. Which tiles cover a box of longitude and latitude. The number counted from the south, as TMS has it.
3. **Metres on the ground** for one pixel, at a latitude and zoom, for tiles of 256 or 512 pixels.

Things to get right:

- **It is a sphere on purpose.** EPSG method 1024 puts WGS84 latitudes on a sphere with the radius 6,378,137 m. So the map isn't conformal, and its scale differs a little to the north and to the east. Say which one you give. PROJ gives the one of the sphere.
- The map ends at 85.0511287798066° north and south, where it is a square. A place beyond it is an error for tiles. The projection itself goes on to just short of the pole.
- Longitude 180 belongs to the last tile and not to one behind it. The same goes for the southern edge. A place on a line between two tiles belongs to the one to the east and south.
- A box can cross the antimeridian: its west is then greater than its east. That gives two runs of columns.
- A box at a high zoom has too many tiles for a list. Give the range, and the count as a `u64`.

## Reference values

Made with PROJ 9.8.1. The grid scale is the sphere's.

| Latitude | Longitude | Easting | Northing | Grid scale |
|---:|---:|---:|---:|---:|
| 48.8566 | 2.3522 | 261845.7062 | 6250564.3495 | 1.519881892 |
| -33.85 | 151.2 | 16831507.0079 | -4008678.4305 | 1.204095814 |
| 35.6812 | 139.7671 | 15558802.4017 | 4256843.1865 | 1.231110221 |
| 85.0511287798066 | 180 | 20037508.3428 | 20037508.3428 | 11.591953276 |

| Latitude | Longitude | Zoom | Column | Row | Pixel in a tile of 256, from the north-west |
|---:|---:|---:|---:|---:|---|
| 48.8566 | 2.3522 | 14 | 8299 | 5636 | 13.1163, 143.7071 |
| -33.85 | 151.2 | 10 | 942 | 614 | 20.4800, 110.0976 |
| 35.6812 | 139.7671 | 18 | 232847 | 103226 | 75.8488, 147.0160 |

One pixel at zoom 0 and the equator, in a tile of 256, is 156543.03392804097 m.

## Leave alone

- `tmerc.blood`, `lcc.blood`, `lib.blood`, and Mercator on the ellipsoid.
- Drawing tiles, and other tile grids.

## Done when

- The reference values match, metres to 0.1 mm in both directions.
- A million random places agree with PROJ to 0.1 mm, and with their tile's bounds at every zoom.
- Tests cover the edges: both poles, 0, 180 and -180, the lines between tiles, a box across the antimeridian, and a box of a single point.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- Nothing here should need it.
