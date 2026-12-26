---
id: A-17
title: plasma writes GeoJSON
status: claimed
waits_on:
agent: Antigravity, 2026-12-26T04:31:29Z
---

# A-17: Write GeoJSON

Good for Antigravity. A-14 to A-17 and A-20 can all run at once, and this one is of use without the others.

## Why

Checked at `1bbca96`: `plasma` reads and writes WKB, which databases like and people can't open. GeoJSON (RFC 7946) opens in QGIS, in every web map and in most scripts. With it, any Atrium result can be looked at in a minute.

## Do

Work in new files `packages/plasma/geojson.blood` and `geojson_tests.blood`.

1. **Geometry.** Write the seven shapes that `WkbGeometry` in `wkb.blood` can hold. Take that type as it is instead of making a second one.
2. **Features.** A feature has an optional id (text or whole number), a geometry or none, and properties in the caller's order. A property is null, true or false, a whole number, a number, text, a list, or a nested object.
3. **A collection of features**, written one after another, so that a million features don't need to be in memory twice.
4. The caller chooses how many decimals coordinates get, from 0 to 15. There is no default. The doc comment says that 6 decimals of a degree are about 10 cm.

Things to get right:

- **Longitude first.** RFC 7946 has one coordinate system: WGS84 longitude and latitude in degrees, in that order. x is longitude and y is latitude. Values beyond ±180 or ±90 are an error, which also catches map metres passed in by mistake. An SRID other than 4326 is an error. Never write a `crs` member.
- **Rings.** Outer rings must run counter-clockwise and holes clockwise. Turn those that don't, because that changes nothing about the shape. A ring whose last point isn't its first is an error, and so is one with fewer than three different points once rounded.
- **Numbers.** NaN and infinity don't exist in JSON, so they are an error. Never write `-0`. Properties keep every digit that is needed to read the same number back. A whole number beyond ±(2⁵³−1) is an error, because many readers would change it in silence.
- **Text.** Escape quotes, backslashes and control characters. Everything else is plain UTF-8.
- **Heights** are the third number of a position. The RFC wants metres above the WGS84 ellipsoid, so say that in the doc comment. A measure (M) has no place in GeoJSON and is an error, not dropped in silence.
- **Names used twice** in one object are an error.
- An empty shape gets empty `coordinates`. No geometry is `null`. Collections and nested properties each have a stated limit on depth.

## Leave alone

- Reading GeoJSON, TopoJSON, newline-separated GeoJSON and `bbox`. Each can be a job of its own.
- Changing coordinates in any way other than rounding, cutting shapes at the 180° meridian, and judging whether a polygon crosses itself. Say in the doc comment that the caller cuts at 180°.
- `wkb.blood`, `lib.blood` and `README.md`. Start private helpers with `geojson_`, so that the jobs can't clash.
- A comparison against Rust. This job isn't scored.

## Done when

- Every shape, with and without heights and empty, is read back the same by Python's `json` and by Shapely, on 1,000 made-up features. Shapely may be installed in the agent's own cloud workspace for this check, and never becomes part of the repository.
- Rings given in both directions come out as the RFC wants.
- Text in Japanese, Arabic and with an emoji, and a text with every control character, come back the same.
- Each error above has a test.
- The examples in the doc comments cover both hemispheres.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- `WkbGeometry` or another public name in `wkb.blood` would have to change.
