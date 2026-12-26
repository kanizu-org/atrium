# Tried on real files

`ifc-to-geojson` was run on 2026-12-26 on 32 openly licensed building models with rooms, and compared with IfcOpenShell 0.9.0. No model is in this repository: each row says where its file comes from.

**Result:** 30 of 32 files are read. In all 30 the floors, their heights, the room names and the floor of each room are right. 1,188 of 1,195 rooms get an outline, and every one is right: the corners to under 1 mm, which is the grid that the program joins them on, and arcs to the 1 cm that it allows. The program lists the other 7 rooms with the reason. 92 of 109 floors get an outline, 83 from their slabs and 9 from their rooms. The other 17 have neither. All 1,280 outlines are valid in Shapely.

| Model | Written by | Schema | Rooms | With outline | Why not the rest |
|---|---|---|---:|---:|---|
| `Simple-Scene/Building-Architecture.ifc`, three files ¹ | SketchUp 2026 | IFC2X3, IFC4, IFC4X3 | 2 each | 2 each | |
| `FM_ARC_DigitalHub_v1.ifc` ² | Revit 2019 | IFC4 | 64 | 61 | 3 advanced breps (A-30) |
| `FM_ARC_DigitalHub_with_SB_v1.ifc` ² | Revit 2019 | IFC4 | 59 | 59 | |
| `DigitalHub_FM-ARC_v2.ifc` ² | Revit 2019 | IFC4 | 64 | 64 | |
| `4351.ifc` ³ | Revit 2011 | IFC2X3 | 6 | 6 | |
| `revit_quantities.ifc` ³ | Revit 2008 | IFC2X3 | 7 | 7 | |
| `TST.ifc` ³ | Revit 2013 | IFC2X3 | 1 | 1 | |
| `ifc4rac_basic_sample_project.ifc` ³ | Revit 2014 | IFC4 | 14 | 14 | |
| `Duplex_A_20110907.ifc` ⁴ | Revit 2011 | IFC2X3 | 21 | 21 | |
| `Duplex_MEP_20110907.ifc` ⁴ | Revit MEP 2011 | IFC2X3 | 42 | 42 | |
| `Duplex_M_20111024_ROOMS_AND_SPACES.ifc` ⁴ | Revit MEP 2011 | IFC2X3 | 37 | 37 | |
| `Duplex_Electrical_20121207.ifc` ⁴ | Revit 2013 | IFC2X3 | 1 | 1 | |
| `AdvancedProject.ifc` ⁵ | Revit 2021 | IFC2X3 | 8 | 8 | |
| `LargeBuilding.ifc` ⁵ | Revit 2021 | IFC2X3 | 8 | 8 | |
| `TallBuilding.ifc` ⁵ | Revit 2021 | IFC2X3 | 3 | 3 | |
| `AC-20-Smiley-West-10-Bldg.ifc` ⁶ | ArchiCAD 20 | IFC4 | 140 | 140 | |
| `AC20-Institute-Var-2.ifc` ⁶ | ArchiCAD 20 | IFC4 | 82 | 82 | |
| `AC11-Institute-Var-2-IFC.ifc` ³ | ArchiCAD 11 | IFC2X3 | 82 | 82 | |
| `AC11-FZK-Haus-IFC.ifc` ³ | ArchiCAD 11 | IFC2X3 | 7 | 7 | |
| `AC90R1-Jasmin-Sun-105-2x3.ifc` ³ | ArchiCAD 9 | IFC2X3 | 10 | 10 | |
| `AC90R1-niedriha-V2-2x3.ifc` ³ | ArchiCAD 9 | IFC2X3 | 19 | 19 | |
| `AC9R1-Haus-G-H-Ver2-2x3.ifc` ³ | ArchiCAD 9 | IFC2X3 | 26 | 26 | |
| `HITOS_070308.ifc` ³ | ArchiCAD 11 | IFC2X3 | 243 | 243 | |
| `export1.ifc` ³ | ArchiCAD 14 | IFC2X3 | 2 | 2 | |
| `IFC Schependomlaan.ifc` ⁷ | ArchiCAD 18 | IFC2X3 | 100 | 100 | |
| `ARK_NordicLCA_Housing_Timber_As-built_Archicad.ifc` ⁸ | ArchiCAD 27 | IFC4 | 135 | 135 | |
| `example.ifc` ³ | IFC Engine | IFC2X3 | 4 | 4 | |
| `Paolo.ifc` ³ | by hand | IFC2X3 | 4 | 0 | no shapes in the file |
| `ADT-FZK-Haus-2005-2006.ifc` ³ | Architectural Desktop | IFC2X | | | schema from 2001, refused |
| `ifc4.ifc` ³ | IFC Engine | IFC4RC4 | | | draft of IFC4, refused |

Sources and licences:

