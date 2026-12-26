---
id: A-37
title: Floors show their stairwells and shafts
status: claimed
waits_on: A-32
agent: Claude Code, 2026-12-26T10:43Z
---

# A-37: Cut stairwells and shafts out of floors

Waits for A-32. It changes `outlines.blood`, `rooms.blood` and `rooms_geojson.blood` in `packages/atrium`, and `tools/ifc-to-geojson/main.blood`. A-33, A-36, A-39 and A-40 share some of these. Run one of these five at a time.

## Why

Checked at `8d05120`: a floor that is made from its slabs covers its stairwells and shafts, because the file has them as openings of their own and `marrow` couldn't cut. On a map, the floor then says that people can stand where there is a hole. Three of the five models in `~/atrium-models` have such openings.

## Do

1. **Find the openings** of each floor slab and of each part of a slab, through `IFCRELVOIDSELEMENT`. Read their shape and place as `outlines.blood` does for slabs.
2. **Cut them** out of the floor's outline with A-32, in the same step as joining the slabs.
3. **Say what happened.** The export counts the openings that were cut, and the program's notes and help no longer say that openings stay covered. An opening that couldn't be read is listed with its reason, like a slab.

| Record | Positions, counted from 1 |
|---|---|
| `IFCRELVOIDSELEMENT` | 5 RelatingBuildingElement, 6 RelatedOpeningElement |
| `IFCRELFILLSELEMENT` | 5 RelatingOpeningElement, 6 RelatedBuildingElement |
| `IFCOPENINGELEMENT`, `IFCOPENINGSTANDARDCASE` (IFC4 only) | 1 GlobalId, 3 Name, 6 ObjectPlacement, 7 Representation, from IFC4 on 9 PredefinedType |

Things to get right:

- **A storey can hold several layers.** In `DigitalHub.ifc`, the floor `E01_OKRD` has the raw slab, with its top at 3.75 m, a screed on it at 3.90 m, and the next ceiling at 7.65 m, each with openings of its own. So the ceiling must not cover the stairwell, a screed without the opening does, and an opening that only the ceiling has leaves the solid floor below it whole. The rule: an opening is cut unless another slab of the same floor covers the place, with its top at most 0.5 m above the top of the slab that the opening is in. It can lie any distance below. A slab covers a place only where it has no opening itself. The caller chooses the 0.5 m, and there is no default in the library.
- For that rule you need the height of a slab's top. Today only the lowest height is read. A solid that is extruded at a slant, a mesh, and a mapped item all have one.
- **Only holes that go right through.** The opening has to reach from the slab's underside to its top, to 1 mm. It can go farther. A recess in the floor, by its heights or because `PredefinedType` says `RECESS`, isn't cut.
- An opening that is filled, by a hatch or a skylight, stays covered.
- Roofs and landings are left out today. That stays so, with their openings.
- An opening can lie partly or wholly outside its slab, and two can overlap.
- A slab that is a mesh often has the hole in its shape already. Cutting it again changes nothing.
- If the openings take the whole floor away, that is a file to mistrust: leave the floor as it was, and list the openings.

## Reference values

Made with IfcOpenShell 0.9.0 and Shapely 2.2.0 by the rule above, in m². Floors that aren't listed don't change.

| Model | Floor | Slabs joined | With the openings cut |
|---|---|---:|---:|
| `DigitalHub.ifc` | E00_OKRD | 2964.18 | 2911.17 |
| `DigitalHub.ifc` | E01_OKRD | 1255.51 | 1125.59 |
| `Institute.ifc` | Erdgeschoss | 537.00 | 521.40 |
| `Institute.ifc` | 1. Obergeschoss | 544.00 | 528.40 |
| `Institute.ifc` | 2. Obergeschoss and Dachgeschoss | 516.00 | 500.40 |
| `SmileyWest.ifc` | EG | 617.44 | 577.24 |
| `SmileyWest.ifc` | 1.OG | 539.35 | 499.15 |
| `SmileyWest.ifc` | 2.OG | 539.41 | 499.21 |

Two slabs of E01_OKRD are an `IFCBOOLEANRESULT`, which Atrium doesn't read. They are left out here; with them the floor has 1126.10 m².

The values were made once, by one script. If you get another value, find out which is right and say so.

## Leave alone

- The outlines of rooms, and slabs cut with `IFCBOOLEANRESULT`.
- Holes where a floor has stairs and no opening.

## Done when

- Made-up buildings, with the result worked out by hand, cover: one opening; an opening in a slab in parts; the three layers above; a screed that closes the hole; an opening only in the ceiling above a solid floor, which leaves the floor whole; a recess; a filled opening; two that overlap; one partly outside; and one that can't be read. They use IFC2X3, IFC4 and IFC4X3, and millimetres and feet.
- The reference values match to 0.05 m², and floors that aren't listed keep their outline to the last byte.
- Every polygon in the output is valid in Shapely.
- `REAL-FILES.md` says what is new for the models that you ran, and no more than that.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- The rule for layers gives a wrong floor in one of the five models.
