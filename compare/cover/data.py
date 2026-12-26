#!/usr/bin/env python3
"""Real and made-up maps for areas that should fit together. DATA.md says what they are.

    python3 compare/cover/data.py                 # lists the names
    python3 compare/cover/data.py provinces       # writes build/provinces.txt and says what GEOS sees
    python3 compare/cover/data.py parcels 40000   # made up: 40,000 plots of 25 m

Downloads go to the git-ignored build folder and are never stored in the repository.
"""
import hashlib
import json
import math
import sys
import urllib.parse
import urllib.request
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
BUILD = HERE / "build"
AGENT = "atrium-compare/1.0"

NATURAL_EARTH = "https://raw.githubusercontent.com/nvkelso/natural-earth-vector/f1890d9f152c896d250a77557a5751a93d494776/geojson/"
DEGREE_CELL = 1e-6
MILLIMETRE = 1e-3
# name: (file, SHA-256, the max_gap that suits it: about 100 m)
NATURAL = {
    "provinces": ("ne_10m_admin_1_states_provinces.geojson", "22d0e3ad85eb3e27f17cabf8ba2d50e554fbc27a87796ff891d958185da62fb5", 1000),
    "urban": ("ne_10m_urban_areas.geojson", "5136ffd816a9b28c0f295e6797b4c03eaa421be80d78b90f542db4a932dd4497", 1000),
}

def rounded(value, origin, cell):
    """As `to_grid` in SPEC.md does it."""
    return math.floor((value - origin) / cell + 0.5)


# ------------------------------------------------------------------------------------ the one format


def write_map(path, areas, notes=()):
    """`areas` are lists of rings of corners in whole numbers."""
    with open(path, "w") as out:
        for note in notes:
            print("#", note, file=out)
        for rings in areas:
            print("area", file=out)
            for ring in rings:
                print("ring", *(c for corner in ring for c in corner), file=out)


def fetch(url, path, body=None):
    if not path.exists():
        path.parent.mkdir(parents=True, exist_ok=True)
        request = urllib.request.Request(url, data=body, headers={"User-Agent": AGENT})
        with urllib.request.urlopen(request, timeout=300) as answer:
            path.write_bytes(answer.read())
    return path.read_bytes()


def clean_ring(ring):
    """Without corners that repeat the one before, and without the last when it repeats the first."""
    kept = [p for i, p in enumerate(ring) if p != ring[i - 1]]
    return kept if len(kept) >= 3 else None


# ---------------------------------------------------------------------------------------- the maps


def natural_earth(name):
    file, wanted, max_gap = NATURAL[name]
    data = fetch(NATURAL_EARTH + file, BUILD / file)
    found = hashlib.sha256(data).hexdigest()
    if wanted != found:
        sys.exit(f"{file} has the SHA-256 {found} and not {wanted}")
    areas = []
    for feature in json.loads(data)["features"]:
        shape = feature["geometry"]
        polygons = {"Polygon": lambda c: [c], "MultiPolygon": lambda c: c}[shape["type"]](shape["coordinates"])
        rings = [[(rounded(x, 0, DEGREE_CELL), rounded(y, 0, DEGREE_CELL)) for x, y, *_ in ring] for polygon in polygons for ring in polygon]
        areas.append([ring for ring in map(clean_ring, rings) if ring])
    return {name: ([rings for rings in areas if rings], max_gap)}


def simplified_provinces():
    """The provinces after someone made each one simpler on its own, by about a kilometre. That is
    how most maps with overlaps and slivers come about."""
    import shapely

    areas = []
    for rings in natural_earth("provinces")["provinces"][0]:
        shapes = shapely.simplify([shapely.LinearRing(ring) for ring in rings], 10_000, preserve_topology=True)
        fewer = [clean_ring([(int(x), int(y)) for x, y in shape.coords[:-1]]) for shape in shapes]
        areas.append([new or old for new, old in zip(fewer, rings)])
    return {"provinces-simplified": (areas, 5000)}


class Random:
    """SplitMix64, the same as in the test files."""

    def __init__(self, seed):
        self.state = seed

    def below(self, n):
        mask = 2**64 - 1
        self.state = (self.state + 0x9E3779B97F4A7C15) & mask
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & mask
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
        return (z ^ (z >> 31)) % n


