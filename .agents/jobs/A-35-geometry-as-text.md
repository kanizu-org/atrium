---
id: A-35
title: plasma reads and writes geometry as text (WKT)
status: claimed
waits_on:
agent: Claude Code, 2026-12-26T10:43Z
---

# A-35: Read and write WKT geometry

New files only, so it can run beside every other job. It is the smallest of them, and a good one to try first.

## Why

Checked at `8d05120`: `plasma` reads and writes geometry as bytes (WKB) and not as text (WKT). The text form is what people paste from PostGIS, QGIS or a CSV file, and what they read when they look for a mistake.

## Do

Work in new files `packages/plasma/wkt.blood` and `wkt_tests.blood`, on the `WkbGeometry` type of `wkb.blood`.

1. **`read_wkt`** takes a text and gives a `WkbGeometry`. It reads the OGC form (`POINT ZM (1 2 3 4)`) and PostGIS's extended one (`SRID=4326;POINT(1 2 3)`, `POINTM(1 2 3)`).
2. **`write_wkt`** takes a `WkbGeometry` and options: the flavour, OGC or PostGIS, and either the shortest text that reads back as the same number or a fixed number of decimals.

Things to get right:

- Names in any case, and blanks, tabs and line ends between all parts.
- `EMPTY` at every level: `POINT EMPTY`, `MULTIPOLYGON (EMPTY, ((0 0, 1 0, 1 1, 0 0)))`.
- Both forms of multipoint: `MULTIPOINT (1 2, 3 4)` and `MULTIPOINT ((1 2), (3 4))`. Write the second.
- Without `Z` or `M`, three numbers are x, y, z and four are x, y, z, m, as PostGIS has it. All coordinates and members have to agree.
- Rings that don't close, or have fewer than four corners, are read as they are. `wkb.blood` doesn't check them either.
- An SRID that the OGC flavour can't write is an error, as in `write_wkb`.
- Numbers such as `1e-7`, `.5`, `-0` and `+3` are fine. NaN and infinity aren't, in either direction, but for `POINT EMPTY`.
- Curves, triangles and surfaces (`CIRCULARSTRING`, `TIN` and so on) are "unsupported" errors that name the type.
- Every error gives the position of the byte. Collections nest at most `WKB_MAX_DEPTH` deep. The input is not trusted.

## Leave alone

- `wkb.blood` and `README.md`.
- WKT for coordinate systems. That is a different format with the same name (A-36).

## Done when

- Tests by hand cover all seven types with every set of dimensions, each empty form, both flavours, and each error with its position.
- For 10,000 made-up geometries, text to `WkbGeometry` to text gives the same text, and Shapely reads the text as the same geometry, bit for bit, wherever it supports the dimensions.
- Text written by Shapely (`to_wkt` with `rounding_precision=-1`) reads as the same geometry as its WKB.
- `blood test --fuzz` finds no trap in 60 seconds.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- `WkbGeometry` would have to change.
