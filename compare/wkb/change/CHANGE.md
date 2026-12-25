# Change: add `read_wkb_with` and `WkbReadOptions`

Callers sometimes decode WKB embedded in a larger buffer (where trailing bytes follow the geometry), want a tighter nesting limit than `WKB_MAX_DEPTH`, or know the geometry's SRID from an outer container (such as a GeoPackage header) and want to stamp it on the decoded top-level geometry.

Add a public options struct `WkbReadOptions` and a public function `read_wkb_with`:

```text
WkbReadOptions {
    max_depth: {int_type},
    allow_trailing: bool,
    force_srid: Option<u32>,
}

pub fn read_wkb_with(bytes: {slice_type}, options: WkbReadOptions) -> {ret_type}
```

Requirements:

- Keep `read_wkb` with its existing signature and behavior (equivalent to `max_depth = WKB_MAX_DEPTH`, `allow_trailing = false`, `force_srid = {none_lit}`).
- In Blood, give `WkbReadOptions` default field values (`max_depth: u64 = WKB_MAX_DEPTH`, `allow_trailing: bool = false`, `force_srid: Option<u32> = .None`) and `@derive(Copy, Eq, Show)`. In Rust, derive `Copy, Clone, Debug, PartialEq, Eq`.
- `max_depth`: maximum nesting depth of `GeometryCollection` (top-level geometry is depth `0`). A `GeometryCollection` at depth `d` with 0 members is allowed when `d <= max_depth`; if it has one or more members, those members are at depth `d + 1`, so `d + 1 > max_depth` fails with `MaxDepthExceeded`. In particular, `max_depth = 0` accepts any non-collection geometry and an empty top-level `GeometryCollection`, and refuses any non-empty `GeometryCollection`.
- `allow_trailing`: when `false`, extra bytes after the top-level geometry fail with `TrailingBytes { count }` as before. When `true`, extra bytes after the top-level geometry are ignored and the decoded geometry is returned.
- `force_srid`: when `{none_lit}`, the decoded SRID is preserved unchanged. When `{some_prefix}(s)`, the top-level geometry's `srid` is set to `{some_prefix}(s)` (adding it if absent or replacing a decoded EWKB SRID); nested `GeometryCollection` members keep their own decoded SRIDs unchanged.