def made_up_parcels(count, seed=1, side=25_000, error=20):
    """`count` square plots of `side` units in rows, as if each was measured on its own: every corner
    of every plot is off by up to `error` in x and y. A corner between plots is in four places."""
    r = Random(seed)
    across = math.isqrt(max(count - 1, 0)) + 1
    off = lambda: r.below(2 * error + 1) - error
    areas = []
    for i in range(count):
        x, y = i % across * side, i // across * side
        ring = []
        for dx, dy in ((0, 0), (side, 0), (side, side), (0, side)):
            px = x + dx + off()
            ring.append((px, y + dy + off()))
        areas.append([ring])
    return areas


def load(name, *numbers):
    """{name: (areas, max_gap)}. A building gives one map for each level."""
    if name in NATURAL:
        return natural_earth(name)
    if name == "provinces-simplified":
        return simplified_provinces()
    if name in BUILDINGS:
        return buildings(name)
    if name == "parcels":
        count = int(numbers[0]) if numbers else 40_000
        return {f"parcels-{count}": (made_up_parcels(count), 100)}
    sys.exit(f"no map is called {name}. There are {', '.join([*NATURAL, "provinces-simplified", *BUILDINGS, 'parcels N'])}")


# ----------------------------------------------------------------------------------- what GEOS sees


def what_geos_sees(areas, max_gap):
    import numpy as np
    import shapely

    shapes = np.array([shapely.make_valid(shapely.union_all([shapely.Polygon()]) if not rings else whole(rings)) for rings in areas])
    shapes = np.array([shapely.multipolygons([p for p in shapely.get_parts(shapely.get_parts(s)) if p.geom_type == "Polygon"]) for s in shapes])
    broken = sum(not whole(rings).is_valid for rings in areas)
    print(f"  {len(areas)} areas, {sum(len(rings) for rings in areas)} rings, {sum(len(r) for rings in areas for r in rings)} corners. {broken} areas aren't valid shapes on the grid")
    edges = shapely.coverage_invalid_edges(shapes)
    with_gaps = shapely.coverage_invalid_edges(shapes, gap_width=max_gap)
    print(f"  coverage_is_valid: {shapely.coverage_is_valid(shapes)}")
    print(f"  coverage_invalid_edges: {sum(not e.is_empty for e in edges)} areas have a border that overlaps or doesn't match, and {sum(not e.is_empty for e in with_gaps)} with gap_width={max_gap}")
    pairs = shapely.STRtree(shapes).query(shapes, predicate="intersects")
    pairs = pairs[:, pairs[0] < pairs[1]]
    parts = shapely.intersection(shapes[pairs[0]], shapes[pairs[1]])
    surfaces = shapely.area(parts)
    pieces = [p for part in parts[surfaces > 0] for p in shapely.get_parts(part) if p.area > 0]
    print(f"  overlaps: {int((surfaces > 0).sum())} pairs of areas, in {len(pieces)} places, with {sum(p.area for p in pieces):.0f} square units together")
    joined = shapely.union_all(shapes)
    holes = [shapely.Polygon(ring) for part in shapely.get_parts(joined) for ring in part.interiors]
    narrow = [h for h in holes if shapely.buffer(h, -max_gap / 2, quad_segs=16).is_empty]
    print(f"  holes in all areas together: {len(holes)}, of which {len(narrow)} are at most {max_gap} wide")


def whole(rings):
    """The ground inside an odd number of rings."""
    import shapely

    shapes = [shapely.make_valid(shapely.Polygon(ring)) for ring in rings]
    if len(rings) == 1:
        return shapely.Polygon(rings[0])
    big = max(shapes, key=lambda s: s.area)
    if all(big.contains(s) for s in shapes if s is not big):
        return shapely.Polygon(rings[shapes.index(big)], [r for r, s in zip(rings, shapes) if s is not big])
    return shapely.symmetric_difference_all(shapes)


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    if len(sys.argv) < 2:
        print("maps:", ", ".join([*NATURAL, "provinces-simplified", *BUILDINGS, "parcels N"]))
        sys.exit()
    for name, (areas, max_gap) in load(*sys.argv[1:]).items():
        path = BUILD / f"{name}.txt"
        path.parent.mkdir(exist_ok=True)
        write_map(path, areas, [name])
        print(f"{path.relative_to(HERE.parent.parent)}, SHA-256 {hashlib.sha256(path.read_bytes()).hexdigest()}")
        what_geos_sees(areas, max_gap)
