---
id: A-40
title: The GeoJSON shows doors and which rooms they connect
status: claimed
waits_on:
agent: Claude Code, 2026-12-26T10:43Z
---

# A-40: Doors, and the rooms that they connect

Its own new file is `packages/atrium/doors.blood`. It also changes `rooms_geojson.blood` and `tools/ifc-to-geojson/main.blood`, as A-33, A-36, A-37 and A-39 do. Run one of these five at a time.

## Why

Checked at `8d05120`: the rooms come out as separate shapes, and nothing says how to get from one to the other. Doors are the missing link for finding the way inside a building, for checking escape routes, and for drawing a plan that people recognise.

## Do

1. **Find the doors** of each floor in `doors.blood`: the place in project metres, the width and height, the direction of the wall, the floor, and the rooms that it connects.
2. **Write them** as features with `kind` `door` behind the rooms of their floor. The geometry is a `Point` in the middle of the opening. The properties are `name`, `floor_id`, `elevation_m`, `width_m`, `height_m`, `rooms` (their ids), `rooms_from` (see below), and `position`.
3. **An option**, `--doors`. Without it the output stays as it is.

| Record | Positions, counted from 1 |
|---|---|
| `IFCDOOR`, `IFCDOORSTANDARDCASE` (IFC4 only) | 1 GlobalId, 3 Name, 6 ObjectPlacement, 7 Representation, 9 OverallHeight, 10 OverallWidth |
| `IFCRELFILLSELEMENT` | 5 RelatingOpeningElement, 6 RelatedBuildingElement |
| `IFCRELSPACEBOUNDARY` and its two kinds with `1STLEVEL` and `2NDLEVEL` | 5 RelatingSpace, 6 RelatedBuildingElement |
| `IFCRELCONTAINEDINSPATIALSTRUCTURE` | 5 RelatedElements, 6 RelatingStructure |

**Which rooms.** Take the first of these that names a room, and say in `rooms_from` which it was:

- `boundaries`: the space boundaries that name the door.
- `shapes`: the rooms that hold a point just beyond each face of the opening, at half the door's height. The opening is the element that the door fills, and its thin side in the plan is the thickness of the wall.
- `none`: neither.

Things to get right:

- **Not every door has two rooms.** One means that it leads outside, or to a space that nobody modelled. Three happen where a door stands at a corner or fills a wide opening. Write what you find.
- Doors in a curtain wall fill no opening. Use the door's own shape then, and without one leave the geometry `null` with a reason, as for rooms.
- Room and door can be on different storeys in the file and still touch, so look at heights, not only at the storey.
- `OverallWidth` can be missing. Then take it from the opening.
- Rooms overlap in some files. The point then lies in several, and all of them count.
- Look the points up through `marrow`'s `AreaIndex`, so that 10,000 doors stay quick.

## Reference values

Counted with IfcOpenShell 0.9.0 in `~/atrium-models`. The columns under "By shapes" come from growing the opening by 5 cm and looking for rooms that overlap it, one metre above its sill. That isn't quite the method above, so a few doors can differ. Look at those and say why.

| Model | Doors | In an opening | By boundaries: 0, 1, 2, 3 rooms | By shapes: 1, 2, 3 rooms | Both ways the same |
|---|---:|---:|---|---|---|
| `DigitalHub.ifc` | 70 | 68 | 4, 2, 63, 1 | 2, 66, 0 | 65 of 66 |
| `Institute.ifc` | 77 | 77 | 0, 1, 76, 0 | 1, 76, 0 | 77 of 77 |
| `SmileyWest.ifc` | 170 | 170 | 0, 77, 79, 14 | 70, 86, 14 | 163 of 170 |
| `Duplex.ifc` | 14 | 14 | 0, 4, 9, 1 | 4, 9, 1 | 12 of 14 |
| `LargeBuilding.ifc` | 18 | 18 | 18, 0, 0, 0 | 10, 8, 0 | no boundaries |

## Leave alone

- Windows, stairs, lifts and gates, and openings without a door.
- Building a network and finding paths. `capillary` can do that with these results later.
- The side to which a door opens.

## Done when

- Made-up buildings, worked out by hand, cover both ways of finding rooms, a door to the outside, a door at a corner, a door in a slanted wall, one without an opening, and one without a shape. They use IFC2X3, IFC4 and IFC4X3, and millimetres and feet.
- The reference values match, or the differences are explained.
- Without `--doors`, the output is the same to the last byte as before.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- Doors should be on without the option.
