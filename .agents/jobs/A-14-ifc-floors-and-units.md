---
id: A-14
title: plasma finds the floors, rooms and units in an IFC file
status: claimed
waits_on:
agent: Antigravity, 2026-12-26T03:03:02Z
---

# A-14: Find the floors, rooms and units in an IFC file

Good for Antigravity. A-14 to A-17 and A-20 can all run at once.

## Why

Checked at `1bbca96`: `plasma.read_step` reads the text of an IFC file into numbered records, and nothing in Atrium knows what they mean. "Which floors and rooms does this building have, and is it drawn in millimetres or feet?" is the first question of almost everyone who opens an IFC file, for room lists, area checks, facility management or maps.

This is the first of nine jobs, A-14 to A-22, that together turn an IFC file into GeoJSON.

## Do

Work in new files `packages/plasma/ifc.blood` and `ifc_tests.blood`. Everything reads a `StepFile` that is already in memory.

1. **Version.** Read it from `FILE_SCHEMA` in the header. Accept `IFC2X3`, `IFC4`, and names that start with `IFC4X3`. Anything else is an error that gives the name.
2. **Units.** Give metres per length unit of the project, and radians per angle unit if the project names one. Make the function that turns one unit record into its SI size public, because A-19 also needs it for map units.
3. **Spatial tree.** Start at the one `IFCPROJECT` and follow `IFCRELAGGREGATES` down. For each spatial element give: record number, entity name as written, `GlobalId`, `Name`, `LongName`, record number of its parent, and the record numbers of its placement and its shape if it has them. A storey also has its `Elevation`, if given, in the file's length unit.

Spatial elements are `IFCSITE`, `IFCBUILDING`, `IFCBUILDINGSTOREY` and `IFCSPACE`, and in IFC4X3 also `IFCFACILITY`, `IFCBRIDGE`, `IFCROAD`, `IFCRAILWAY`, `IFCMARINEFACILITY`, `IFCBRIDGEPART`, `IFCROADPART`, `IFCRAILWAYPART`, `IFCMARINEPART` and `IFCFACILITYPARTCOMMON`. `IFCRELAGGREGATES` also ties roofs to slabs and stairs to flights, so skip what isn't in this list.

Positions of the attributes, counted from 1. They are the same in all three versions:

| Record | Positions |
|---|---|
| Any spatial element | 1 GlobalId, 3 Name, 6 ObjectPlacement, 7 Representation, 8 LongName |
| `IFCBUILDINGSTOREY` | 10 Elevation |
| `IFCPROJECT` | 1 GlobalId, 3 Name, 6 LongName, 8 RepresentationContexts, 9 UnitsInContext |
| `IFCRELAGGREGATES` | 5 RelatingObject, 6 RelatedObjects |
| `IFCUNITASSIGNMENT` | 1 Units |
| `IFCSIUNIT` | 1 Dimensions (written `*`), 2 UnitType, 3 Prefix, 4 Name |
| `IFCCONVERSIONBASEDUNIT` | 1 Dimensions, 2 UnitType, 3 Name, 4 ConversionFactor |
| `IFCMEASUREWITHUNIT` | 1 ValueComponent, 2 UnitComponent |

Things to get right:

- Never guess a unit. A project without a length unit is an error. A project without an angle unit is fine, and says so in the result.
- A foot is a conversion-based unit whose factor points at another unit, which may have a prefix (25.4 millimetres) or be conversion-based itself. Take the number from the file, not from the name: the US survey foot and the international foot differ. Stop at loops.
- The file is not to be trusted. References can be missing, point at the wrong kind of record, or go round in circles, and a record can be shorter than the table says. Each is an error with the record number, never a trap. An element with two parents is an error too.
- Some programs write a whole number where the standard wants a real, such as `3000` for `3000.`. Accept both.
- A storey can hold storeys, a space can hold spaces, and a space can hang straight on a site. Keep the tree as the file has it.
- `Name`, `LongName` and `Elevation` may be `$`. That is "not given", which is different from an empty text or 0.
- Time must stay in step with the size of the file, also for a building with 100,000 rooms. `ids_of_type` walks the whole file each time, so don't call it per element.

## Leave alone

- `step.blood`, `lib.blood` and `README.md`. Three other jobs run beside this one.
- Placements and shapes (A-15 and A-18), and where the building stands on the map (A-16).
- Walls, doors and stairs, property sets, quantities, and `IFCRELCONTAINEDINSPATIALSTRUCTURE`.
- Judging floor names or sorting floors. That is for a later job.
- A comparison against Rust. This job isn't scored.

## Done when

- Made-up files give the right tree, names and units for: a house in millimetres (IFC2X3), a school in feet built on a prefixed unit (IFC4), and a bridge with parts in metres (IFC4X3).
- Names in Japanese and German come through unchanged.
- Each damaged file above has a test for its error.
- A made-up file with 100,000 rooms takes at most 12 times as long as one with 10,000.
- The tree and the unit sizes of the three files agree with IfcOpenShell. Say in the PR which version. It may be installed in the agent's own cloud workspace for this check, and never becomes part of the repository.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- `StepFile` or another public name in `step.blood` would have to change.
