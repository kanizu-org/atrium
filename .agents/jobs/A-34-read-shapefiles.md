---
id: A-34
title: plasma reads Shapefiles
status: claimed
waits_on:
agent: Claude Code, 2026-12-26T10:43Z
---

# A-34: Read Shapefiles

New files only, so it can run beside every other job.

## Why

Checked at `8d05120`: the README names Shapefile and DBF among `plasma`'s formats, and nothing reads them. It is still the format in which most public GIS data comes: parcels, borders, roads, land use.

## Do

Work in new files `packages/plasma/shapefile.blood` and `dbf.blood`, each with tests. The functions take bytes and open no files.

1. **Shapes.** Read a `.shp` into `WkbGeometry` values, one for each record: null, point, multipoint, polyline and polygon, each plain, with Z, and with M. `.shx` isn't needed. A multipatch is an "unsupported" error of that record.
2. **Attributes.** Read a `.dbf` into fields and rows: text, numbers, true or false, and dates. Other field types come out as raw text with their type letter.
3. **Both together.** One function takes the `.shp`, and if there is one the `.dbf` and the text of the `.cpg`, and gives features with shape and attributes, in file order.
4. **Encoding.** The first of these that says something: the caller, the `.cpg`, the language byte at position 29 of the `.dbf`. If none does, that is an error that asks for the encoding, unless all text is ASCII. `code_page.blood` has the form for tables, and Shift-JIS. Add ISO 8859-1 and Windows-1252.

Things to get right:

- The header of a `.shp` mixes byte orders: file code, lengths and record numbers are big-endian, the rest little-endian. Lengths count words of 16 bits.
- **Holes.** A polygon record is a flat list of rings: outer ones clockwise, holes counter-clockwise, in any order. Give each hole to the smallest outer ring around it. If there are several outer rings, the result is a multipolygon. Some programs write every ring the same way round, so a hole without an outer ring, or an outer ring exactly inside another one's hole, needs a rule. State it.
- M values below -10³⁸ mean "no value". The M part of a record can be missing altogether.
- Rows can be marked as deleted with `*`. They still belong to a shape, so skip both.
- Empty numbers are blanks, or asterisks, which GDAL writes. An empty logical is `?` or a blank, and an empty date is blanks or zeros. All of them are "no value".
- A number field with no decimals can be too large for an `i64`.
- Text fields are padded with blanks, and cutting them to their width can cut a character in two.
- The number of rows and of shapes can differ. That is an error with both numbers.
- The input is not trusted: check every length and count against the bytes that are there.

The format is described in Esri's white paper "ESRI Shapefile Technical Description" of July 1998. `~/atrium-checks` has pyogrio, whose GDAL writes and reads both formats.

## Leave alone

- Writing Shapefiles, memo files (`.dbt`), spatial indexes, and reading the `.prj` (A-36).
- `wkb.blood`, `geojson.blood` and `README.md`.

## Done when

- Tests with bytes made by hand cover each shape type, a polygon with holes, two outer rings with a hole each, a ring that is the wrong way round, a null shape, a deleted row, every field type, and every kind of "no value".
- 1,000 made-up files, written by GDAL with random shapes and rows, come out the same as GDAL reads them back. They include UTF-8, CP932, ISO-8859-1 and CP1252.
- `blood test --fuzz` on random and damaged input finds no trap in 60 seconds.
- 100,000 polygons with 10 corners each: state the time and the memory, beside GDAL's time.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- A file of real data that you know of would come out wrong by these rules.
