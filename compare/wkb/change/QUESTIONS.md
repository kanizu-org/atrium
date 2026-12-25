# Questions

Answer from the code alone. Use a number, one of the error variant names (such as `UnexpectedEnd`), or `yes` or `no`.

1. What is the value of `WKB_MAX_DEPTH`?
2. A 9-byte little-endian input has byte order `1`, type code `2` (LineString), and point count `1`, with no coordinate bytes after it. What error name does `read_wkb` return?
3. A 9-byte little-endian input has byte order `1`, type code `0x10000001` (bit 28 set), and four zero bytes. What error name does `read_wkb` return?
4. A 21-byte little-endian input has byte order `1`, type code `0x800003E9` (EWKB Z flag `0x80000000` combined with ISO Z code `1001`). What error name does `read_wkb` return?
5. What is the minimum byte size per member checked before allocating a `MultiPoint` of `Xyzm` dimensions?
6. A valid 2D `MultiLineString` containing one empty 2D `LineString` is followed by one extra zero byte. What error name does `read_wkb` return?
7. A 2D `MultiPoint` declares count `1`, and its only member is a 25-byte 2D `LineString` holding one point. What error name does `read_wkb` return?
8. A 3D `Point` has ordinates `(1.0, 2.0, NaN)`. Does `read_wkb` decode it as an empty point (`None`)?
9. A `GeometryCollection` at depth `0` has no SRID, and holds one `Point` with SRID `4326`. What error name does `write_wkb` return when writing with ISO flavor?
10. Does `read_wkb` return an error for a `GeometryCollection` nested 32 levels deep (32 nested 1-element collections wrapping a leaf `Point`)?
