# Atrium

A modular **GIS, geodesy, and BIM** library suite written in [Blood](https://blood-lang.org/), designed for pure-Blood consumers and compact C-ABI / WebAssembly embedding (Rust, C/C++, C#/.NET, iOS, and the web).

It is meant for GIS and BIM users in general, in any country. Each part starts from the general case and open standards, and one country's or one app's rules are presets on top.

## Architecture

| Package | Role | Status |
| :--- | :--- | :--- |
| **`transfuse`** | CRS & geodesy: transverse Mercator and Lambert conformal conic projections for any ellipsoid and origin, with UTM and national grids such as the Japan Plane Rectangular CS (JGD2011, Zones I–XIX) as presets, meridian convergence & grid scale, geoid height interpolation, grid-square codes such as Japan Standard Mesh (JIS X 0410), and 2D Helmert / Umeyama + RANSAC alignment | Scaffolding |
| **`marrow`** | Core 2D geometry kernel: robust predicates, polygons with holes, clearance/corridor width, polylabel, snapping/repair, R-tree spatial index, and polygon booleans | Scaffolding |
| **`capillary`** | Multi-floor indoor & spatial network routing (Dijkstra/A*, live overlays), navmesh / Polyanya / funnel pathfinding, medial-axis walking networks, and map-matching topology | Scaffolding |
| **`fibrin`** | Constrained Delaunay triangulation (CDT), mesh cleanup/optimization, 3D extrusion/massing, and glTF/GLB & 3D Tiles geometry | Scaffolding |
| **`plasma`** | GIS, BIM & indoor interchange formats and policy-driven validation: reading IFC files (usable without the `atrium` package), GeoJSON, IMDF, WKB/WKT, DBF/Shapefile in any code page (CP932 included), CityGML with national profiles such as PLATEAU, and floor-name normalization with per-language rules | Scaffolding |
| **`atrium`** | High-level indoor BIM domain layer: canonical level models, vertical circulation topology (stairs, escalators, elevators), room/wall/opening graphs, and IFC/Revit handover on top of `plasma`'s IFC reading | Scaffolding |
| **`graft`** | Two-way C-ABI layer: outbound C11 headers (`cdylib` / `staticlib`) for Rust and .NET hosts, plus inbound wrappers over GEOS/GDAL/PROJ for legacy formats and differential oracles | Planned |

So far `transfuse` converts any transverse Mercator grid, with UTM and Japan's plane zones as presets, and any Lambert conformal conic grid with one or two standard parallels, and fits drawings in any length unit to map points. `marrow` finds label points in polygons with holes, tells which area holds each of many points, joins areas that overlap or touch, cuts one set of areas out of another, and finds the area that two sets share. `plasma` reads and writes WKB geometry, reads STEP text and IFC floors/units/placements/map positions/room outlines and meshes, and writes RFC 7946 GeoJSON. `capillary` finds shortest paths in a network. `fibrin` cuts polygons with holes into triangles. `atrium` extracts IFC floors and rooms in project metres, gives each one valid outline, and places them onto WGS84 GeoJSON; run the command-line tool from the workspace root with `blood run ifc_to_geojson.main -- <input.ifc>` (pass `--help` for its options). [What it does with real files](tools/ifc-to-geojson/REAL-FILES.md) from Revit, ArchiCAD and others is listed beside it.

Parts are scored against plain Rust and [Kanizu](https://github.com/kanizu-org/kanizu), on speed and on how easily agents work with them. See [`compare/`](compare/README.md).

## Design Principles

- **General first, presets second:** Parameters the standards leave open stay parameters. Country and app rules sit on top in files of their own, and nothing assumes a country, datum, unit, encoding or language.
- **Zero-dependency math & geometry cores:** Keep core kernels (`transfuse`, `marrow`, `capillary`, `fibrin`) pure Blood with deterministic behavior and small native/Wasm footprints.
- **Effects for policy, diagnostics, and context:** Model validation policies, repair vs. strict failure, tolerance context, and deterministic RNG through Blood's `needs`/`fails`/`provide` system rather than global state.
- **First-class C-ABI embedding:** Every core package can expose a prefixed, trap-safe C11 ABI (`blood build --emit cdylib|staticlib --emit-header ... --rt-prefix ...`) for integration into non-Blood codebases.
- **Synthetic test data only:** All checked-in tests and benchmarks use synthetic fixtures and open geodetic/geometric oracles.

## Quick Start

Requires Blood `0.0.23` (pinned in `workspace.blood`).

```sh
blood check
blood test
blood lint
```

## License

MIT — see [LICENSE](LICENSE).
