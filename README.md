# Atrium

A modular **GIS, geodesy, and BIM** library suite written in [Blood](https://blood-lang.org/), designed for pure-Blood consumers and compact C-ABI / WebAssembly embedding (Rust, C/C++, C#/.NET, iOS, and the web).

## Architecture

| Package | Role | Status |
| :--- | :--- | :--- |
| **`transfuse`** | CRS & geodesy: JGD2011 / Japan Plane Rectangular CS (Zones I–XIX), meridian convergence & grid scale, geoid height interpolation, Japan Standard Mesh (JIS X 0410), and 2D Helmert / Umeyama + RANSAC alignment | Scaffolding |
| **`marrow`** | Core 2D geometry kernel: robust predicates, polygons with holes, clearance/corridor width, polylabel, snapping/repair, R-tree spatial index, and polygon booleans | Planned |
| **`capillary`** | Multi-floor indoor & spatial network routing (Dijkstra/A*, live overlays), navmesh / Polyanya / funnel pathfinding, medial-axis walking networks, and map-matching topology | Planned |
| **`fibrin`** | Constrained Delaunay triangulation (CDT), mesh cleanup/optimization, 3D extrusion/massing, and glTF/GLB & 3D Tiles geometry | Planned |
| **`plasma`** | GIS & indoor interchange formats and policy-driven validation: GeoJSON, IMDF, WKB/WKT, CP932 DBF/Shapefile, CityGML/PLATEAU, and floor-token normalization | Planned |
| **`atrium`** | High-level indoor BIM domain layer: canonical level models, vertical circulation topology (stairs, escalators, elevators), room/wall/opening graphs, and IFC/Revit handover | Planned |
| **`graft`** | Two-way C-ABI layer: outbound C11 headers (`cdylib` / `staticlib`) for Rust and .NET hosts, plus inbound wrappers over GEOS/GDAL/PROJ for legacy formats and differential oracles | Planned |

## Design Principles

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
