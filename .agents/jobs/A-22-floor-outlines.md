---
id: A-22
title: atrium gives floors an outline, and rooms that are stored as meshes too
status: claimed
waits_on: A-19, A-20, A-21
agent: Claude Code, 2026-12-26T07:35Z
---

# A-22: Outlines for floors and mesh rooms

Good for Antigravity. It puts A-20 and A-21 to use in what A-19 made.

## Why

Checked at `1bbca96`, by the plan in A-19: floors come out as features without a shape, and rooms stored as meshes are listed without an outline. A map of a building needs both. The floor's shape is what people see when they zoom out or pick a floor.

## Do

Work in `packages/atrium` and `tools/ifc-to-geojson`, with `marrow` as a new dependency of `atrium`.

1. **Mesh rooms.** When A-18 says that a room's shape is an unsupported mesh, take the pieces from A-21 and join them with A-20. `outline` is then `mesh`.
2. **Several outlines of one room** that overlap or touch are joined the same way, so that every room is a valid Polygon or MultiPolygon. That lifts the limit that A-19's doc comment states.
3. **Floors.** Give each floor the first of these that it has, and say in `outline` which it was:
   - `footprint`: the storey's own shape.
   - `slabs`: its floor slabs, joined.
   - `rooms`: its rooms, joined.
4. The caller chooses the grid size for joining, in metres. The program uses 1 mm and says so in its help.
5. **README:** bring the paragraph under the table up to date.

A floor's slabs are the `IFCSLAB` records that `IFCRELCONTAINEDINSPATIALSTRUCTURE` ties to that storey. In IFC4 they can also be written as `IFCSLABSTANDARDCASE` or `IFCSLABELEMENTEDCASE`, with the same positions. Positions of the attributes, counted from 1:

| Record | Positions |
|---|---|
| `IFCRELCONTAINEDINSPATIALSTRUCTURE` | 5 RelatedElements, 6 RelatingStructure |
| `IFCSLAB` | 1 GlobalId, 6 ObjectPlacement, 7 Representation, 9 PredefinedType |

Things to get right:

- Leave out slabs whose type is `ROOF` or `LANDING`. Keep `FLOOR`, `BASESLAB`, other types and slabs without a type.
- A slab can be made of parts, tied to it by `IFCRELAGGREGATES`, and have no shape of its own. Then take the shapes of the parts.
- If some slabs of a floor can't be read, still use the others, and list the ones left out with the reason. If none can be read, go on to the rooms.
- **Rooms joined are not the floor.** Walls between them stay open as gaps. Say so in the doc comment and the help, and don't close them.
- **Openings stay covered.** Stairwells and shafts are usually separate records (`IFCOPENINGELEMENT`), and taking them out needs a difference of polygons, which Atrium doesn't have. Say so in the same places.
- Join in the project's own x and y, and only then go to longitude and latitude.
- **One outline can need joining too.** In a real file, a column that touches the wall is drawn as part of the room's outer boundary, so the ring touches itself in one point. That is one polygon, and still not a valid one. So put every room through the join, not only those with several outlines.
- **Join before writing.** The pieces of a real mesh include slivers that become a line once GeoJSON rounds them, and the writer refuses those.
- A room in a room lies inside it, so it changes nothing about the floor. A storey inside a storey gets its own outline.

## Leave alone

- Outlines of whole buildings, walls, and heights of slabs.
- The feature properties of A-19, apart from the new values of `outline`.
- Public names of A-14 to A-21, unless something is wrong. Then say so in the PR.
- `compare/`. This job isn't scored.

## Done when

- Made-up buildings, with the outline worked out by hand, cover a floor from its own footprint, from two slabs that meet, from a slab in parts, and from rooms alone. They use IFC2X3 and IFC4, and millimetres and feet.
- A mesh room and the same room as an extruded solid get the same outline, to the grid size.
- Roof slabs and landings are left out, and an unreadable slab is listed.
- Every polygon in the program's output is valid in Shapely. Shapely may be installed in the agent's own cloud workspace for this check, and never becomes part of the repository.
- A room whose outer ring touches itself in one point comes out valid and with the same area.
- A-19's reference rooms still match.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- A floor should be shown without any outline rather than with the gaps between its rooms.
