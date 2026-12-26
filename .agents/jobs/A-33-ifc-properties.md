---
id: A-33
title: The GeoJSON carries what the IFC file knows about each room
status: claimed
waits_on:
agent: Claude Code, 2026-12-26T10:43Z
---

# A-33: Room properties in the GeoJSON

New files in `plasma` are its own. It also changes `packages/atrium/rooms_geojson.blood` and `tools/ifc-to-geojson/main.blood`, as A-36, A-37, A-39 and A-40 do. Run one of these five at a time.

## Why

Checked at `8d05120`: a room comes out with its name, long name, floor and height, and nothing else. The file usually knows much more: area, use, department, floor covering, fire rating. That is why people want the rooms on a map, for facility management, space planning or a rent list.

## Do

1. **Read** property sets and quantities in new files `packages/plasma/ifc_props.blood` and `ifc_props_tests.blood`. A public function takes a `StepFile` and gives, for any object by its record number, its sets in file order. Each has its name, and each property its name, its value, the name of its measure type such as `IFCAREAMEASURE`, and its unit if the file gives one. Read the relations once, not once for each object.
2. **Write** them in the GeoJSON of rooms and floors as one property, `properties`: an object of sets, each an object of properties. Text, whole numbers, numbers and true or false keep their kind.
3. **Units.** GeoJSON has nowhere to say a unit, so write lengths, areas and volumes in metres, m² and m³. Say so in the help. All other measures stay as the file has them.
4. **An option**, `--properties <none|all|NAME,NAME>`, where a name is that of a set. The default is `none`, because a file can hold tens of thousands of them.

Positions of the attributes, counted from 1. They are the same in IFC2X3, IFC4 and IFC4X3, unless the row says otherwise:

| Record | Positions |
|---|---|
| `IFCRELDEFINESBYPROPERTIES` | 5 RelatedObjects, 6 RelatingPropertyDefinition |
| `IFCRELDEFINESBYTYPE` | 5 RelatedObjects, 6 RelatingType |
| `IFCSPACETYPE` and other types | 6 HasPropertySets |
| `IFCPROPERTYSET` | 3 Name, 5 HasProperties |
| `IFCPROPERTYSINGLEVALUE` | 1 Name, 3 NominalValue, 4 Unit |
| `IFCPROPERTYENUMERATEDVALUE` | 1 Name, 3 EnumerationValues |
| `IFCPROPERTYLISTVALUE` | 1 Name, 3 ListValues, 4 Unit |
| `IFCPROPERTYBOUNDEDVALUE` | 1 Name, 3 UpperBoundValue, 4 LowerBoundValue, 5 Unit, from IFC4 on 6 SetPointValue |
| `IFCCOMPLEXPROPERTY` | 1 Name, 3 UsageName, 4 HasProperties |
| `IFCELEMENTQUANTITY` | 3 Name, 5 MethodOfMeasurement, 6 Quantities |
| `IFCQUANTITYLENGTH`, `AREA`, `VOLUME`, `COUNT`, `WEIGHT`, `TIME` | 1 Name, 3 Unit, 4 the value |

Things to get right:

- **The type's sets count too.** If the room has a set or property of the same name itself, that one wins.
- In IFC4, `RelatingPropertyDefinition` can be a typed list of several sets.
- **A property's own unit** comes before the project's. `ifc_unit_to_si` in `ifc.blood` knows lengths and angles only, so areas and volumes have to be added. They are `IFCSIUNIT`s, or conversion-based ones such as square feet.
- `NominalValue` can be left out. That is `null` and not an error.
- A property of a kind that isn't in the table, or a broken one, is left out and counted on stderr. It never costs the file.
- Two sets, or two properties of a set, can have the same name. GeoJSON objects can't. Keep the first and count the rest.
- Real files have wrong values. In `LargeBuilding.ifc` the volume of `BaseQuantities` is a thousand times too large, since the program that wrote it multiplied m² by mm. Pass on what the file says.

## Leave alone

- Classifications, zones, materials, and properties of walls or doors.
- Sorting out which set is the best source for an area.

## Done when

- Tests with made-up files cover every row of the table, a set from the type that the room overrides, a set shared by two rooms, a missing value, and names beyond ASCII. They use IFC2X3, IFC4 and IFC4X3, and metres, millimetres and feet.
- For the five models in `~/atrium-models`, all sets of all rooms are the same as from `ifcopenshell.util.element.get_psets`, apart from its `id` entries and the units.
- Without the option, the output is the same to the last byte as before.
- With `all`, no model takes more than twice the time that it takes today.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- Another default than `none` would be better, with the reason.
