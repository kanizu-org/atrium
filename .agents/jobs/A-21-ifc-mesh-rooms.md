---
id: A-21
title: plasma reads IFC shapes that are stored as meshes, seen from above
status: claimed
waits_on: A-15
agent: Antigravity, 2026-12-26T06:01:38Z
---

# A-21: Read IFC meshes from above

Good for Antigravity. It needs only the transforms of A-15, so it can run beside A-18.

## Why

Checked at `1bbca96`: A-18 covers rooms that are a flat profile pushed upwards. IFC also allows a room to be a mesh, a closed skin of flat faces, and the standard calls that the fallback for shapes that a push can't describe: sloped ceilings, stepped floors, curved walls. Without this job those rooms have no outline.

## Do

Work in new files `packages/plasma/ifc_mesh.blood` and `ifc_mesh_tests.blood`.

One public function takes the file, the record number of a shape (`IFCPRODUCTDEFINITIONSHAPE`) and the `IfcTransform` from A-15. It gives the mesh's faces as polygons with holes in x and y of the project, in the file's unit, plus the lowest height. Together the pieces cover exactly what the shape covers when seen from above. A-22 joins them into one outline.

1. **Which shape:** the representation called `'Body'`, unwrapping `IFCMAPPEDITEM` with A-15's transform.
2. **Which meshes:** `IFCFACETEDBREP`, `IFCFACETEDBREPWITHVOIDS`, `IFCTRIANGULATEDFACESET`, `IFCPOLYGONALFACESET`, `IFCSHELLBASEDSURFACEMODEL` and `IFCFACEBASEDSURFACEMODEL`.
3. **Which faces:** all that aren't upright. An upright face covers nothing from above.

Positions of the attributes, counted from 1:

| Record | Positions |
|---|---|
| `IFCFACETEDBREP`, `IFCFACETEDBREPWITHVOIDS` | 1 Outer, and with voids 2 Voids |
| `IFCCLOSEDSHELL`, `IFCOPENSHELL`, `IFCCONNECTEDFACESET` | 1 CfsFaces |
| `IFCFACE` | 1 Bounds |
| `IFCFACEOUTERBOUND`, `IFCFACEBOUND` | 1 Bound, 2 Orientation |
| `IFCPOLYLOOP` | 1 Polygon |
| `IFCTRIANGULATEDFACESET` | 1 Coordinates, 2 Normals, 3 Closed, 4 CoordIndex, 5 PnIndex |
| `IFCPOLYGONALFACESET` | 1 Coordinates, 2 Closed, 3 Faces, 4 PnIndex |
| `IFCINDEXEDPOLYGONALFACE`, `...WITHVOIDS` | 1 CoordIndex, and with voids 2 InnerCoordIndices |
| `IFCCARTESIANPOINTLIST3D` | 1 CoordList |
| `IFCSHELLBASEDSURFACEMODEL` | 1 SbsmBoundary |
| `IFCFACEBASEDSURFACEMODEL` | 1 FbsmFaces |

Things to get right:

- **Don't trust which way a face points.** A closed mesh should have its faces turned outwards, open ones promise nothing, and files get it wrong. Taking floor and ceiling faces alike gives the same outline without having to know.
- Point numbers start at 1. When there is a `PnIndex`, a face's number looks up a place in it, and that gives the point.
- A poly loop closes by itself and doesn't repeat its first point.
- The empty spaces inside a `...WITHVOIDS` solid can't be seen from above, so its second list is left out.
- A face may be slightly bent, so its outline from above can cross itself. Pass it on. A-20 can take it.
- The lowest height is over all points that a face uses, not over all points in the list.
- Numbers of points and faces come from the file and are not to be trusted. Memory must stay in step with the size of the file.
- A shape with a mesh and something else, such as an extruded solid, is an error of its own that names the other record.

## Leave alone

- Joining the pieces, and the floor plan at a given height.
- Curved faces (`IFCADVANCEDBREP`, `IFCADVANCEDFACE`), `IFCTRIANGULATEDIRREGULARNETWORK` and solids cut from meshes. They are an "unsupported" error that names the record.
- `ifc_outline.blood` from A-18, `step.blood`, `lib.blood` and `README.md`. Start private helpers with `ifc_mesh_`, so that the jobs can't clash.
- A comparison against Rust. This job isn't scored.

## Done when

- Made-up rooms each give the pieces worked out by hand in the test: a box in each of the mesh forms above, a room with a stepped floor, an attic, a room with a column as a hole, and a box with all faces turned inwards.
- They cover IFC2X3 (faceted brep) and IFC4 (face sets), and millimetres and feet.
- For 1,000 made-up meshes, the pieces joined by Shapely have the same area as the mesh from IfcOpenShell seen from above, to 1 part in 10⁶. Both may be installed in the agent's own cloud workspace for this check, and never become part of the repository.
- Point numbers of 0 or beyond the list, faces with too few points, and missing records give their stated error and never a trap.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- The pieces would need another form than A-18's polygons.
