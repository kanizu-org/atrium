#!/usr/bin/env python3
"""The referee for areas that should fit together. It knows SPEC.md and none of the versions.

    python3 compare/cover/check.py          # proves that the referee accepts good results and refuses spoiled ones
    python3 compare/cover/check.py IN OUT MAX_GAP RULE   # referees two files, see DATA.md for their form

Two ways to judge a result:

- `check` tests what SPEC.md promises, on the result itself: exactly where it can (whole numbers and
  fractions), and with Shapely for widths and distances. It works for any size.
- `reference_clean` does the whole method again, slowly and simply, with fractions. `check` compares
  with it when the input is small enough, or when asked with `deep=True`.
"""
import math
import random
import sys
from collections import defaultdict
from fractions import Fraction
from functools import cmp_to_key
from pathlib import Path
from typing import NamedTuple

import numpy as np
import shapely

FAR = 500_000_000
RULES = ("First", "Smallest", "Largest")
SMALL = 400  # Up to this many edges, everything is compared with everything.
DEEP = 400_000  # Up to this many corners, `check` also does the whole method again.
HAIR = 0.0015  # So much farther from the border than half of max_gap, floats may decide either way.


class Options(NamedTuple):
    max_gap: int
    overlaps: str = "First"


class Problem(NamedTuple):
    kind: str
    areas: tuple
    double_area: int
    at: tuple
    given_to: tuple = ()


class Cover(NamedTuple):
    points: list
    ring_ends: list
    area_ends: list
    problems: list


class Refused(Exception):
    """What is wrong with a result."""


def need(ok, *words):
    if not ok:
        raise Refused(" ".join(map(str, words)))


# ------------------------------------------------------------------------------------- small sums


def turn(a, b, c):
    return (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])


def double_area(ring):
    return sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:] + ring[:1]))


def spans(ends):
    return zip([0, *ends], ends)


def nested(points, ring_ends, area_ends):
    """The flat lists as areas of rings of corners."""
    rings = [list(map(tuple, points[a:b])) for a, b in spans(ring_ends)]
    return [rings[a:b] for a, b in spans(area_ends)]


def flat(areas):
    points, ring_ends, area_ends = [], [], []
    for rings in areas:
        for ring in rings:
            points += ring
            ring_ends.append(len(points))
        area_ends.append(len(ring_ends))
    return points, ring_ends, area_ends


def ring_edges(ring):
    return zip(ring, ring[1:] + ring[:1])


def in_order(ring):
    """The same ring from its lowest corner on."""
    i = ring.index(min(ring))
    return ring[i:] + ring[:i]


def holds(rings, p):
    """Whether p is inside an odd number of rings. Exact. p must not lie on an edge."""
    x, y = p
    odd = False
    for ring in rings:
        for (ax, ay), (bx, by) in ring_edges(ring):
            if (ay > y) != (by > y):
                side = (bx - ax) * (y - ay) - (x - ax) * (by - ay)
                if (side > 0) == (by > ay):
                    odd = not odd
    return odd


def beside_middle(a, b):
    """A place a hair to the left of the middle of the edge from a to b, closer than anything else
    on the grid can be: every other corner or edge is farther than 1 / 2^70."""
    hair = Fraction(1, 2**100)
    return (Fraction(a[0] + b[0], 2) - hair * (b[1] - a[1]), Fraction(a[1] + b[1], 2) + hair * (b[0] - a[0]))


def far_from(p, a, b, distance):
    """Whether p is farther than `distance` from the edge from a to b. Exact."""
    dx, dy, px, py = b[0] - a[0], b[1] - a[1], p[0] - a[0], p[1] - a[1]
    along, length2 = px * dx + py * dy, dx * dx + dy * dy
    if along <= 0:
        return px * px + py * py > distance**2
    if along >= length2:
        return (p[0] - b[0]) ** 2 + (p[1] - b[1]) ** 2 > distance**2
    return (px * dy - py * dx) ** 2 > distance**2 * length2


def cross_inside(a, b, c, d):
    """Whether two edges cross at a place that is a corner of neither."""
    if turn(a, b, c) * turn(a, b, d) >= 0:
        return False
    return turn(c, d, a) * turn(c, d, b) < 0


def on_edge(p, a, b):
    """Whether p lies on the edge from a to b, but not at its ends."""
    if p in (a, b) or turn(a, b, p):
        return False
    return min(a[0], b[0]) <= p[0] <= max(a[0], b[0]) and min(a[1], b[1]) <= p[1] <= max(a[1], b[1])


def near_pairs(edges, others, reach):
    """Pairs (i, j) of an edge and another edge or point that may be closer than `reach`."""
    if len(edges) <= SMALL and len(others) <= 4 * SMALL:
        return [(i, j) for i in range(len(edges)) for j in range(len(others))]
    if not edges or not others:
        return []
    lines = shapely.linestrings(np.array(edges, dtype=float))
    others = np.array(others, dtype=float)
    shapes = shapely.linestrings(others) if others.ndim == 3 else shapely.points(others)
    found = shapely.STRtree(lines).query(shapes, predicate="dwithin", distance=reach)
    return list(zip(found[1].tolist(), found[0].tolist()))


# ------------------------------------------------------------------------- step 1, slow and simple


