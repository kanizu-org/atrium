---
id: A-18
title: plasma draws the outline of an IFC room seen from above
status: claimed
waits_on: A-15
agent: Antigravity, 2026-12-26T04:46:07Z
---

# A-18: Draw IFC room outlines

Good for Antigravity. It needs the transforms of A-15 and nothing else.

## Why

Checked at `1bbca96`: Atrium can't turn any IFC shape into a polygon. A floor plan, a room map, an area check and a GIS layer all start from the outline of a room seen from above. In IFC that outline is hidden in a solid: usually a flat profile that is pushed upwards.

## Do

Work in new files `packages/plasma/ifc_outline.blood` and `ifc_outline_tests.blood`.

One public function takes the file, the record number of a shape (`IFCPRODUCTDEFINITIONSHAPE`), the room's `IfcTransform` from A-15, and options. It gives a list of polygons with holes in x and y of the project, in the file's unit, plus the lowest height of the shape.

1. **Choose the representation**: `'FootPrint'` if there is one that can be used, otherwise `'Body'`. Say in the result which it was.
2. **Unwrap** `IFCMAPPEDITEM` with A-15's transform.
3. **Solids**: `IFCEXTRUDEDAREASOLID`. When the push runs along the project's z axis and the profile lies flat, the outline is the profile. Otherwise it is an error of its own that says the shape is tilted.
4. **Clipped solids**: for `IFCBOOLEANCLIPPINGRESULT`, use the first operand and mark the outline as `uncut`. A sloped roof cuts only the top of an attic room, but a clip can also cut its side, so the caller must be able to tell.
5. **Profiles**: `IFCARBITRARYCLOSEDPROFILEDEF`, `IFCARBITRARYPROFILEDEFWITHVOIDS`, `IFCRECTANGLEPROFILEDEF` and `IFCCIRCLEPROFILEDEF`.
6. **Curves**: `IFCPOLYLINE`, `IFCINDEXEDPOLYCURVE`, `IFCCOMPOSITECURVE`, full `IFCCIRCLE`, and `IFCTRIMMEDCURVE` on a line or circle.

The options are the largest distance between an arc and the straight pieces that stand for it, in the file's unit, and radians per angle unit, which may be missing. Neither has a default. If an arc needs the angle unit and it is missing, that is an error.

Positions of the attributes, counted from 1:

| Record | Positions |
|---|---|
| `IFCPRODUCTDEFINITIONSHAPE` | 3 Representations |
| `IFCSHAPEREPRESENTATION` | 1 ContextOfItems, 2 RepresentationIdentifier, 3 RepresentationType, 4 Items |
| `IFCEXTRUDEDAREASOLID` | 1 SweptArea, 2 Position, 3 ExtrudedDirection, 4 Depth |
| `IFCBOOLEANCLIPPINGRESULT` | 1 Operator, 2 FirstOperand, 3 SecondOperand |
| `IFCARBITRARYCLOSEDPROFILEDEF` | 1 ProfileType, 2 ProfileName, 3 OuterCurve, and with voids 4 InnerCurves |
| `IFCRECTANGLEPROFILEDEF` | 3 Position, 4 XDim, 5 YDim |
| `IFCCIRCLEPROFILEDEF` | 3 Position, 4 Radius |
| `IFCPOLYLINE` | 1 Points |
| `IFCINDEXEDPOLYCURVE` | 1 Points, 2 Segments |
| `IFCCARTESIANPOINTLIST2D` | 1 CoordList |
| `IFCCOMPOSITECURVE` | 1 Segments |
| `IFCCOMPOSITECURVESEGMENT` | 1 Transition, 2 SameSense, 3 ParentCurve |
| `IFCTRIMMEDCURVE` | 1 BasisCurve, 2 Trim1, 3 Trim2, 4 SenseAgreement, 5 MasterRepresentation |
| `IFCCIRCLE` | 1 Position, 2 Radius |
| `IFCLINE` | 1 Pnt, 2 Dir, an `IFCVECTOR` with 1 Orientation, 2 Magnitude |
| `IFCGEOMETRICCURVESET` | 1 Elements |

Things to get right:

- The `Position` of a solid or profile may be `$`, which moves nothing. A rectangle is centred on its position, not cornered on it.
- The push direction is given in the solid's own `Position`, may point down, and need not have length 1. The lowest height follows from both ends.
- Point numbers in an `IFCINDEXEDPOLYCURVE` start at 1. `IFCARCINDEX((1,2,3))` is an arc through three points, and three points on one line are a straight piece. Without `Segments`, the points are joined in order.
- A footprint can be several curves: the outer edge and its holes. Tell them apart by which lies inside which, not by order.
- In composite curves, the standard says that `SameSense` overrides the `SenseAgreement` of a trimmed curve, and programs differ. Run each piece in the direction in which it meets the piece before it. If neither end meets, within the largest distance the caller allowed, the curve isn't closed: an error.
- A trim can be a point, a parameter or both, and `MasterRepresentation` says which counts. On a circle the parameter is an angle in the file's angle unit.
- Mirrored and downward shapes reverse a ring. Give every outer ring counter-clockwise and every hole clockwise.
- Several items give several polygons, which may overlap. Don't join them.
- Bound the number of pieces an arc can become, and test it: a tiny distance on a huge radius must not fill the memory.

## Leave alone

- Meshes and surfaces (`IFCFACETEDBREP`, `IFCTRIANGULATEDFACESET`, `IFCPOLYGONALFACESET` and others), other profiles, ellipses and splines. Each is an "unsupported" error that names the record and its type, so that a user can see what a file needs. A-21 reads the meshes, and A-22 looks at this error to know when to use it.
- Joining outlines (A-20), outlines of floors (A-22), and areas.
- `step.blood`, `lib.blood`, `README.md` and the files of A-14 to A-17, apart from using A-15's public functions.
- A comparison against Rust. This job isn't scored.

## Done when

- Made-up rooms each give the outline worked out by hand in the test: a rectangle, an L-shape, a room with a column as a hole, a room with a round bay drawn three ways (indexed, composite, trimmed), a clipped attic room, and a shared shape placed twice, once mirrored.
- They cover IFC2X3 and IFC4, millimetres and feet, a flat and a warehouse or school.
- On 1,000 made-up rooms with straight edges, the outline has the same area and corners as the bottom face from IfcOpenShell, to 1 part in 10⁶. It may be installed in the agent's own cloud workspace for this check, and never becomes part of the repository.
- Tilted, open and unsupported shapes, and damaged files, give their stated error and never a trap.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- The transform of A-15 would have to change.
