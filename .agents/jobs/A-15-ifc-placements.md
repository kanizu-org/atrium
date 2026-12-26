---
id: A-15
title: plasma works out where IFC placements put things
status: claimed
waits_on:
agent: Antigravity, 2026-12-26T03:46:03Z
---

# A-15: Work out IFC placements

Good for Antigravity. A-14 to A-17 and A-20 can all run at once.

## Why

Checked at `1bbca96`: Atrium can read the records of an IFC file and can't say where anything in it is. In IFC every room, wall and pump is drawn around its own origin, and that origin is placed relative to another one: the room in the floor, the floor in the building, the building on the site. Anyone who wants coordinates has to follow that chain. A-18 needs it for room outlines, and it serves any later work on elements.

## Do

Work in new files `packages/plasma/ifc_place.blood` and `ifc_place_tests.blood`.

1. **A 3D transform**, `IfcTransform`: a 3 by 3 matrix and a move. It has the identity, "first this, then that", and applying it to a point and to a direction.
2. **From an axis placement** record, 3D or 2D, to an `IfcTransform`.
3. **From a placement** record (`IFCLOCALPLACEMENT`) to an `IfcTransform` into the coordinate system of the project's geometry context, by following `PlacementRelTo` to its end.
4. **From a transformation operator** (`IFCCARTESIANTRANSFORMATIONOPERATOR2D` and `3D`) to an `IfcTransform`, and for an `IFCMAPPEDITEM` the transform that puts the shared shape in place: first the origin, then the target.

All lengths stay in the file's own unit. Positions of the attributes, counted from 1:

| Record | Positions |
|---|---|
| `IFCLOCALPLACEMENT` | 1 PlacementRelTo, 2 RelativePlacement |
| `IFCAXIS2PLACEMENT3D` | 1 Location, 2 Axis, 3 RefDirection |
| `IFCAXIS2PLACEMENT2D` | 1 Location, 2 RefDirection |
| `IFCCARTESIANPOINT`, `IFCDIRECTION` | 1 the list of 2 or 3 numbers |
| `IFCCARTESIANTRANSFORMATIONOPERATOR2D`, `3D` | 1 Axis1, 2 Axis2, 3 LocalOrigin, 4 Scale, and in 3D also 5 Axis3 |
| `IFCMAPPEDITEM` | 1 MappingSource, 2 MappingTarget |
| `IFCREPRESENTATIONMAP` | 1 MappingOrigin, 2 MappedRepresentation |

Things to get right:

- Directions need not have length 1, and `RefDirection` need not be square to `Axis`. The standard keeps `Axis`, takes the part of `RefDirection` that is square to it as x, and gets y from the two (functions `IfcBuildAxes` and `IfcFirstProjAxis`).
- When only one of `Axis` and `RefDirection` is there, use the defaults of those functions: z is (0,0,1), and x starts from (1,0,0), or from (0,1,0) when z is exactly (1,0,0).
- A direction of length 0, or `Axis` and `RefDirection` along one line, is an error. So is z exactly (-1,0,0) with no `RefDirection`, because those functions then find no x.
- A chain that comes back to itself is possible in a damaged file, and the standard leaves it to the reader to notice. It is an error, and so is a missing or wrong record.
- The placement of a floor is asked for once per room. Let the caller keep results, or work out many placements in one call, so that 100,000 rooms on one floor don't walk the same chain 100,000 times.
- A mapped shape can be mirrored, so an `IfcTransform` may turn a shape inside out. Say so in its doc comment, and give a way to ask.

## Leave alone

- `IFCGRIDPLACEMENT` and `IFCLINEARPLACEMENT` (along a railway or road). They are an error of their own that names the record.
- `WorldCoordinateSystem` of the context, true north and map positions. Those belong to A-16. Say in the doc comment that they aren't applied.
- The operators with a different scale per axis (`...NONUNIFORM`): the same kind of error.
- `step.blood`, `lib.blood` and `README.md`. Private helpers may repeat what A-14 has. Start their names with `ifc_place_`, so that the jobs can't clash.
- A comparison against Rust. This job isn't scored.

## Done when

- A chain of site, building, floor and room, each moved and turned, puts points where a hand calculation in the test puts them.
- Tilted, unnormalised and half-given axes, 2D placements, a mirrored operator and one with a scale each have a test.
- For 1,000 made-up chains, in millimetres and in feet, the matrices agree with IfcOpenShell's `ifcopenshell.util.placement` to 1 part in 10⁹. It may be installed in the agent's own cloud workspace for this check, and never becomes part of the repository.
- Loops, missing records and the two unsupported placements each give their stated error, never a trap.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- The transform would have to live in another package, because something outside `plasma` needs it.
