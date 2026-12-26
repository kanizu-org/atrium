---
id: A-39
title: Floors made from rooms have no gaps at the walls
status: claimed
waits_on: A-37, A-38
agent: Claude Code, 2026-12-26T10:43Z
---

# A-39: Close the gaps at the walls

Waits for A-37 and A-38. It changes the same files as A-37, and shares some with A-33, A-36 and A-40. Run one of these five at a time.

## Why

Checked at `8d05120`: a floor without slabs is made from its rooms, and every wall between them is a gap. Models of pipes, ducts or electricity often have rooms and no slabs, and no walls to fill the gaps with either. What people want to see is one floor.

## Do

1. In `packages/atrium/outlines.blood`, after the rooms of a floor are joined, close the gaps: grow the outline by half a width and shrink it by the same, with A-38 and mitred corners. The caller gives the width in metres, and 0 leaves the gaps.
2. In the program, `--close-gaps <METRES>`, with 0.6 unless the user says otherwise. That is wider than nearly all walls and narrower than a light shaft that matters. Say so in the help.
3. A floor that is made this way gets a property `gaps_closed_m`. `outline` stays `rooms`.
4. The notes on stderr and the doc comments say what is still not true of such a floor: its outer walls are missing, so it ends at the inside of the facade.

Things to get right:

- Join and close in one step on the grid, so that corners move only once.
- Closing can only add. Every room has to lie inside the closed floor, to the grid size.
- Mitred corners beyond the limit are cut off, which can leave a small notch beside a round room. State the limit.
- Two wings that stand closer than the width grow together, and a hall that is narrower fills up. The help says so.
- Floors made from slabs or from a shape of their own never get closed.

## Reference values

Areas in m², made with IfcOpenShell 0.9.0 and Shapely 2.2.0 from the rooms alone, with a mitre limit of 5. These models have slabs, so test the function on their rooms and not the program.

| Model | Floor | Rooms joined | Closed at 0.3 m | Closed at 0.6 m | Slabs, for comparison |
|---|---|---:|---:|---:|---:|
| `Institute.ifc` | Erdgeschoss | 455.8 | 489.4 | 493.6 | 537.0 |
| `Institute.ifc` | 1. Obergeschoss | 441.6 | 479.9 | 482.8 | 544.0 |
| `SmileyWest.ifc` | EG | 447.6 | 460.6 | 485.8 | 617.4 |
| `LargeBuilding.ifc` | Level 1 | 299.5 | 308.9 | 308.9 | 308.9 |

## Leave alone

- Filling the gaps with the shapes of walls and columns, and adding the outer walls.
- Outlines of rooms.

## Done when

- Made-up floors, worked out by hand, cover two rooms with a wall between, rooms around a courtyard that is wider and one that is narrower than the width, a round room, and width 0.
- The reference values match to 0.1 m², or you have found out which is right.
- With `--close-gaps 0` the output is the same to the last byte as before.
- Every polygon in the output is valid in Shapely, and covers its rooms.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- Closing should be off unless the user asks for it.
