#!/usr/bin/env python3
"""Cleans a map with GEOS and compares what comes out of it, of Blood and of plain Rust.

    python3 compare/cover/geos.py set MAP.txt MAX_GAP SET.txt
    python3 compare/cover/geos.py SET.txt RESULT.txt [SNAP...]

MAP.txt is a map as `data.py` writes it. The first call turns it into the form that `show` reads,
with the rule `Smallest`. RESULT.txt is what `show` printed for it. GEOS runs once with the
snapping distance that it chooses and once for each SNAP, through Shapely.
All get the same measures:

    lost      areas that had a surface and have none afterwards
    moved     how far the farthest corner that came out lies from the border its area had
    far       areas with a corner that lies farther from there than twice the widest gap allowed
    overlap   surface that two areas still share
    slivers   gaps between areas that are left and no wider than allowed
"""
import sys
import time

import numpy as np
import shapely


def write_set(path, max_gap, to):
    corners, ring_ends, area_ends = [], [], []
    for line in open(path):
        words = line.split()
        if words and words[0] == "area":
            area_ends.append(len(ring_ends))
        elif words and words[0] == "ring":
            corners.extend(words[1:])
            ring_ends.append(len(corners) // 2)
            area_ends[-1] = len(ring_ends)
    numbers = [max_gap, 1, len(corners) // 2, len(ring_ends), len(area_ends), *corners, *ring_ends, *area_ends]
    with open(to, "w") as out:
        print(*numbers, file=out)


def read_map(path):
    numbers = np.array(open(path).read().split(), dtype=np.int64)
    max_gap, rule, count, rings, areas = numbers[:5]
    points = numbers[5 : 5 + 2 * count].reshape(-1, 2)
    ring_ends = numbers[5 + 2 * count : 5 + 2 * count + rings]
    area_ends = numbers[5 + 2 * count + rings : 5 + 2 * count + rings + areas]
    return int(max_gap), int(rule), shapes(points, ring_ends, area_ends)


def read_result(path):
    found = {}
    for line in open(path):
        name, _, rest = line.partition(" ")
        if name.strip() in ("points", "ring_ends", "area_ends"):
            found[name.strip()] = np.array(rest.split(), dtype=np.int64)
    return shapes(found["points"].reshape(-1, 2), found["ring_ends"], found["area_ends"])


def shapes(points, ring_ends, area_ends):
    """One shape for each area: a place is inside when an odd number of its rings hold it."""
    out, ring_start, point_start = [], 0, 0
    for area_end in area_ends:
        whole = None
        rings = []
        for end in ring_ends[ring_start:area_end]:
            rings.append(points[point_start:end])
            point_start = end
        ring_start = area_end
        parts = [shapely.make_valid(shapely.polygons(r)) for r in rings if len(r) >= 3]
        parts.sort(key=lambda p: -p.area)
        for part in parts:
            whole = part if whole is None else shapely.symmetric_difference(whole, part)
        whole = shapely.Polygon() if whole is None else whole
        if whole.geom_type == "GeometryCollection":
            whole = shapely.union_all([p for p in whole.geoms if p.geom_type in ("Polygon", "MultiPolygon")])
        out.append(whole)
    return np.array(out, dtype=object)


def measures(before, after, max_gap):
    had, has = shapely.area(before), shapely.area(after)
    lost = int(((had > 0) & (has <= 0)).sum())
    corners, owner = shapely.get_coordinates(after, return_index=True)
    borders = shapely.boundary(before)
    shapely.prepare(borders)
    ways = shapely.distance(shapely.points(corners), borders[owner])
    moved = float(ways.max())
    far = len(np.unique(owner[ways > 2 * max_gap]))
    tree = shapely.STRtree(after)
    a, b = tree.query(after, predicate="intersects")
    a, b = a[a < b], b[a < b]
    overlap = float(shapely.area(shapely.intersection(after[a], after[b])).sum())
    joined = shapely.union_all(after)
    holes = [shapely.Polygon(r) for p in shapely.get_parts(joined) for r in p.interiors]
    slivers = 0
    for hole in holes:
        if 2 * shapely.length(shapely.maximum_inscribed_circle(hole, tolerance=max(0.25, max_gap / 100))) <= max_gap:
            slivers += 1
    return f"lost {lost:6}   moved {moved:12.1f}   far {far:6}   overlap {overlap:14.1f}   slivers {slivers:6}"


def main():
    if sys.argv[1] == "set":
        return write_set(*sys.argv[2:])
    max_gap, rule, before = read_map(sys.argv[1])
    print(f"{'Blood and Rust':24} {'':10} {measures(before, read_result(sys.argv[2]), max_gap)}")
    strategy = ["min_index", "min_area", "max_area"][rule]
    for snap in [-1.0, *map(float, sys.argv[3:])]:
        times = []
        for _ in range(3):
            start = time.perf_counter()
            after = shapely.coverage_clean(before, gap_width=max_gap, snapping_distance=snap, merge_strategy=strategy)
            times.append(time.perf_counter() - start)
            if times[0] > 20:
                break
        name = "GEOS, its own choice" if snap < 0 else f"GEOS, snapping {snap:g}"
        print(f"{name:24} {min(times):8.3f} s {measures(before, np.asarray(after, dtype=object), max_gap)}", flush=True)


if __name__ == "__main__":
    main()
