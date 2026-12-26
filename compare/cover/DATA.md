# Maps for areas that should fit together

`python3 compare/cover/data.py NAME` writes a map to `compare/cover/build/NAME.txt` and says what GEOS sees in it. Downloads go to the same folder, which git ignores. No map is stored in this repository.

## The form of a file

One area after the other, in lines of text:

```
# a note
area
ring 0 0 5000 0 5000 4000 0 4000
ring 1000 1000 1000 2000 2000 2000
area
ring 5000 0 9000 0 9000 4000
```

A `ring` belongs to the last `area` and lists `x y` for each corner, in whole numbers. It closes by itself. Lines that start with `#` count for nothing. An area without a `ring` line has lost everything.

A result has the same form, with a line for each problem at its end:

```
Overlap 40 8 0 0,1 0
```

That is the kind, twice the surface, `at` as `x y`, `areas`, and `given_to`, with a `-` for an empty list. `python3 compare/cover/check.py IN OUT MAX_GAP RULE` referees such a pair.

## The maps

| Name | What it is | One unit | `max_gap` | Areas | Corners | GEOS: pairs that overlap | GEOS: narrow gaps |
|---|---|---|---:|---:|---:|---:|---:|
| `provinces` | Natural Earth 1:10m states and provinces | 0.000001° | 1,000 | 4,596 | 1,286,623 | 0 | 0 |
| `provinces-simplified` | The same, each ring made simpler on its own by 0.01°, so that borders no longer match | 0.000001° | 5,000 | 4,596 | 372,916 | 7,526 | 10,053 |
| `urban` | Natural Earth 1:10m urban areas | 0.000001° | 1,000 | 11,878 | 1,140,979 | 54 | 3 |
| `parcels N` | Made up: N square plots of 25 m, with every corner of every plot off by up to 20 mm in `x` and `y`. The seed is fixed | 1 mm | 100 | 40,000 | 160,000 | 79,684 | 22,940 |

The numbers come from Shapely 2.2.0 with GEOS 3.14.1. A narrow gap here is a hole in all areas together where no circle wider than `max_gap` fits. GEOS measures that with a buffer that rounds a little, so the count can differ by a few from an exact one.

**Natural Earth** is in the [public domain](https://www.naturalearthdata.com/about/terms-of-use/). The files come from [nvkelso/natural-earth-vector](https://github.com/nvkelso/natural-earth-vector) at commit `f1890d9f152c896d250a77557a5751a93d494776` (v5.1.2), and `data.py` stops when a file has another SHA-256 than the one it knows. A degree is not the same length everywhere, so `max_gap` is about 110 m at the equator and less in the north.

**Indoor maps are missing.** OpenStreetMap has rooms and corridors by level under the [ODbL](https://www.openstreetmap.org/copyright), but the machine where this was written couldn't reach a server that hands them out.