def rounded_crossing(a, b, c, d):
    """Where two edges cross, moved to the nearest whole numbers. Halves go up."""
    u, v = turn(c, d, a), turn(c, d, b)
    down = 2 * (u - v)
    x = 2 * (a[0] * (u - v) + u * (b[0] - a[0])) + (u - v)
    y = 2 * (a[1] * (u - v) + u * (b[1] - a[1])) + (u - v)
    return (x // down, y // down)


def pass_through(a, b, node):
    """Where the edge from a to b runs through the pixel around a node: twice the middle of that
    stretch, 0 at a and 2 at b. None when it misses the pixel."""
    low, low_open, high, high_open = Fraction(0), False, Fraction(1), False
    for k in (0, 1):
        start, step = 2 * a[k], 2 * (b[k] - a[k])
        left, right = 2 * node[k] - 1, 2 * node[k] + 1  # The pixel is [left, right).
        if step == 0:
            if not left <= start < right:
                return None
            continue
        enter, enter_open = Fraction(left - start, step), False
        leave, leave_open = Fraction(right - start, step), True
        if step < 0:
            enter, enter_open, leave, leave_open = leave, leave_open, enter, enter_open
        if enter > low or (enter == low and enter_open):
            low, low_open = enter, enter_open
        if leave < high or (leave == high and leave_open):
            high, high_open = leave, leave_open
    if low > high or (low == high and (low_open or high_open)):
        return None
    return low + high


def snap(edges, corners=()):
    """For each edge, its chain of nodes. Edges are pairs of different corners, each once.
    `corners` are nodes too, also those that no edge has, like a ring that is one place."""
    return chains_of(edges, nodes_of(edges, corners))


def nodes_of(edges, corners):
    nodes = {p for edge in edges for p in edge} | set(corners)
    for i, j in near_pairs(edges, edges, 0.01):
        if i < j and cross_inside(*edges[i], *edges[j]):
            nodes.add(rounded_crossing(*edges[i], *edges[j]))
    return sorted(nodes)


def chains_of(edges, nodes):
    hits = defaultdict(list)
    for i, j in near_pairs(edges, nodes, 0.8):
        a, b = edges[i]
        n = nodes[j]
        if not (min(a[0], b[0]) - 1 <= n[0] <= max(a[0], b[0]) + 1 and min(a[1], b[1]) - 1 <= n[1] <= max(a[1], b[1]) + 1):
            continue
        if 5 * abs(turn(a, b, n)) > 4 * (abs(b[0] - a[0]) + abs(b[1] - a[1])):
            continue  # Farther away than a pixel reaches: |turn| <= (|dx| + |dy|) / 2 inside.
        where = pass_through(a, b, n)
        if where is not None:
            hits[i].append((where, n))
    return [[n for _, n in sorted(hits[i])] for i in range(len(edges))]


# ------------------------------------------------------------------------------- step 2: the pieces


class Piece(NamedTuple):
    rings: list  # The outer one first, each with the piece on its left.
    areas: frozenset


def around(directions):
    """Sorts neighbours by the direction from (0, 0), counter-clockwise."""

    def half(d):
        return 0 if d[1] > 0 or (d[1] == 0 and d[0] > 0) else 1

    def compare(d, e):
        if half(d) != half(e):
            return half(d) - half(e)
        cross = d[0] * e[1] - d[1] * e[0]
        return -1 if cross > 0 else (1 if cross < 0 else 0)

    return sorted(directions, key=cmp_to_key(compare))


def next_sides(sides):
    """For directed sides: the one that follows each when the ground on the left stays the same."""
    leaving = defaultdict(set)
    arriving = defaultdict(set)
    for a, b in sides:
        leaving[a].add(b)
        arriving[b].add(a)
    follow = {}
    for v in leaving:
        turns = around({(w[0] - v[0], w[1] - v[1]) for w in leaving[v] | arriving[v]})
        turns = [(v[0] + d[0], v[1] + d[1]) for d in turns]
        for i, u in enumerate(turns):
            if u in arriving[v]:
                # Clockwise from where it came.
                k = i - 1
                while turns[k] not in leaving[v]:
                    k -= 1
                follow[u, v] = (v, turns[k])
    return follow


def loops(sides):
    follow, seen, found = next_sides(sides), set(), []
    for side in sorted(follow):
        if side in seen:
            continue
        ring = []
        while side not in seen:
            seen.add(side)
            ring.append(side[0])
            side = follow[side]
        found.append(ring)
    return found


def pieces_of(borders):
    """The pieces that edges cut the plane into. `borders` gives the areas that each edge, with its
    lower end first, is a border of. The first piece is the endless one."""
    if not borders:
        return [Piece([], frozenset())]
    rings = loops([side for a, b in borders for side in ((a, b), (b, a))])
    ring_at = {side: i for i, ring in enumerate(rings) for side in ring_edges(ring)}
    outer = [double_area(ring) > 0 for ring in rings]
    # A ring that turns right is the outline of a group of edges, seen from the piece around it.
    # That piece also has the first edge to the left of the group's lowest corner.
    edges = sorted(borders)
    inside = list(range(len(rings)))
    lone = [i for i in range(len(rings)) if not outer[i]]
    corners = [min(rings[i]) for i in lone]
    if len(edges) > SMALL:
        west = min(a[0] for a, _ in edges) - 1.0
        rays = shapely.linestrings([[(west, y + 0.25), (x + 0.25, y + 0.25)] for x, y in corners])
        found = shapely.STRtree(shapely.linestrings(np.array(edges, dtype=float))).query(rays, predicate="dwithin", distance=0.5)
        near = defaultdict(list)
        for i, j in zip(*found.tolist()):
            near[i].append(edges[j])
    for k, (i, (x, y)) in enumerate(zip(lone, corners)):
        best = None
        for a, b in near[k] if len(edges) > SMALL else edges:
            if (a[1] > y) != (b[1] > y):
                slope = Fraction(b[0] - a[0], b[1] - a[1])
                place = (a[0] + (y - a[1]) * slope, slope)
                if place[0] < x and (best is None or place > best[0]):
                    best = (place, (a, b) if a[1] > b[1] else (b, a))
        inside[i] = -1 if best is None else ring_at[best[1]]

    def home(i):
        while i != -1 and inside[i] != i:
            i = inside[i]
        return i

    groups = defaultdict(list)
    for i, ring in enumerate(rings):
        groups[home(i)].append((not outer[i], ring))
    number = {i: k for k, i in enumerate([-1] + sorted(g for g in groups if g != -1))}
    touching = defaultdict(list)
    for (a, b), areas in borders.items():
        left, right = number[home(ring_at[a, b])], number[home(ring_at[b, a])]
        touching[left].append((right, areas))
        touching[right].append((left, areas))
    held, todo = {0: frozenset()}, [0]
    while todo:
        i = todo.pop()
        for j, areas in touching[i]:
            if j not in held:
                held[j] = held[i] ^ areas
                todo.append(j)
            assert held[j] == held[i] ^ areas, "an area's border isn't closed"
    result = [None] * len(number)
    for i, k in number.items():
        result[k] = Piece([ring for _, ring in sorted(groups[i])], held[k])
    return result


# --------------------------------------------------------------------------------- step 4: the gaps


def largest_circle(rings, narrow, wide, most_cells=3_000_000):
    """Looks for a place farther than `wide` from the border of a piece. Gives the distance of the
    best place it saw, and one that no place is beyond. Stops once that settles on which side of
    `narrow` and `wide` the best place is. (A negative buffer in GEOS would be quicker, but it
    simplifies the shape first and can be off by several per cent.)"""
    low = np.array([min(p[k] for p in rings[0]) for k in (0, 1)])
    ends = np.array([(a, b) for ring in rings for a, b in ring_edges(ring)]) - low
    a, step = ends[:, 0].astype(float), (ends[:, 1] - ends[:, 0]).astype(float)
    b, length = ends[:, 1].astype(float), (step**2).sum(axis=1)

    def signed(points):
        found = []
        for part in np.array_split(points, max(1, len(points) * len(a) // 4_000_000)):
            x, y = part[:, :1], part[:, 1:]
            px, py = x - a[:, 0], y - a[:, 1]
            along = np.clip((px * step[:, 0] + py * step[:, 1]) / length, 0, 1)
            away = np.sqrt(((px - along * step[:, 0]) ** 2 + (py - along * step[:, 1]) ** 2).min(axis=1))
            crosses = (a[:, 1] > y) != (b[:, 1] > y)
            side = (step[:, 0] * py - px * step[:, 1] > 0) == (step[:, 1] > 0)
            found.append(np.where((crosses & side).sum(axis=1) % 2 == 1, away, -away))
        return np.concatenate(found)

    size = (ends.max(axis=(0, 1))).astype(float)
    count = min(4096, math.ceil(size.max() / size.min()))
    half = size.max() / count / 2
    cells = np.outer(2 * np.arange(count) + 1, half * np.eye(2)[size.argmax()]) + size.min() / 2 * np.eye(2)[1 - size.argmax()]
    half, best, cut, seen = max(half, size.min() / 2), 0.0, 0.0, 0
    while True:
        found = signed(cells)
        seen += len(cells)
        best = max(best, found.max())
        beyond = found + half * math.sqrt(2)
        goal = narrow if best <= narrow else max(best, wide)
        cut = max(cut, beyond[beyond <= goal].max(initial=0.0))
        cells = cells[beyond > goal]
        if best > wide or not len(cells):
            return best, max(best, beyond.max() if len(cells) else cut)
        if seen + 4 * len(cells) > most_cells:
            return best, max(best, beyond.max())
        half /= 2
        cells = (cells[:, None, :] + half * np.array([(-1, -1), (1, -1), (-1, 1), (1, 1)])).reshape(-1, 2)


def width_of(piece_rings):
    """The diameter of the largest circle that fits, for messages."""
    good, bad = 0.0, min(max(p[k] for p in piece_rings[0]) - min(p[k] for p in piece_rings[0]) for k in (0, 1)) / 2
    while bad - good > 0.005:
        best, beyond = largest_circle(piece_rings, (good + bad) / 2, (good + bad) / 2, 100_000)
        if best > (good + bad) / 2:
            good = best
        elif beyond <= (good + bad) / 2:
            bad = (good + bad) / 2
        else:
            break
    return good + bad


def is_narrow(piece_rings, max_gap):
    """Whether a piece counts as a gap: True, False, or None when it is so close to max_gap that
    floats decide. No width is 0, so a max_gap of 0 fills nothing."""
    if max_gap == 0:
        return False
    if min(max(p[k] for p in piece_rings[0]) - min(p[k] for p in piece_rings[0]) for k in (0, 1)) <= max_gap:
        return True
    best, beyond = largest_circle(piece_rings, max_gap / 2, max_gap / 2 + HAIR)
    if beyond <= max_gap / 2:
        return True
    return False if best > max_gap / 2 + HAIR else None


def label_width(rings, tolerance=0.25, max_cells=100_000):
    """The width that `label_point` finds, done as ../label/SPEC.md says, or None where the search
    stops for another reason. Slow. It is only here to see where that differs from the real width."""
    import heapq

    ends = np.array([(a, b) for ring in rings for a, b in ring_edges(ring)], dtype=float)
    a, step = ends[:, 0], ends[:, 1] - ends[:, 0]
    length = (step**2).sum(axis=1)

    def signed(x, y):
        p = np.array((x, y)) - a
        along = np.clip((p * step).sum(axis=1) / length, 0, 1)
        away = math.sqrt((((p - step * along[:, None]) ** 2).sum(axis=1)).min())
        up = (a[:, 1] > y) != (ends[:, 1, 1] > y)
        right = x < a[up, 0] + (y - a[up, 1]) * step[up, 0] / step[up, 1]
        return away if right.sum() % 2 else -away

    outer = np.array(rings[0], dtype=float)
    low, high = outer.min(axis=0), outer.max(axis=0)
    size, middle = high - low, (low + high) / 2
    across, long = size.min(), size.max()
    n = min(64, int(long // across)) if across > 0 else 64
    from_first = outer - outer[0]
    turns = from_first[:-1, 0] * from_first[1:, 1] - from_first[1:, 0] * from_first[:-1, 1]
    centre = outer[0] + ((from_first[:-1] + from_first[1:]) * turns[:, None]).sum(axis=0) / (3 * turns.sum())
    best, cells, heap = max(signed(*middle), signed(*centre)), 2, []
    half = long / n / 2
    for i in range(n):
        x, y = middle
        if size[0] >= size[1]:
            x = low[0] + half * (2 * i + 1)
        else:
            y = low[1] + half * (2 * i + 1)
        d = signed(x, y)
        cells += 1
        best = max(best, d)
        heapq.heappush(heap, (-(d + half * math.sqrt(2)), x, y, half))
    while heap and -heap[0][0] > best + tolerance:
        if cells + 4 > max_cells:
            return None
        _, x, y, h = heapq.heappop(heap)
        h /= 2
        for dx, dy in ((-h, -h), (h, -h), (-h, h), (h, h)):
            d = signed(x + dx, y + dy)
            cells += 1
            best = max(best, d)
            if d + h * math.sqrt(2) > best + tolerance:
                heapq.heappush(heap, (-(d + h * math.sqrt(2)), x + dx, y + dy, h))
    return 2 * best if best > 1e-15 * abs(np.concatenate((low, high))).max() else None


def in_circle(a, b, c, d):
    """Above 0 when d is inside the circle of the triangle a, b, c, and 0 when it is on it."""
    ax, ay, bx, by, cx, cy = a[0] - d[0], a[1] - d[1], b[0] - d[0], b[1] - d[1], c[0] - d[0], c[1] - d[1]
    total = (ax * ax + ay * ay) * (bx * cy - by * cx)
    total += (bx * bx + by * by) * (cx * ay - cy * ax)
    return total + (cx * cx + cy * cy) * (ax * by - ay * bx)


def any_triangles(rings):
    """Some way to cut a polygon with holes into triangles, checked exactly."""
    count = sum(map(len, rings)) + 2 * (len(rings) - 1) - 2
    area = sum(map(double_area, rings))
    low = min(rings[0])
    # Where a ring touches itself, as rings that don't.
    parts = sorted((part for ring in rings for part in simple_rings(ring)), key=double_area, reverse=True)
    shape = shapely.Polygon([(x - low[0], y - low[1]) for x, y in parts[0]], [[(x - low[0], y - low[1]) for x, y in r] for r in parts[1:]])
    found = []
    for t in shapely.get_parts(shapely.constrained_delaunay_triangles(shape)):
        a, b, c = [(int(x) + low[0], int(y) + low[1]) for x, y in shapely.get_coordinates(t)[:3]]
        found.append((a, b, c) if turn(a, b, c) > 0 else (a, c, b))
    borders = {side for ring in rings for side in ring_edges(ring)}
    sides = [side for t in found for side in ring_edges(list(t))]
    good = len(found) == count and all(turn(*t) > 0 for t in found) and sum(turn(*t) for t in found) == area
    good = good and len(set(sides)) == len(sides) and borders <= set(sides)
    good = good and all((b, a) in set(sides) for a, b in set(sides) - borders) if len(sides) < 3000 else good
    if good:
        return found
    # GEOS isn't exact. So draw every line between two corners that crosses nothing yet.
    corners = sorted({p for ring in rings for p in ring})
    lines = [tuple(sorted(side)) for side in borders]
    have = set(lines)
    for i, p in enumerate(corners):
        for q in corners[:i]:
            a, b = min(p, q), max(p, q)
            if (a, b) in have or any(on_edge(c, a, b) for c in corners):
                continue
            if any(cross_inside(a, b, c, d) for c, d in lines):
                continue
            if holds(rings, beside_middle(a, b)):
                lines.append((a, b))
                have.add((a, b))
    found = [r for r in loops([s for a, b in lines for s in ((a, b), (b, a))]) if len(r) == 3 and double_area(r) > 0]
    found = [tuple(r) for r in found if holds(rings, beside_middle(r[0], r[1]))]
    assert len(found) == count and sum(turn(*t) for t in found) == area, "a gap that can't be cut"
    return found


def the_cut(rings):
    """The constrained Delaunay triangulation of a polygon. Where four or more corners lie on one
    circle, all cuts between them start at the lowest one."""
    borders = {frozenset(side) for ring in rings for side in ring_edges(ring)}

    def same(t):
        i = t.index(min(t))
        return t[i:] + t[:i]

    triangles = {same(t) for t in any_triangles(rings)}
    # The usual flips until every side is right.
    far = {(t[i], t[(i + 1) % 3]): t[(i + 2) % 3] for t in triangles for i in range(3)}
    todo = [side for side in far if side[0] < side[1]]
    while todo:
        a, b = todo.pop()
        if frozenset((a, b)) in borders or (a, b) not in far:
            continue
        c, d = far[a, b], far[b, a]
        if in_circle(a, b, c, d) > 0:
            assert turn(a, d, c) > 0 and turn(d, b, c) > 0
            triangles -= {same((a, b, c)), same((b, a, d))}
            triangles |= {same((a, d, c)), same((d, b, c))}
            del far[a, b], far[b, a]
            for t in ((a, d, c), (d, b, c)):
                for i in range(3):
                    far[t[i], t[(i + 1) % 3]] = t[(i + 2) % 3]
            todo += [(a, d), (d, a), (d, b), (b, d), (b, c), (c, b), (c, a), (a, c)]
    # Triangles that share a circle and a side that may move become one shape, cut from its lowest corner.
    sides = {t: set(ring_edges(list(t))) for t in triangles}
    at = {side: t for t, three in sides.items() for side in three}
    done, cut = set(), []
    for t in sorted(triangles):
        if t in done:
            continue
        done.add(t)
        shape, todo = set(), [t]
        while todo:
            now = todo.pop()
            shape |= sides[now]
            for a, b in sides[now]:
                other = at.get((b, a))
                if frozenset((a, b)) not in borders and other not in done and in_circle(*now, far[b, a]) == 0:
                    done.add(other)
                    todo.append(other)
        after = dict(side for side in shape if side[::-1] not in shape)
        low = min(after)
        b = after[low]
        while after[b] != low:
            cut.append((low, b, after[b]))
            b = after[b]
    return sorted(cut)


def length2(a, b):
    return (a[0] - b[0]) ** 2 + (a[1] - b[1]) ** 2


def reach_of(triangle, side):
    """How far the farthest corner of a triangle lies from a side, squared and rounded down."""
    (ax, ay), (bx, by) = side
    long, reach = length2(*side), 0
    for x, y in triangle:
        along = min(max(Fraction((x - ax) * (bx - ax) + (y - ay) * (by - ay), long), 0), 1)
        away = (ax + along * (bx - ax) - x) ** 2 + (ay + along * (by - ay) - y) ** 2
        reach = max(reach, math.floor(away))
    return reach


def hand_out(triangles, owner_beyond):
    """Gives each triangle an owner, from the sides inward. Always the one that stays closest to the
    side of the border that it is reached from."""
    import heapq

    at = {side: t for t in triangles for side in ring_edges(list(t))}
    owner, heap = {}, []

    def add(side, border):
        heapq.heappush(heap, (reach_of(at[side], border), min(side), max(side), side, border))

    for a, b in at:
        if (b, a) not in at and owner_beyond[a, b] is not None:
            add((a, b), (a, b))
    while heap:
        *_, side, border = heapq.heappop(heap)
        t = at[side]
        if t not in owner:
            owner[t] = owner_beyond[border]
            for a, b in ring_edges(list(t)):
                if (b, a) in at and at[b, a] not in owner:
                    add((b, a), border)
    return owner or dict.fromkeys(triangles)


# ----------------------------------------------------------------------------- step 5: the outlines


def simple_rings(loop):
    """A loop that touches itself, as rings that don't."""
    rings, path, place = [], [], {}
    for p in loop:
        if p in place:
            k = place[p]
            rings.append(path[k:])
            for q in path[k:]:
                del place[q]
            del path[k:]
        place[p] = len(path)
        path.append(p)
    return [*rings, path]


def outlines(sides):
    """The rings around the ground on the left of these sides. No ring meets itself."""
    return sorted(in_order(ring) for loop in loops(sides) for ring in simple_rings(loop))


# --------------------------------------------------------------------------- the reference, together


class Reference(NamedTuple):
    pieces: list  # The endless one first.
    surfaces: list  # Twice the surface of each area.
    problems: list  # Without `given_to`, in order.
    result: Cover  # The one right answer.
    unsure: list  # Pieces so close to max_gap that floats decide whether they are gaps.
    moved: list  # The locked areas that rounding moved. See change/CHANGE.md.


def borders_of(areas, bent=None):
    """Step 1 and the start of step 2: for each edge with a border on it, whose. Adds the areas
    whose edges no longer run straight to the set `bent`."""
    edges = {}
    for rings in areas:
        for ring in rings:
            for a, b in ring_edges(ring):
                if a != b:
                    edges.setdefault((min(a, b), max(a, b)), len(edges))
    chains = snap(list(edges), [p for rings in areas for ring in rings for p in ring])
    borders = defaultdict(set)
    for number, rings in enumerate(areas):
        times = defaultdict(int)
        for ring in rings:
            for a, b in ring_edges(ring):
                if a != b:
                    times[edges[min(a, b), max(a, b)]] ^= 1
        for edge, odd in times.items():
            if odd:
                chain = chains[edge]
                if bent is not None and any(turn(chain[0], chain[-1], p) for p in chain):
                    bent.add(number)
                for a, b in zip(chain, chain[1:]):
                    borders[min(a, b), max(a, b)] ^= {number}
    return {side: frozenset(who) for side, who in borders.items() if who}


def pick(rule, held, surfaces):
    if rule == "First":
        return min(held)
    return min(held, key=lambda a: (surfaces[a] if rule == "Smallest" else -surfaces[a], a))


def order_of(problem):
    """The order that SPEC.md gives."""
    return (problem.at, problem.double_area, problem.areas, problem.kind != "Overlap", problem.given_to)


def reference_clean(points, ring_ends, area_ends, options, locked=()):
    """The whole method. With `locked`, as change/CHANGE.md says."""
    options, locked, bent = Options(*options), set(locked), set()
    areas = nested(points, ring_ends, area_ends)
    borders = borders_of(areas, bent)
    pieces = pieces_of(borders)
    size = [0] + [sum(map(double_area, p.rings)) for p in pieces[1:]]
    surfaces = [0] * len(areas)
    for piece, double in zip(pieces, size):
        for a in piece.areas:
            surfaces[a] += double

    owner = {0: None}  # By piece: the area that keeps it, unless that one is locked.
    held = {}  # By piece: the locked areas in it.
    given = {}
    side_piece = {side: k for k, piece in enumerate(pieces) for ring in piece.rings for side in ring_edges(ring)}
    problems, unsure, gaps = [], [], []
    for k, piece in enumerate(pieces[1:], 1):
        low = min(piece.rings[0])
        if piece.areas:
            held[k] = tuple(sorted(piece.areas & locked))
            owner[k] = None if held[k] else pick(options.overlaps, piece.areas, surfaces)
            given[k] = () if len(held[k]) > 1 else held[k] or (owner[k],)
            if len(piece.areas) > 1:
                problems.append((k, Problem("Overlap", tuple(sorted(piece.areas)), size[k], low)))
            continue
        owner[k] = None
        narrow = is_narrow(piece.rings, options.max_gap)
        if narrow is None:
            unsure.append(k)
        if narrow:
            gaps.append(k)
            along = set().union(*(borders[min(s), max(s)] for ring in piece.rings for s in ring_edges(ring)))
            problems.append((k, Problem("Gap", tuple(sorted(along)), size[k], low)))

    # Who gets each triangle of a gap.
    left = {side: owner[k] for side, k in side_piece.items()}  # The owner to the left of each side.
    for k in gaps:
        rings = pieces[k].rings
        beyond = {(a, b): owner[side_piece[b, a]] for ring in rings for a, b in ring_edges(ring)}
        way = hand_out(the_cut(rings), beyond)
        given[k] = tuple(sorted(set(way.values()) - {None}))
        for t, who in way.items():
            left.update(dict.fromkeys(ring_edges(list(t)), who))

    sides = defaultdict(list)
    for (a, b), who in left.items():
        if who is not None and left[b, a] != who:
            sides[who].append((a, b))
        for who in set(held.get(side_piece.get((a, b)), ())) - set(held.get(side_piece.get((b, a)), ())):
            sides[who].append((a, b))
    out = flat([outlines(sides[a]) for a in range(len(areas))])
    named = [p._replace(given_to=given[k]) for k, p in problems]
    result = Cover(*out, sorted(named, key=order_of))
    return Reference(pieces, surfaces, sorted((p for _, p in problems), key=order_of), result, [pieces[k] for k in unsure], sorted(bent & locked))


# ------------------------------------------------------------------------- what a result must be like


def check_form(count, result):
    """The lists fit, and each ring is written the one right way."""
    for name, ends, last in (("ring_ends", result.ring_ends, len(result.points)), ("area_ends", result.area_ends, len(result.ring_ends))):
        need(all(a <= b for a, b in spans(ends)), name, "doesn't rise")
        need((ends[-1] if ends else 0) == last, name, "doesn't end at", last)
    need(len(result.area_ends) == count, "there are", len(result.area_ends), "areas and not", count)
    for a, rings in enumerate(nested(*result[:3])):
        for ring in rings:
            need(len(ring) >= 3, "area", a, "has a ring with", len(ring), "corners")
            need(len(set(ring)) == len(ring), "a ring of area", a, "meets itself")
            need(ring[0] == min(ring), "a ring of area", a, "doesn't start at its lowest corner")
            need(double_area(ring) != 0, "area", a, "has a flat ring")
        need(rings == sorted(rings), "the rings of area", a, "are in the wrong order")


def check_sides(result):
    """Promise 3 and most of 1 and 2: sides meet in corners only, and each has one area at most on
    each side. Gives the areas on the left of the sides."""
    left = {}
    for a, rings in enumerate(nested(*result[:3])):
        for ring in rings:
            for side in ring_edges(ring):
                need(side not in left, "areas", left.get(side), "and", a, "are on the same side of", side)
                left[side] = a
    for (a, b), who in left.items():
        need(left.get((b, a)) != who, "area", who, "has a border inside itself:", (a, b))
    sides = sorted({(min(s), max(s)) for s in left})
    for i, j in near_pairs(sides, sides, 0.01):
        if i != j:
            (a, b), (c, d) = sides[i], sides[j]
            need(not cross_inside(a, b, c, d), "sides cross:", sides[i], sides[j])
            need(not on_edge(c, a, b) and not on_edge(d, a, b), "a corner is missing on", sides[i], "where", sides[j], "touches it")
    return left


def check_ground(result, left):
    """Promise 2 and the turning of rings: beside every side lies the area that its rings say, and
    no other. Exact. When there are many rings, one side of each is tested."""
    areas = nested(*result[:3])
    rings = [(a, ring) for a, rs in enumerate(areas) for ring in rs]
    small = len(left) <= SMALL
    boxes = [(min(p[0] for p in r), min(p[1] for p in r), max(p[0] for p in r), max(p[1] for p in r)) for _, r in rings]
    tree = None if small else shapely.STRtree(shapely.box(*np.array(boxes, dtype=float).T))
    for a, ring in rings:
        for p, q in list(ring_edges(ring))[: None if small else 1]:
            for side, wanted in (((p, q), a), ((q, p), left.get((q, p)))):
                place = beside_middle(*side)
                near = range(len(rings))
                if not small:
                    near = tree.query(shapely.Point(float(place[0]), float(place[1])))
                times = defaultdict(int)
                for i in near:
                    if boxes[i][0] - 1 <= place[0] <= boxes[i][2] + 1 and boxes[i][1] - 1 <= place[1] <= boxes[i][3] + 1:
                        times[rings[i][0]] ^= holds([rings[i][1]], place)
                found = {b for b, odd in times.items() if odd}
                need(found == ({wanted} - {None}), "beside", side, "lie the areas", sorted(found), "and not", wanted)


def as_shape(rings):
    """Promise 1: an area as a Shapely shape, with each hole in the smallest outer ring around it."""
    outer = [r for r in rings if double_area(r) > 0]
    holes = {i: [] for i in range(len(outer))}
    shapes = [shapely.Polygon(r) for r in outer]
    for ring in rings:
        if double_area(ring) < 0:
            place = beside_middle(ring[0], ring[1])
            around_it = [i for i, r in enumerate(outer) if holds([r], place)]
            need(around_it, "a hole lies outside")
            holes[min(around_it, key=lambda i: double_area(outer[i]))].append(ring)
    if not outer:
        return shapely.MultiPolygon()
    return shapely.MultiPolygon([shapely.Polygon(r, holes[i]) for i, r in enumerate(outer)]) if len(shapes) > 1 else shapely.Polygon(outer[0], holes[0])


def shifted(areas):
    """Moves everything near (0, 0), so that Shapely's floats keep their precision."""
    corners = [p for rings in areas for ring in rings for p in ring]
    dx, dy = (min(p[k] for p in corners) for k in (0, 1)) if corners else (0, 0)
    return [[[(x - dx, y - dy) for x, y in ring] for ring in rings] for rings in areas], (dx, dy)


def check_shapes(result, max_gap):
    """Promise 1 with Shapely, and promise 4: what lies between the areas is wider than max_gap."""
    areas, _ = shifted(nested(*result[:3]))
    shapes = [as_shape(rings) for rings in areas]
    for a, shape in enumerate(shapes):
        need(shape.is_valid, "area", a, "isn't valid:", shapely.is_valid_reason(shape))
    full = [s for s in shapes if not s.is_empty]
    if not full:
        return shapes
    whole = shapely.union_all(full)
    total = sum(s.area for s in full)
    size = max(whole.bounds[2] - whole.bounds[0], whole.bounds[3] - whole.bounds[1])
    need(abs(whole.area - total) <= 1e-9 * total + 1e-15 * size**2, "together they cover", whole.area, "and one by one", total)
    # `shapely.coverage_is_valid` isn't asked: GEOS 3.14.1 calls some good coverages wrong where parts
    # or holes of an area touch in a corner. `check_sides` and `check_ground` are exact and see more.
    for hole in shapely.get_parts(shapely.difference(shapely.box(*whole.bounds).buffer(1, join_style="mitre"), whole)):
        x, y, *_ = hole.bounds
        if x < whole.bounds[0] - 0.5:
            continue  # The endless piece.
        rings = [[(int(x), int(y)) for x, y in r.coords[:-1]] for r in (hole.exterior, *hole.interiors)]
        need(is_narrow(rings, max_gap) is not True, "a gap is left at", min(rings[0]), "with a width of", round(width_of(rings), 2))
    return shapes


def check_borders(areas, result, max_gap):
    """Promise 5: every border is at most max_gap + 1 from one that came in."""
    old = sorted({(min(s), max(s)) for rings in areas for ring in rings for s in ring_edges(ring)})
    new = sorted({(min(s), max(s)) for rings in nested(*result[:3]) for ring in rings for s in ring_edges(ring)})
    if not new:
        return
    reach = max_gap + 1
    have = set(old)
    new = [s for s in new if s not in have]
    fine = set()
    around_it = defaultdict(list)
    for i, j in near_pairs(old, new, reach):
        if j not in fine:
            # The distance to one straight line has no peak between two places.
            if not far_from(new[j][0], *old[i], reach) and not far_from(new[j][1], *old[i], reach):
                fine.add(j)
            around_it[j].append(old[i])
    for j, (a, b) in enumerate(new):
        if j not in fine:
            move = lambda s: [(p[0] - a[0], p[1] - a[1]) for p in s]
            near = shapely.union_all(shapely.buffer([shapely.LineString(move(s)) for s in around_it[j]] or [shapely.Point()], reach * 1.002, quad_segs=32))
            need(near.buffer(1e-3).covers(shapely.LineString(move((a, b)))), "the border", (a, b), "is far from every border that came in")


def check_places(areas, result, options, surfaces, margins, count, seed=1):
    """Promise 6 and the rule for overlaps, at places picked at random and near corners. Exact."""
    out = nested(*result[:3])
    r = random.Random(seed)
    corners = [p for rings in areas for ring in rings for p in ring]
    if not corners:
        return 0
    low, high = [min(p[k] for p in corners) for k in (0, 1)], [max(p[k] for p in corners) for k in (0, 1)]
    boxes = [(min(p[0] for g in rs for p in g), min(p[1] for g in rs for p in g), max(p[0] for g in rs for p in g), max(p[1] for g in rs for p in g)) for rs in areas]
    tree = shapely.STRtree(shapely.box(*np.array(boxes, dtype=float).T))
    out_boxes = [shapely.box(*map(float, (min(p[0] for g in rs for p in g), min(p[1] for g in rs for p in g), max(p[0] for g in rs for p in g), max(p[1] for g in rs for p in g)))) if rs else shapely.Polygon() for rs in out]
    out_tree = shapely.STRtree(out_boxes)
    edges = sorted({(min(s), max(s)) for rings in areas for ring in rings for s in ring_edges(ring)})
    edge_tree = shapely.STRtree(shapely.linestrings(np.array(edges, dtype=float)))
    tested = 0
    for i in range(count):
        if i % 2:
            x, y = corners[r.randrange(len(corners))]
            far = r.choice((3, 30, 300))
            place = (Fraction(4 * x + r.randrange(-4 * far, 4 * far) * 2 + 1, 4), Fraction(4 * y + r.randrange(-4 * far, 4 * far) * 2 + 1, 4))
        else:
            place = tuple(Fraction(r.randrange(4 * low[k] - 4, 4 * high[k] + 5) * 2 + 1, 8) for k in (0, 1))
        at = shapely.Point(float(place[0]), float(place[1]))
        if any(not far_from(place, *edges[j], 1) for j in edge_tree.query(at, predicate="dwithin", distance=1.1)):
            continue
        held = [a for a in sorted(tree.query(at).tolist()) if holds(areas[a], place)]
        got = [a for a in sorted(out_tree.query(at).tolist()) if holds(out[a], place)]
        where = f"({float(place[0])}, {float(place[1])})"
        tested += 1
        need(len(got) < 2, "the place", where, "lies in the areas", got)
        if len(held) == 1:
            need(got == held, "the place", where, "was in area", held[0], "only, and is now in", got)
        elif held:
            who = pick(options.overlaps, held, surfaces)
            close = [a for a in held if options.overlaps != "First" and abs(surfaces[a] - surfaces[who]) < margins[a] + margins[who]]
            need(got == [who] or (len(got) == 1 and got[0] in close), "the place", where, "was in the areas", held, "and is now in", got, "and not in", who)
    return tested


def written_right(areas):
    """The same areas with each ring turned and started the right way, as they would come out if
    nothing changed. None when they don't fit already."""
    try:
        shapes = []
        for rings in areas:
            fixed = []
            for ring in rings:
                need(len(set(ring)) == len(ring), "")
                place = beside_middle(ring[0], ring[1])
                fixed.append(in_order(ring if holds(rings, place) else ring[::-1]))
            shapes.append(sorted(fixed))
        guess = Cover(*flat(shapes), [])
        check_form(len(areas), guess)
        check_ground(guess, check_sides(guess))
        return guess if all(as_shape(rings).is_valid for rings in shifted(shapes)[0]) else None
    except Refused:
        return None


def corners_too_near(areas):
    """Whether an edge passes through the pixel around a corner that isn't its own."""
    edges = sorted({(min(s), max(s)) for rings in areas for ring in rings for s in ring_edges(ring)})
    corners = sorted({p for rings in areas for ring in rings for p in ring})
    return any(corners[j] not in edges[i] and pass_through(*edges[i], corners[j]) is not None for i, j in near_pairs(edges, corners, 0.8))


def check(points, ring_ends, area_ends, options, result, deep=None, places=400):
    """Raises Refused with the first thing that is wrong. `result` is a Cover, with areas and
    problems as cover_clean gives them. Gives back what was compared."""
    options, result = Options(*options), Cover(*result)
    result = Cover([tuple(p) for p in result.points], list(result.ring_ends), list(result.area_ends), [Problem(p[0], tuple(p[1]), p[2], tuple(p[3]), tuple(p[4])) for p in result.problems])
    points = [tuple(p) for p in points]
    areas = nested(points, ring_ends, area_ends)
    if deep is None:
        deep = len(points) <= DEEP
    check_form(len(areas), result)
    check_ground(result, check_sides(result))
    check_shapes(result, options.max_gap)
    check_borders(areas, result, options.max_gap)
    check_problem_list(result.problems, len(areas), options)

    reference = reference_clean(points, ring_ends, area_ends, options) if deep else None
    surfaces, margins = (reference.surfaces, [0] * len(areas)) if deep else rough_surfaces(areas)
    tested = check_places(areas, result, options, surfaces, margins, places)
    same = written_right(areas)
    if same and not result.problems and not corners_too_near(areas):
        need(result[:3] == same[:3], "what fitted already came back changed")
    if not deep:
        check_problems_roughly(areas, result, options)
        return {"places": tested, "whole": False}

    wanted, found = reference.problems, [p._replace(given_to=()) for p in result.problems]
    if not reference.unsure:
        for p in wanted:
            need(p in found, "a problem isn't listed:", p)
        for p in found:
            need(p in wanted, "a problem that isn't one:", p)
        need(sorted(found, key=order_of) == wanted, "a problem is listed more or less often than it should be")
    lost = [a for a, rings in enumerate(nested(*result[:3])) if not rings]
    for a in lost:
        kept = [p for p in reference.pieces if a in p.areas and pick(options.overlaps, p.areas, surfaces) == a]
        need(not kept, "area", a, "is gone, but some of its ground was its own")
    if not reference.unsure and result != reference.result:
        raise Refused("it isn't what the method gives: " + first_difference(result, reference.result))
    return {"places": tested, "whole": not reference.unsure}


def check_locked(points, ring_ends, area_ends, locked, options, result, moved, whole=True):
    """Raises Refused with the first thing in which a result with locked areas isn't as
    change/CHANGE.md says. `result` is a Cover, as for `check`. The promises first, each on its own,
    and then the whole method, unless it is left out."""
    options, locked, areas = Options(*options), set(locked), nested(points, ring_ends, area_ends)
    result = Cover([tuple(p) for p in result.points], list(result.ring_ends), list(result.area_ends), [Problem(p[0], tuple(p[1]), p[2], tuple(p[3]), tuple(p[4])) for p in result.problems])
    check_form(len(areas), result)
    out = nested(*result[:3])
    bent = set()
    borders = borders_of(areas, bent)
    need(list(moved) == sorted(bent & locked), "moved is", list(moved), "and not", sorted(bent & locked))
    # A locked area is bounded by its own edges after step 1, and by nothing else.
    for a in sorted(locked):
        own = pieces_of({side: frozenset({a}) for side, who in borders.items() if a in who})
        sides = [side for piece in own if piece.areas for ring in piece.rings for side in ring_edges(ring)]
        need(out[a] == outlines(sides), "the locked area", a, "didn't keep its ground")
    # Two areas only overlap when both are locked. So the others fit together with each locked one.
    loose = [rings if a not in locked else [] for a, rings in enumerate(out)]
    for a in sorted(locked) or [None]:
        some = Cover(*flat([out[a] if i == a else rings for i, rings in enumerate(loose)]), [])
        check_ground(some, check_sides(some))
        for shape in map(as_shape, shifted(nested(*some[:3]))[0]):
            need(shape.is_valid, "an area isn't valid:", shapely.is_valid_reason(shape))
    need([order_of(p) for p in result.problems] == sorted(map(order_of, result.problems)), "the problems are in the wrong order")
    for p in result.problems:
        need(p.kind == "Overlap" or not set(p.given_to) & locked, p, "made a locked area larger")
        kept = locked & set(p.areas)
        need(p.kind == "Gap" or p.given_to == (() if len(kept) > 1 else tuple(kept) or p.given_to[:1]), p, "went to the wrong areas")
    if whole:
        reference = reference_clean(points, ring_ends, area_ends, options, locked)
        if not reference.unsure and result != reference.result:
            raise Refused("it isn't what the method gives: " + first_difference(result, reference.result))


def first_difference(result, wanted):
    for a, (x, y) in enumerate(zip(nested(*result[:3]), nested(*wanted[:3]))):
        if x != y:
            return f"area {a} is {x} and not {y}"
    for x, y in zip(result.problems, wanted.problems):
        if x != y:
            return f"{x} and not {y}"
    return "the lists differ in length"


def check_problem_list(problems, count, options):
    need([order_of(p) for p in problems] == sorted(map(order_of, problems)), "the problems are in the wrong order")
    for p in problems:
        need(p.kind in ("Overlap", "Gap"), "a problem of kind", p.kind)
        for name, who in (("areas", p.areas), ("given_to", p.given_to)):
            need(who and list(who) == sorted(set(who)) and 0 <= who[0] and who[-1] < count, name, "of", p, "isn't a rising list of areas")
        need(p.double_area > 0, p, "has no surface")
        need(set(p.given_to) <= set(p.areas), p, "went to an area that isn't there")
        need(p.kind == "Gap" or (len(p.areas) > 1 and len(p.given_to) == 1), p, "isn't an overlap that went to one area")


def even_odd_shape(rings):
    """The ground inside an odd number of rings, with Shapely."""
    shape = shapely.Polygon()
    for ring in rings:
        if len(set(ring)) == len(ring):
            one = shapely.make_valid(shapely.Polygon(ring), method="linework")
        else:  # It may run along an edge twice.
            pieces = pieces_of(borders_of([[ring]]))
            one = shapely.union_all([shapely.Polygon(p.rings[0], p.rings[1:]) for p in pieces if p.areas])
        shape = one if shape.is_empty else shapely.symmetric_difference(shape, one)
    return shape


def rough_surfaces(areas):
    """Twice the surface of each area, and by how much rounding may change that."""
    shapes = [even_odd_shape(rings) for rings in shifted(areas)[0]]
    return [2 * s.area for s in shapes], [4 * s.length + 4 for s in shapes]


def check_problems_roughly(areas, result, options):
    """For large input: the surface of all overlaps together, and of what the areas won in gaps,
    beside Shapely's. Rounding may move each border by up to 1."""
    moved, _ = shifted(areas)
    shapes = [even_odd_shape(rings) for rings in moved]
    length = sum(s.length for s in shapes)
    pairs = shapely.STRtree(shapes).query(shapes, predicate="intersects")
    if len(pairs[0]) > 2_000_000:
        return
    # Ground in k areas counts once, whatever k is.
    twice = shapely.union_all([p for i, j in zip(*pairs.tolist()) if i < j for p in [shapely.intersection(shapes[i], shapes[j])] if p.area])
    listed = sum(p.double_area for p in result.problems if p.kind == "Overlap") / 2
    need(abs(twice.area - listed) <= length, "the overlaps listed cover", listed, "and Shapely finds", twice.area)
    filled = sum(p.double_area for p in result.problems if p.kind == "Gap") / 2
    after = sum(double_area(ring) for rings in nested(*result[:3]) for ring in rings) / 2
    before = shapely.union_all(shapes).area
    need(abs(after - before - filled) <= length, "the areas won", after - before, "and the gaps listed cover", filled)


def check_shuffled(areas, order, result, other):
    """Promise 8: `other` came from the same areas in another order: its area i was area order[i]."""
    want, got = nested(*result[:3]), nested(*other[:3])
    for i, a in enumerate(order):
        need(got[i] == want[a], "area", a, "came out differently as area", i)
    back = [p._replace(areas=tuple(sorted(order[i] for i in p.areas)), given_to=tuple(sorted(order[i] for i in p.given_to))) for p in other.problems]
    need(sorted(back) == sorted(result.problems), "the problems differ")


# ----------------------------------------------------------------------------- the proof: spoiled ones


def box(x, y, w, h):
    return [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]


# A hall with a wide hole and two rooms in it that touch in a corner, a room beside it across a gap
# of 3, a long room above that overlaps both by 2, one below that fits, and one far away.
ROOMS = [
    [box(0, 0, 100, 100), box(30, 30, 40, 40)[::-1]],
    [box(103, 0, 97, 100)],
    [box(0, 98, 200, 52)],
    [box(0, -50, 200, 50)],
    [box(45, 45, 10, 10), box(55, 55, 5, 5)],
    [box(400, 0, 9, 9)],
]
# Plots on two sides of a long thin gap that is closed at both ends.
PLOTS = [[[(100 * i, 7 + i % 2), (100 * i + 100, 8 - i % 2), (100 * i + 100, 60), (100 * i, 60)]] for i in range(8)]
PLOTS += [[[(90 * i, -40), (90 * i + 90, -40), (90 * i + 90, i % 3), (90 * i, (i + 2) % 3)]] for i in range(8)]
PLOTS += [[box(-20, -40, 20, 100)], [[(720, -40), (820, -40), (820, 60), (800, 60), (800, 8), (720, 1)]]]


class Base:
    """A right result, and results made from it that are wrong in one way each."""

    def __init__(self, areas, options):
        self.input, self.options, self.areas = flat(areas), options, areas
        self.good = self.solve(options)
        self.spoiled = []

    def solve(self, options):
        found = reference_clean(*self.input, options)
        assert not found.unsure
        return found.result

    def add(self, name, change):
        """`change` gets the areas and the problems as lists and changes one of them."""
        areas, problems = nested(*self.good[:3]), list(self.good.problems)
        change(areas, problems)
        bad = Cover(*flat(areas), problems)
        assert bad != self.good, name
        self.spoiled.append((name, bad))


def drop(items, i):
    del items[i]


def put(items, i, value):
    items[i] = value


def move(areas, moves):
    """Moves corners, in every ring that has them."""
    for rings in areas:
        for k, ring in enumerate(rings):
            rings[k] = in_order([moves.get(p, p) for p in ring])


def spoiled_bases():
    a = Base(ROOMS, Options(5, "First"))
    a.add("an area dropped", lambda s, l: s[3].clear())
    a.add("an area missing from the list", lambda s, l: drop(s, 5))
    a.add("two areas swapped", lambda s, l: s.__setitem__(slice(1, 4), [s[3], s[2], s[1]]))
    a.add("a corner missing on one side of a border", lambda s, l: s[3][0].remove((100, 0)))
    a.add("a corner left out on both sides", lambda s, l: [r.remove((100, 100)) for rings in s for r in rings if (100, 100) in r])
    a.add("a corner too many", lambda s, l: s[5][0].insert(1, (403, 0)))
    a.add("an outer ring turned round", lambda s, l: put(s[5], 0, in_order(s[5][0][::-1])))
    a.add("a hole turned round", lambda s, l: put(s[0], 1, in_order(s[0][1][::-1])))
    a.add("a hole lost", lambda s, l: drop(s[0], 1))
    a.add("a ring that starts at another corner", lambda s, l: put(s[5], 0, s[5][0][1:] + s[5][0][:1]))
    a.add("the rings of an area in another order", lambda s, l: s[4].reverse())
    joined = [(45, 45), (55, 45), (55, 55), (60, 55), (60, 60), (55, 60), (55, 55), (45, 55)]
    a.add("two rings joined where they touch", lambda s, l: put(s, 4, [joined]))
    a.add("an outside border moved by two units", lambda s, l: move(s, {(400, 0): (402, 0), (400, 9): (402, 9)}))
    a.add("a shared border moved by two units", lambda s, l: move(s, {(x, 0): (x, -2) for x in (0, 100, 103, 200)}))
    a.add("overlaps given to the wrong areas", lambda s, l: s.__setitem__(slice(None), nested(*a.solve(Options(5, "Largest"))[:3])))
    a.add("a gap left", lambda s, l: s.__setitem__(slice(None), nested(*a.solve(Options(2, "First"))[:3])))
    a.add("a wide hole filled", lambda s, l: s.__setitem__(slice(None), nested(*a.solve(Options(40, "First"))[:3])))
    a.add("a sliver left along a border", lambda s, l: s[2][0].remove((100, 98)))
    wide = [(0, 98), (100, 98), (103, 98), (200, 98), (200, 150), (0, 150)]
    a.add("an overlap left", lambda s, l: put(s[2], 0, wide))
    kinds = [p.kind for p in a.good.problems]
    gap, overlap = kinds.index("Gap"), kinds.index("Overlap")
    a.add("an overlap not listed", lambda s, l: drop(l, overlap))
    a.add("a gap not listed", lambda s, l: drop(l, gap))
    a.add("a problem listed twice", lambda s, l: l.insert(0, l[0]))
    a.add("the problems in another order", lambda s, l: l.reverse())
    a.add("a surface off by one", lambda s, l: put(l, 0, l[0]._replace(double_area=l[0].double_area + 1)))
    a.add("a place that isn't the lowest corner", lambda s, l: put(l, 0, l[0]._replace(at=(0, 100))))
    a.add("an overlap called a gap", lambda s, l: put(l, overlap, l[overlap]._replace(kind="Gap")))
    a.add("a neighbour of a gap not named", lambda s, l: put(l, gap, l[gap]._replace(areas=l[gap].areas[:-1])))
    a.add("a gap said to go to another area", lambda s, l: put(l, gap, l[gap]._replace(given_to=(l[gap].areas[-1],))))
    a.add("an overlap said to go to another area", lambda s, l: put(l, overlap, l[overlap]._replace(given_to=l[overlap].areas[1:])))

    b = Base(PLOTS, Options(12, "First"))
    # The whole gap to one plot of 100, which makes a tail of 700 along the others.
    def one_takes_all(areas, problems):
        before = nested(*b.solve(Options(0, "First"))[:3])
        gap = next(p for p in reference_clean(*b.input, Options(0, "First")).pieces[1:] if not p.areas)
        sides = [side for rings in (before[3], gap.rings) for ring in rings for side in ring_edges(ring)]
        have = set(sides)
        before[3] = outlines([(p, q) for p, q in sides if (q, p) not in have])
        areas[:] = before
        problems[0] = problems[0]._replace(given_to=(3,))

    b.add("a long gap given whole to one neighbour", one_takes_all)
    b.add("a border moved by two units inside a gap", lambda s, l: move(s, {(300, 8): (300, 6)}))
    b.add("the lists of areas ending too early", lambda s, l: drop(s, -1))
    # Problems that are equal in all but the last things they are ordered by.
    c = Base([[[(0, 0), (20, -4), (20, 16)]], [box(-20, -30, 60, 60), [(0, 0), (20, -10), (20, 10)]]], Options(9, "First"))
    c.add("a gap before an overlap that is equal in all else", lambda s, l: l.reverse())
    d = Base([[[(0, 0), (20, -4), (20, 4)]], [box(-20, -30, 60, 60), [(0, 0), (20, -10), (20, 4), (10, 8)]]], Options(9, "First"))
    d.add("two gaps in the wrong order of who got them", lambda s, l: l.reverse())
    return [a, b, c, d]


def refused(base, result, deep):
    try:
        check(*base.input, base.options, result, deep=deep)
    except Refused as reason:
        return str(reason)
    return None


def prove():
    caught = {True: 0, False: 0}
    total = 0
    for base in spoiled_bases():
        for deep in (True, False):
            assert refused(base, base.good, deep) is None, refused(base, base.good, deep)
        for name, bad in base.spoiled:
            total += 1
            reasons = {deep: refused(base, bad, deep) for deep in (True, False)}
            assert reasons[True], f"not refused: {name}"
            for deep, reason in reasons.items():
                caught[deep] += reason is not None
            print(f"  {name}: {reasons[True][:110]}" + ("" if reasons[False] else "   [only by doing the method again]"))
        # Lists that don't fit.
        good = base.good
        for name, bad in {
            "ring_ends that end too early": good._replace(ring_ends=good.ring_ends[:-1] + [good.ring_ends[-1] - 1]),
            "area_ends that fall": good._replace(area_ends=[good.area_ends[1], good.area_ends[0], *good.area_ends[2:]]),
        }.items():
            total += 1
            for deep in caught:
                caught[deep] += refused(base, bad, deep) is not None
        # The order of the areas.
        order = list(range(len(base.areas)))[::-1]
        for rule in ("Smallest", "Largest"):
            sizes = [double_area(rings[0]) for rings in base.areas]
            if len(set(sizes)) == len(sizes):
                one = base.solve(Options(5, rule))
                two = reference_clean(*flat([base.areas[a] for a in order]), Options(5, rule)).result
                check_shuffled(base.areas, order, one, two)
                try:
                    check_shuffled(base.areas, order[::-1], one, two)
                    assert False
                except Refused:
                    pass
    print(f"{total} spoiled results: {caught[True]} refused by the whole check, {caught[False]} by the promises alone")
    r, count = random.Random(3), 0
    for _ in range(150):
        # Boxes on a coarse grid, each corner up to one off, and jagged rings that cross themselves.
        areas = []
        for _ in range(r.randrange(1, 6)):
            if r.random() < 0.7:
                x, y = r.randrange(4) * 6, r.randrange(4) * 6
                ring = [(p + r.randrange(-1, 2), q + r.randrange(-1, 2)) for p, q in box(x, y, 6 * r.randrange(1, 4), 6 * r.randrange(1, 4))]
            else:
                ring = [(r.randrange(24), r.randrange(24)) for _ in range(r.randrange(3, 8))]
            areas.append([ring])
        options = Options(r.randrange(0, 6), r.choice(RULES))
        check(*flat(areas), options, reference_clean(*flat(areas), options).result, places=60)
        count += 1
    print(f"{count} made-up maps done by the reference keep every promise")


def prove_locked():
    """The same for the rules of locked areas."""
    # Area 1 is locked and lies over area 0, areas 1 and 2 are locked and overlap, a gap lies between
    # 0 and 3, a hole in area 2 stays, and the corner of area 4 pulls a side of area 2.
    areas = [
        [box(0, 0, 100, 40)],
        [box(80, 10, 60, 20)],
        [box(130, 0, 60, 41), box(150, 10, 3, 9)],
        [box(0, 43, 100, 40)],
        [[(190, 0), (201, 1), (190, 9)], [(195, 0), (201, -9), (199, 0)]],
        [box(-9, 0, 9, 83)],
        [box(100, 30, 9, 53)],
    ]
    areas[2].append([(190, 0), (201, 1), (190, 20)])
    came, locked, options = flat(areas), [2, 1], Options(5, "First")
    right = reference_clean(*came, options, locked)
    assert not right.unsure and right.moved == [2]
    good = right.result

    def refusal(result, moved, whole):
        try:
            check_locked(*came, locked, options, result, moved, whole)
        except Refused as reason:
            return str(reason)
        return None

    assert refusal(good, [2], True) is None and refusal(good, [2], False) is None
    rings, problems = nested(*good[:3]), good.problems
    other = lambda held: reference_clean(*came, options, held).result
    stays = next(i for i, p in enumerate(problems) if p.kind == "Overlap" and not p.given_to)
    hole = next(i for i, p in enumerate(problems) if p.kind == "Gap" and not p.given_to)
    named = lambda i, who: good._replace(problems=problems[:i] + [problems[i]._replace(given_to=who)] + problems[i + 1 :])
    spoiled = {
        "nothing was locked": (other([]), [2]),
        "one of them wasn't locked": (other([1]), [2]),
        "another one was locked too": (other([0, 1, 2]), [2]),
        "a moved area isn't listed": (good, []),
        "an area is listed that wasn't moved": (good, [1, 2]),
        "an overlap that stays was given to one of them": (named(stays, (1,)), [2]),
        "an overlap that stays was given to both": (named(stays, (1, 2)), [2]),
        "a hole that stays was given to its area": (named(hole, (2,)), [2]),
        "a locked area lost a ring": (Cover(*flat([rs[1:] if a == 2 else rs for a, rs in enumerate(rings)]), problems), [2]),
        "an overlap that stays isn't listed": (good._replace(problems=problems[:stays] + problems[stays + 1 :]), [2]),
    }
    alone = 0
    for name, (result, moved) in spoiled.items():
        assert refusal(result, moved, True), f"not refused: {name}"
        alone += refusal(result, moved, False) is not None
    print(f"{len(spoiled)} spoiled results with locked areas: all refused by the whole check, {alone} by the promises alone")


def read_file(path):
    """A map in the form that DATA.md describes: points, ring_ends, area_ends and problems."""
    points, ring_ends, area_ends, problems = [], [], [], []
    for line in Path(path).read_text().splitlines():
        word, *rest = line.split()
        if word == "area":
            area_ends.append(len(ring_ends))
        elif word == "ring":
            numbers = list(map(int, rest))
            points += zip(numbers[::2], numbers[1::2])
            ring_ends.append(len(points))
            area_ends[-1] = len(ring_ends)
        elif word in ("Overlap", "Gap"):
            double, x, y, areas, given = rest
            split = lambda text: tuple(map(int, text.split(","))) if text != "-" else ()
            problems.append(Problem(word, split(areas), int(double), (int(x), int(y)), split(given)))
    return Cover(points, ring_ends, area_ends, problems)


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    if len(sys.argv) == 5:
        came, went = read_file(sys.argv[1]), read_file(sys.argv[2])
        print(check(*came[:3], Options(int(sys.argv[3]), sys.argv[4]), went))
    else:
        prove()
        prove_locked()