1. [buildingSMART/Sample-Test-Files](https://github.com/buildingSMART/Sample-Test-Files) at `5030f65`, CC BY 4.0.
2. [RWTH-E3D/DigitalHub](https://github.com/RWTH-E3D/DigitalHub) at `36565d5`, MIT.
3. [opensourceBIM/TestFiles](https://github.com/opensourceBIM/TestFiles) at `2fdf948`, GPL 3.0 or later.
4. [buildingsmart-community/Community-Sample-Test-Files](https://github.com/buildingsmart-community/Community-Sample-Test-Files), Duplex Apartment, CC BY 4.0.
5. [andrewisen/bim-whale-ifc-samples](https://github.com/andrewisen/bim-whale-ifc-samples) at `595fa90`, MIT.
6. Institute for Automation and Applied Informatics (IAI) / Karlsruhe Institute of Technology (KIT), for unrestricted use, from [marwiss/IFC-Examples](https://github.com/marwiss/IFC-Examples) at `c7c8a99`.
7. [openBIMstandards/Archive-DataSetSchependomlaan](https://github.com/openBIMstandards/Archive-DataSetSchependomlaan) at `e6971d8`, CC BY 4.0.
8. BIM4LCA BIM Files © 2024 by Nordic Innovation, CC BY-SA 4.0, from the same mirror as 6.

## How it was compared

- **Outlines from a solid or a mesh:** every triangle of IfcOpenShell's mesh, dropped to the floor and joined by Shapely. **From a footprint:** the curves in the file, placed with IfcOpenShell's transforms. 35 footprints of the Smiley West model leave out a door recess that the solid has. That is how the file has them, so they count as right. In 6 of the 758 outlines from solids and meshes, the triangles leave thin gaps or cut a small arc short by up to 17 cm. There the curves in the file agree with the program.
- **Floors:** IfcOpenShell's slabs without their openings, seen from above and joined by Shapely, or the rooms joined. 91 of 92 are the same. In the last, HITOS's foundations, IfcOpenShell fills a notch of 2.45 by 1.08 m that the slab's line in the file has.
- **Stairwells and shafts:** 75 openings are cut out of 28 floors, in 11 of the models. The same rule, worked out by a second program with IfcOpenShell's shapes and Shapely, gives the same openings and the same floors, but for one floor in both files of the first DigitalHub version. There the 2 slabs that Atrium doesn't read would cover another 0.51 m².
- **Joining:** against the outlines before joining, no corner moves by more than 0.72 mm. In three rooms of HITOS a spike or gap that is narrower than the grid is gone.
- **Areas on the map:** the program placed the rooms on a UTM grid, and PROJ 9.8.1 took them back. `--rough` was compared the same way, on the 20 files that have rooms from solids and a site latitude and longitude.
- **Files without rooms:** another 190 IFC files from the same sources, for floors and damage. All are read apart from files in an older schema, a few that are cut off or broken on purpose, one without a length unit and one with `IFCRIGIDOPERATION`.

## Time and memory

On a cloud machine with 4 cores, of which the program uses one:

| File | Size | Rooms | Time | Memory |
|---|---:|---:|---:|---:|
| `HITOS_070308.ifc` | 64 MB | 243 | 0.9 s | 811 MB |
| `IFC Schependomlaan.ifc` | 49 MB | 100 | 0.6 s | 520 MB |
| `AdvancedProject.ifc` | 44 MB | 8 | 0.6 s | 552 MB |

Memory is 10 to 13 times the size of the file, because the whole file is held as records.

## What to know about real files

- **A floor's outline is not the whole truth.** Its property `outline` says what it is made of, and the program repeats it on stderr. With `slabs`, stairwells and shafts are cut out where the file has an opening for them. Some files draw a stair without one, and then the floor covers it. With `rooms`, the outer walls are missing, so it ends at the inside of the facade. The walls between the rooms are closed up to 0.6 m, or the width that `--close-gaps` gives. That counts for 9 floors in 5 of these models.
- **Some slabs are cut in a way that isn't read.** 2 slabs in both files of the first DigitalHub version are an `IFCBOOLEANRESULT`. Others cover the same place but for 0.51 m². The program lists them.
- **Few say where they are.** Only 4 of the 32 have a map conversion, and one of those puts the building at 0, 0 of its grid. The program warns about that. The rest need `--rough` or `--similarity`.
- **Old Japanese files have garbled names.** Some programs wrote the bytes of Shift-JIS into escapes that the standard defines as Latin-1, and old versions of BIMserver put a byte order mark into every character. The program reads both, the first only if the whole file is written that way, and says so. The same source ³ as `example.ifc` has six such files, from ArchiCAD, Revit and Vectorworks, each with a good export of the same model beside it. All names in the six are now the same as in the good export, but for two that are damaged there too.
- **Names in Latin-1 stay as they are.** Of the other 687 IFC files in all these sources, 45 have such names, and none is taken for another encoding. Names in GBK, Big5, EUC-JP or Korean code pages aren't put right.
