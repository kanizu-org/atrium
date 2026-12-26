---
id: A-41
title: fibrin turns outlines into 3D models that any viewer opens
status: claimed
waits_on:
agent: Claude Code, 2026-12-26T10:43Z
---

# A-41: Extrude outlines and write glTF

New files only, so it can run beside every other job.

## Why

Checked at `8d05120`: `fibrin` cuts a polygon with holes into triangles and stops there. The README plans walls and roofs on top of that, and glTF, the format that web viewers, game engines, Blender and Windows open without a plugin. With both, a building footprint with a height or a floor plan becomes a model that anyone can look at.

## Do

1. **Extrude** in new files `packages/fibrin/extrude.blood` and `extrude_tests.blood`. A public function takes one polygon in the form that `triangulate` takes, a bottom and a top height, and a factor that turns grid steps into metres. It gives a closed solid: positions, normals and triangles.
2. **Write** in new files `packages/fibrin/glb.blood` and `glb_tests.blood`. A function takes named parts, each with a mesh, a colour with transparency, and extra properties, and gives the bytes of a binary glTF 2.0 file.
3. **A picture to check.** A small example program in `tools/`, named by what it does, that writes a made-up floor of a few rooms with its slab. Its output doesn't go into the repository.

Things to get right:

- **Precision.** glTF has 32-bit floats, and a map coordinate of 500,000 m keeps only 3 cm. So take an origin off first, near the middle of all parts, and give it back to the caller. Write it into `asset.extras` too.
- **Axes.** glTF has Y up and is right-handed: x to x, height to y, and y to minus z. Metres.
- Triangles go counter-clockwise seen from outside, also on the walls of holes and on the underside.
- Walls are flat-shaded, so corners aren't shared between faces with different normals.
- Every edge of the solid belongs to exactly two triangles, once the corners in one place are counted as one. `triangulate` adds no corners, so walls and lids fit.
- In the file: chunks and views start at multiples of 4, JSON is padded with blanks and the binary part with zeros, positions have `min` and `max`, indexes are `u32`, and the header's length is that of the whole file. No list may be empty, since glTF forbids it.
- Names and properties can hold any character, so quotes and control characters have to be escaped. Numbers must be finite.
- A top that isn't above the bottom is an error.

The specification is ISO/IEC 12113 (glTF 2.0) of the Khronos Group.

## Leave alone

- `triangulate.blood`. If it needs a change, say so in the PR.
- Textures, sloped roofs, openings in walls, 3D Tiles, compression, and reading glTF.
- A program from IFC to glTF. It can follow once this is in.

## Done when

- Tests by hand cover a box, an L, and a square with a hole: every corner, normal and triangle, the volume, and the bytes of the file for the box.
- For 1,000 made-up polygons with holes, the solid is closed, its volume is area times height to 1 part in 10⁶, and all normals point outwards.
- A script of your own in Python, outside the repository, reads the files by the specification and checks header, chunks, accessors, `min` and `max`, and indexes. The official validator can't run without the internet, so the PR says that it wasn't used.
- 10,000 boxes in one file: state time and size.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- One part for each room makes files that are too large or slow, and parts should be merged.
