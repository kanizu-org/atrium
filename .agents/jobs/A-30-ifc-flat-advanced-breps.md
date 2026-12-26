---
id: A-30
title: plasma reads advanced breps from above when their faces are flat
status: claimed
waits_on: A-21
agent: Claude (2026-12-26T07:35Z)
---

# A-30: Read flat-faced advanced breps from above

Good for Antigravity. It is a small addition to what A-21 made.

## Why

Checked at `a8560a4` with real files: of about 1,200 rooms from Revit, ArchiCAD, SketchUp and others, the only shapes that neither A-18 nor A-21 covers are three stairwells that Revit 2019 wrote as `IFCADVANCEDBREP`. An advanced brep can have curved faces, and A-21 leaves it alone for that reason. These three have only flat faces with straight edges, so the easy part of the form is already of use.

## Do

Work in `packages/plasma/ifc_mesh.blood` and its tests. The public function stays the same and takes two more solids: `IFCADVANCEDBREP` and `IFCADVANCEDBREPWITHVOIDS`.

1. **Flat faces.** An `IFCADVANCEDFACE` on an `IFCPLANE` gives a piece like any other face. Its loops are `IFCEDGELOOP`s: follow the oriented edges and take the corner where each one starts.
2. **Edges.** An `IFCEDGECURVE` on an `IFCLINE`, on an `IFCTRIMMEDCURVE` of a line, or on an `IFCPOLYLINE` with two points is straight. Any other edge of a face that isn't upright is an "unsupported" error that names the curve.
3. **Curved faces.** A face on an `IFCCYLINDRICALSURFACE` whose axis is upright covers nothing from above, so skip it. Any other surface is an "unsupported" error that names it.

Positions of the attributes, counted from 1:

| Record | Positions |
|---|---|
| `IFCADVANCEDBREP`, `IFCADVANCEDBREPWITHVOIDS` | 1 Outer, and with voids 2 Voids |
| `IFCADVANCEDFACE` | 1 Bounds, 2 FaceSurface, 3 SameSense |
| `IFCEDGELOOP` | 1 EdgeList |
| `IFCORIENTEDEDGE` | 1 EdgeStart (`*`), 2 EdgeEnd (`*`), 3 EdgeElement, 4 Orientation |
| `IFCEDGECURVE` | 1 EdgeStart, 2 EdgeEnd, 3 EdgeGeometry, 4 SameSense |
| `IFCVERTEXPOINT` | 1 VertexGeometry |
| `IFCPLANE` | 1 Position |
| `IFCCYLINDRICALSURFACE` | 1 Position, 2 Radius |

Things to get right:

- An oriented edge with `Orientation` `.F.` starts at the end of its edge curve. `SameSense` of the edge curve is about the curve, not the corners, so it changes nothing here.
- Whether a face is upright is worked out from its corners, as A-21 does, not from the plane's axis.
- The corner of the next edge should be where the last one ended. If it isn't, that is an error of its own.

## Leave alone

- Arcs, ellipses and B-splines as edges of flat faces, and curved ceilings.
- `ifc_outline.blood`, and how `atrium` uses the pieces (A-22).

## Done when

- Made-up rooms each give the pieces worked out by hand: a box, a stairwell with a sloped underside, a room with a column as a hole, and a room with a rounded corner that is an upright cylinder and stands on a flat floor (an "unsupported" error, because the floor has an arc).
- They cover IFC4 and IFC4X3, and millimetres and feet.
- For 1,000 made-up solids with flat faces, the pieces joined by Shapely cover the same area as the solid from IfcOpenShell seen from above, to 1 part in 10⁶. Both may be installed in the agent's own cloud workspace for this check, and never become part of the repository.
- Missing records, loops that don't close and edges without corners give their stated error and never a trap.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- The pieces would need another form than A-18's polygons.
