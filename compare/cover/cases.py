#!/usr/bin/env python3
"""Acceptance cases for areas that should fit together, written out as Blood and Rust tests.

    python3 compare/cover/cases.py               # writes both test files
    python3 compare/cover/cases.py --check       # also puts every expected answer before the referee

What must come out is worked out by the slow reference in check.py. SPEC.md allows one answer only.
"""
import sys
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import check as c  # noqa: E402
from check import FAR, box  # noqa: E402
from data import Random, made_up_parcels  # noqa: E402

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
BLOOD_TESTS = ROOT / "packages/marrow/cover_acceptance_tests.blood"
RUST_TESTS = HERE / "rust/tests/acceptance.rs"


def tri(*numbers):
    return list(zip(numbers[::2], numbers[1::2]))


# ---------------------------------------------------------------------------------------- the cases

SQUARE = box(0, 0, 10, 10)
OVERLAPPING = [[box(0, 0, 40, 30)], [box(30, 10, 20, 10)], [box(35, -5, 30, 50)]]
NESTED = [[box(0, 0, 100, 100)], [box(20, 20, 60, 60)], [box(40, 40, 20, 20)]]
# Two halls with a hole between them.
LEFT = tri(0, 0, 30, 0, 30, 10, 20, 10, 20, 30, 30, 30, 30, 40, 0, 40)
RIGHT = tri(30, 0, 60, 0, 60, 40, 30, 40, 30, 30, 40, 30, 40, 10, 30, 10)


CASES = [
    # (name, what it is about, areas, max_gap, rule)
    ("one square stays as it is", "nothing to do", [[SQUARE]], 5, "First"),
    (
        "rings are turned the right way and start at their lowest corner",
        "an outline that turns right, a hole that turns left, rings in another order",
        [[box(60, 0, 20, 20)[2:] + box(60, 0, 20, 20)[:2], box(10, 10, 30, 30), box(0, 0, 50, 50)[::-1]]],
        5,
        "First",
    ),
    (
        "neighbours that fit already come back the same",
        "four rooms and one in a hole, all with each other's corners",
        [
            [tri(0, 0, 50, 0, 50, 20, 50, 50, 20, 50, 0, 50), tri(10, 10, 10, 30, 30, 30, 30, 10)],
            [tri(50, 0, 90, 0, 90, 20, 50, 20)],
            [tri(50, 20, 90, 20, 90, 50, 50, 50)],
            [tri(0, 50, 20, 50, 50, 50, 90, 50, 90, 60, 0, 60)],
            [box(10, 10, 20, 20)],
        ],
        8,
        "Smallest",
    ),
    (
        "a shared side with corners in different places",
        "each of three neighbours gets the corners of the others",
        [[tri(0, 0, 30, 0, 30, 7, 30, 20, 0, 20)], [tri(30, 0, 50, 0, 50, 12, 30, 12, 30, 5)], [tri(30, 12, 50, 12, 50, 20, 30, 20, 30, 17)]],
        0,
        "First",
    ),
    (
        "flat rings and spikes leave only their corners",
        "a flat ring on a side, one across an area, and a spike that folds back",
        [[SQUARE], [tri(10, 2, 10, 6, 10, 4), tri(-5, 5, 20, 5, 7, 5)], [tri(20, 0, 30, 0, 30, 10, 20, 10, 20, 5, 15, 5, 20, 5)]],
        3,
        "First",
    ),
    ("a ring that is one place", "it has no edges, but its corner is a node like any other, also half a unit beside a side", [[SQUARE], [tri(10, 4, 10, 4, 10, 4), tri(4, 0, 4, 0, 4, 0)], [tri(10, 0, 20, 0, 21, 10, 10, 10), tri(20, 5, 20, 5, 20, 5), tri(12, 4, 12, 4, 12, 4)]], 0, "First"),
    ("repeated corners count once", "the same corner two and three times in a row, also at the end", [[tri(0, 0, 0, 0, 9, 0, 9, 9, 9, 9, 9, 9, 0, 9, 0, 0)], [tri(9, 0, 9, 0, 9, 9)]], 0, "First"),
    (
        "crossings that round to the same node",
        "two flat edges cross a steep one half a unit apart",
        [[tri(0, 0, 20, 1, 20, 20, 0, 20)], [tri(9, -10, 11, -10, 11, 10, 9, 10)], [tri(0, 0, 20, 0, 20, -20, 0, -20)]],
        0,
        "First",
    ),
    (
        "halves go up on both sides of zero",
        "edges that cross at (2.5, 2.5) and at (-2.5, -2.5)",
        [[tri(0, 0, 5, 5, 0, 5)], [tri(0, 5, 5, 0, 5, 5)], [tri(0, 0, -5, -5, 0, -5)], [tri(0, -5, -5, 0, -5, -5)]],
        0,
        "First",
    ),
    (
        "a pixel has its lower left corner but not its upper right one",
        "an edge through (2.5, 2.5) goes to the corner at (3, 3) and not to the one at (2, 2)",
        [[tri(0, 5, 5, 0, 12, 12)], [tri(2, 2, -9, 1, 1, -9)], [tri(3, 3, 9, 8, 8, 9)]],
        0,
        "Smallest",
    ),
    (
        "a pixel has neither its upper left nor its lower right corner",
        "an edge from (0, 1) to (6, 7) touches the pixels of (2, 2) and of (2, 4) in one corner only",
        [[tri(0, 1, 6, 7, 6, 20, -9, 20)], [tri(2, 2, 9, -9, 9, 2)], [tri(2, 4, 3, 15, -3, 15)]],
        0,
        "Smallest",
    ),
    (
        "three edges that cross in nearly one place",
        "three crossings, two nodes",
        [[tri(0, 0, 100, 61, 100, -40)], [tri(0, 61, 100, 0, 100, 90)], [tri(49, -50, 51, 110, -30, 30)]],
        0,
        "Largest",
    ),
    (
        "a part of an edge that passes one more pixel",
        "the edge from (0, 2) to (2, 1) goes to (1, 2), and only its second part passes the corner at (2, 2)",
        [[tri(0, 1, 2, 2, 2, 9, 0, 9)], [tri(0, 2, 2, 1, 2, -9, 0, -9)]],
        0,
        "First",
    ),
    (
        "an edge pulled over a corner",
        "rounding moves a border onto a corner that lay just beyond it, and the sliver between is gone",
        [[tri(0, 0, 100, 1, 100, 30, 0, 30)], [tri(0, 0, 50, 0, 100, 0, 100, -30, 0, -30)], [tri(100, 0, 120, 0, 120, 30, 100, 1)]],
        0,
        "First",
    ),
    ("an area thinner than a pixel is gone", "it has no ground after rounding, and that is no problem to list", [[tri(0, 0, 1000, 1, 500, 0)], [box(0, 10, 9, 9)], [box(20, 10, 9, 9), tri(0, 5, 700, 6, 350, 5)]], 1, "First"),
    ("nested areas and the first one", "the hall was drawn first and takes everything", NESTED, 0, "First"),
    ("nested areas and the smallest one", "each room keeps its ground", NESTED, 0, "Smallest"),
    ("nested areas and the largest one", "the order of the list is turned round", NESTED[::-1], 0, "Largest"),
    (
        "an island that touches the shore in a corner",
        "a hole and an area in it that share one corner with the outline",
        [[tri(0, 0, 40, 0, 40, 40, 0, 40), tri(0, 0, 10, 30, 30, 10)], [tri(0, 0, 20, 10, 10, 20)], [tri(30, 10, 20, 16, 20, 20)]],
        2,
        "First",
    ),
    (
        "holes that touch each other in two corners",
        "the ground between them is an outer ring of its own",
        [[box(0, 0, 60, 60), tri(10, 30, 30, 10, 50, 30, 30, 20), tri(10, 30, 30, 40, 50, 30, 30, 50)]],
        0,
        "First",
    ),
    (
        "rooms that touch across a corner",
        "one area of four squares around a hole, which touch in corners only",
        [[box(20, 0, 20, 20), box(0, 20, 20, 20), box(40, 20, 20, 20), box(20, 40, 20, 20)], [box(0, 0, 20, 20), box(40, 40, 20, 20)]],
        5,
        "First",
    ),
    ("two rings of one area that share a side", "they become one ring, and part of a side is enough", [[box(0, 0, 10, 10), box(10, 0, 10, 10)], [box(0, 30, 10, 10), box(10, 35, 10, 10)]], 0, "First"),
    ("a ring listed twice cancels out", "twice is nothing and three times is once", [[SQUARE, SQUARE], [box(20, 0, 9, 9), box(20, 0, 9, 9)[::-1], box(20, 0, 9, 9)]], 0, "First"),
    ("a ring that goes round twice has no ground", "each place is inside twice", [[SQUARE + SQUARE], [box(0, 0, 10, 5) + tri(0, 0, 10, 0, 10, 10, 0, 10)]], 0, "First"),
    ("a star that crosses itself", "its middle is outside, and wide enough to stay", [[tri(0, -100, 59, 81, -95, -31, 95, -31, -59, 81)]], 20, "First"),
    ("a small star that crosses itself", "its middle is outside, and narrow enough to be filled", [[tri(0, -10, 6, 8, -9, -3, 9, -3, -6, 8)]], 12, "First"),
    ("an overlap goes to the first area", "three areas over one another", OVERLAPPING, 0, "First"),
    ("an overlap goes to the smallest area", "three areas over one another", OVERLAPPING, 0, "Smallest"),
    ("an overlap goes to the largest area", "three areas over one another", OVERLAPPING, 0, "Largest"),
    ("the order of the areas doesn't matter", "the same three areas, the last one first", OVERLAPPING[::-1], 0, "Smallest"),
    ("areas with the same surface and the smallest one", "the lowest number wins, though the shapes differ", [[box(5, 0, 6, 10)], [box(0, 0, 10, 6)], [box(8, 4, 12, 5)]], 0, "Smallest"),
    ("areas with the same surface and the largest one", "the lowest number wins, though the shapes differ", [[box(5, 0, 6, 10)], [box(0, 0, 10, 6)], [box(8, 4, 12, 5)]], 0, "Largest"),
    (
        "a surface counts without holes",
        "the larger outline has the smaller surface, and part of one is drawn twice",
        [[box(0, 0, 100, 100), box(5, 5, 90, 90)], [box(97, 0, 50, 50)], [box(0, 98, 60, 60), box(0, 100, 60, 57)]],
        0,
        "Smallest",
    ),
    ("an area that loses everything", "it lies under two others, and keeps its place in the list", [[box(0, 0, 20, 20)], [box(20, 0, 20, 20)], [box(10, 5, 20, 10)], [box(50, 0, 5, 5)]], 0, "First"),
    ("a gap as wide as allowed", "10 wide, and max_gap is 10", [[box(0, 0, 100, 20)], [box(0, 30, 100, 20)], [box(-10, 0, 10, 50)], [box(100, 0, 10, 50)]], 10, "First"),
    ("a gap one unit too wide", "11 wide, and max_gap is 10", [[box(0, 0, 100, 20)], [box(0, 31, 100, 20)], [box(-10, 0, 10, 51)], [box(100, 0, 10, 51)]], 10, "First"),
    ("a slot that is open at one end is no gap", "the ground outside runs into it", [[tri(0, 0, 50, 0, 50, 20, 4, 20, 4, 22, 50, 22, 50, 40, 0, 40)]], 5, "First"),
    ("a gap goes to the side that it stays closest to", "a triangle between three areas, all to the one on its longest side", [[tri(0, 0, 12, 9, 0, 40)], [tri(12, 9, 30, 4, 30, 40, 0, 40)], [tri(0, 0, 30, 0, 30, 4)]], 10, "First"),
    (
        "a crooked gap between two rooms",
        "both borders have corners of their own, and both rooms get a part",
        [[tri(0, 0, 100, 0, 100, 40, 70, 37, 30, 42, 0, 40)], [tri(0, 80, 0, 40, 25, 44, 60, 40, 100, 43, 100, 80)], [box(100, 0, 20, 80)]],
        10,
        "First",
    ),
    ("a long thin gap along many plots", "each plot gets the part in front of it", c.PLOTS, 12, "First"),
    ("a gap with an island in it", "the gap runs around a room that touches neither hall", [[LEFT], [tri(23, 13, 37, 12, 36, 27, 24, 28)], [RIGHT]], 6, "First"),
    ("a gap whose border touches itself", "it runs around a room that shares one corner with the hall", [[box(0, 0, 60, 40), box(20, 10, 20, 20)[::-1]], [tri(20, 10, 37, 13, 36, 27, 23, 27)]], 6, "First"),
    (
        "a gap that touches itself in two places",
        "a hole between two halls, with a pillar that touches both of its long ends",
        [
            [tri(0, 0, 30, 0, 30, 10, 20, 11, 20, 29, 30, 30, 30, 40, 0, 40)],
            [tri(30, 0, 60, 0, 60, 40, 30, 40, 30, 30, 40, 28, 40, 10, 30, 10)],
            [tri(30, 10, 34, 20, 26, 20)],
        ],
        14,
        "First",
    ),
    ("a narrow hole in one area is filled", "nobody else has it, so its own area gets it", [[box(0, 0, 50, 50), box(10, 10, 3, 30), box(30, 10, 12, 12)]], 5, "First"),
    ("a gap that is wide in one spot stays", "most of it is narrow, but a circle of more than max_gap fits at its end", [[box(0, 0, 100, 40), tri(10, 10, 70, 10, 70, 5, 90, 5, 90, 25, 70, 25, 70, 13, 10, 13)]], 10, "First"),
    ("two gaps that touch in a corner", "two problems with the same lowest corner, the smaller one first", [[box(0, 0, 60, 40), tri(30, 20, 50, 25, 50, 31), tri(30, 20, 50, 13, 50, 17)]], 6, "First"),
    ("an overlap beside a gap", "both are listed, and the lowest corner decides which comes first", [[box(0, 0, 30, 30)], [tri(33, 0, 60, 0, 60, 30, 33, 30)], [box(0, 28, 60, 20)], [box(0, -20, 60, 20)]], 5, "Largest"),
    ("an area beside a gap that lost its side to another one", "area 1 lies along the gap only where area 0 lies over it, so it is named and gets nothing", [[box(0, 0, 30, 30)], [box(10, 0, 20, 30)], [box(33, 0, 30, 30)], [box(0, 30, 63, 10)], [box(0, -10, 63, 10)]], 5, "First"),
    ("a gap of 10 by 10000", "as wide as allowed, and too long to look at in small steps", [[box(0, 0, 10000, 20)], [box(0, 30, 10000, 20)], [box(-10, 0, 10, 50)], [box(10000, 0, 10, 50)]], 10, "First"),
    ("a corner within a pixel of a neighbour's side", "the side is pulled to the corner, though the two areas fitted before", [[tri(0, 0, 10, -9, 10, 1)], [tri(5, 1, 9, 9, 0, 9)]], 0, "First"),
    ("an overlap and a gap that are equal in all else", "both are 120, start in one corner and lie between the same areas, and the overlap comes first", [[tri(0, 0, 20, -4, 20, 16)], [box(-20, -30, 60, 60), tri(0, 0, 20, -10, 20, 10)]], 9, "First"),
    ("two gaps that are equal in all but who gets them", "both are 120, start in one corner and lie between the same areas", [[tri(0, 0, 20, -4, 20, 4)], [box(-20, -30, 60, 60), tri(0, 0, 20, -10, 20, 4, 10, 8)]], 9, "First"),
    ("a gap with six corners on one circle", "of six sides the two longest get a part", [[tri(-25, 0, -15, -20, -40, -40, -60, 0)], [tri(-15, -20, 15, -20, 40, -40, -40, -40)], [tri(15, -20, 25, 0, 60, 0, 40, -40)], [tri(25, 0, 15, 20, 40, 40, 60, 0)], [tri(15, 20, -15, 20, -40, 40, 40, 40)], [tri(-15, 20, -25, 0, -60, 0, -40, 40)]], 60, "First"),
    (
        "as far out as it goes",
        "two areas as large as the grid that cross, and one in each corner",
        [[tri(-FAR, -FAR, FAR, FAR - 1, FAR, FAR, -FAR, FAR)], [tri(-FAR, FAR, FAR, -FAR, FAR, FAR)], [tri(-FAR, -FAR, -FAR + 1, -FAR, -FAR, -FAR + 1)], [tri(FAR, -FAR, FAR, -FAR + 2, FAR - 2, -FAR)]],
        0,
        "Smallest",
    ),
]


CASES.append(("the whole grid three times over", "twice the surface is 2 * 10^18, and the smaller ones are cut out of it", [[box(-FAR, -FAR, 2 * FAR, 2 * FAR)], [box(-FAR, -FAR, 2 * FAR, 2 * FAR)], [box(-FAR, -FAR, 2 * FAR, FAR)]], 1_000_000_000, "Smallest"))


# Edges as long as the grid that cross within a hair of a half, where floats round wrong. Found by
# moving one end of random edges until the crossing in floats and the exact one differed.
HARD_CROSSINGS = [
    [(-499999942, -338811409), (499999049, -260781040), (-247231039, -499999968), (361546896, 499999386)],
    [(-499999336, -253564032), (499999011, 302730449), (237940711, -499999345), (446587287, 499999001)],
    [(-499999059, -247903711), (499999926, 373648033), (-474465133, -499999266), (32597646, 499999654)],
    [(-499999846, -268179495), (499999374, -498054173), (459940050, -499999945), (51049676, 499999485)],
]
for i, (p, q, s, t) in enumerate(HARD_CROSSINGS):
    CASES.append((f"crossings that floats round wrong {i + 1}", "two edges as long as the grid cross within a hair of a half", [[[p, q, (q[0], FAR), (p[0], FAR)]], [[s, t, (FAR, t[1]), (FAR, s[1])]]], 0, "First"))

# ------------------------------------------------------------------------------------ the large maps


def copies_of_one_edge(copies):
    """Two squares side by side. The ring of the second runs along the shared side `copies` times,
    which is odd, so that the side is still its border."""
    first = box(0, 0, 1000, 1000)
    second = [(1000, 0), (2000, 0), (2000, 1000)] + [(1000, 1000 * (1 - i % 2)) for i in range(copies)]
    return [[first], [second]]


def many_in_one_place(count):
    return [[SQUARE]] * count


def comb(teeth, high):
    """A comb with its teeth up, and a bar across all of them."""
    ring = [(0, 0), (30 * teeth - 20, 0)]
    for i in range(teeth)[::-1]:
        x = 30 * i
        ring += [(x + 10, high), (x, high)] + ([(x, 10), (x - 20, 10)] if i else [])
    return [[ring], [box(-5, high // 2, 30 * teeth - 10, 8)]]


def needles(count):
    """Long thin triangles through nearly one place."""
    r = Random(21)
    areas = []
    for i in range(count):
        x, y = r.below(20001) - 10000, r.below(20001) - 10000
        areas.append([[(x, y), (-x + r.below(9) - 4, -y + r.below(9) - 4), (-x + r.below(9) - 4, -y + r.below(9) - 4)]])
    return areas


BIG = [
    # (name, what it is about, maker, its numbers, max_gap, rule)
    ("2,000 plots measured one by one", "every corner of every plot is off by up to 20 units", "parcels", (2000, 2500, 20), 100, "First"),
    ("2,000 plots and the largest one", "the same plots with another rule, and a max_gap of 0", "parcels", (2000, 2500, 20), 0, "Largest"),
    ("400 plots on a grid of single units", "errors as large as half a plot, so everything crosses", "parcels", (400, 12, 6), 30, "Smallest"),
    ("a hundred thousand copies of one edge", "a ring that runs back and forth along one side", "copies", (100_001,), 5, "First"),
    ("five thousand areas in one place", "all the same square, and one problem that names them all", "same", (5000,), 5, "Smallest"),
    ("a long comb with a bar across", "2,000 teeth and 4,000 crossings with one long edge each", "comb", (2000, 400), 20, "First"),
    ("200 needles through one place", "about 40,000 crossings close together", "needles", (200,), 0, "Smallest"),
]
MAKERS = {"parcels": lambda count, side, error: made_up_parcels(count, 1, side, error), "copies": copies_of_one_edge, "same": many_in_one_place, "comb": comb, "needles": needles}


def answer_to(areas, max_gap, rule):
    """The one right answer, or an error when there isn't one."""
    found = c.reference_clean(*c.flat(areas), c.Options(max_gap, rule))
    assert not found.unsure, "floats decide here"
    return found.result


MASK = 2**64 - 1
T = SQUARE[:3]
ERRORS = {
    # name: [(points, ring_ends, area_ends, max_gap, error)]
    "rings that don't fit": [
        (points, ring_ends, area_ends, 5, "InvalidRings")
        for points, ring_ends, area_ends in [
            (T, [], []), (T, [3], []), (T, [], [1]), ([], [], [0]), ([], [0], [1]), (T, [2], [1]), (T, [4], [1]), (T[:2], [2], [1]),
            (T + T, [3], [1]), (T + T, [6, 3], [2]), (T + T, [3, 3, 6], [3]), (T + T, [0, 3, 6], [3]), (T + T, [4, 6], [2]), (T + T, [MASK, 6], [2]),
            (T + T, [3, 6], [1]), (T + T, [3, 6], [3]), (T + T, [3, 6], [0, 2]), (T + T, [3, 6], [1, 1, 2]), (T + T, [3, 6], [2, 1]), (T + T, [3, 6], [2, 2]), (T + T, [3, 6], [MASK, 2]),
        ]
    ],
    "corners off the grid": [
        ([(FAR + 1, 0), (0, 5), (0, 0)], [3], [1], 5, "CoordinateOutOfRange"), ([(0, 0), (-FAR - 1, 0), (0, 5)], [3], [1], 5, "CoordinateOutOfRange"),
        ([(0, 0), (5, 0), (0, FAR + 1)], [3], [1], 5, "CoordinateOutOfRange"), (T + [(0, 0), (5, 0), (0, -FAR - 1)], [3, 6], [1, 2], 5, "CoordinateOutOfRange"),
        ([(2**31 - 1, 2**31 - 1), (-(2**31), -(2**31)), (0, 5)], [3], [1], 5, "CoordinateOutOfRange"),
    ],
    "gaps that can't be asked for": [(T, [3], [1], -1, "InvalidOption"), (T, [3], [1], 1_000_000_001, "InvalidOption"), (T, [3], [1], 2**63 - 1, "InvalidOption"), (T, [3], [1], -(2**63), "InvalidOption"), ([], [], [], -1, "InvalidOption")],
    "the first error in the table is the answer": [
        ([(FAR + 1, 0), (0, 5)], [2], [1], -1, "InvalidRings"), ([(FAR + 1, 0), (0, 5), (0, 0)], [3], [2], 5, "InvalidRings"), (T, [3], [1, 1], -1, "InvalidRings"),
        ([(FAR + 1, 0), (0, 5), (0, 0)], [3], [1], -1, "CoordinateOutOfRange"),
    ],
}


# ---------------------------------------------------------------------------------- writing the tests


def digest_of(numbers):
    digest = 0
    for number in numbers:
        digest = ((digest ^ (number & MASK)) * 0x9E3779B97F4A7C15) & MASK
        digest ^= digest >> 29
    return digest


def problem_numbers(problems):
    for p in problems:
        yield from (int(p.kind == "Gap"), len(p.areas), *p.areas, len(p.given_to), *p.given_to, p.double_area, *p.at)


class Tests:
    """The same tests in Blood and in Rust."""

    def __init__(self, blood_head, rust_head):
        self.blood, self.rust = [blood_head], [rust_head]

    def add(self, name, about, b_lines, r_lines):
        slug = "".join(ch if ch.isalnum() else "_" for ch in name.lower().replace(",", "")).strip("_").replace("__", "_")
        slug = "a_" + slug if slug[0].isdigit() else slug
        about = about[0].upper() + about[1:] + "."
        self.blood.append(f'// {about}\ntest "{name}" {{\n' + "".join(f"    {line}\n" for line in b_lines) + "}\n")
        self.rust.append(f"/// {about}\n#[test]\nfn {slug}() {{\n" + "".join(f"    {line}\n" for line in r_lines) + "}\n")

    def write(self, blood_file, rust_file):
        for lines, file, word in ((self.blood, blood_file, 'test "'), (self.rust, rust_file, "#[test]")):
            file.parent.mkdir(exist_ok=True)
            file.write_text("\n".join(lines))
            print(f"wrote {sum(part.count(word) for part in lines)} tests to {file.relative_to(ROOT)}")


def numbers(values, unit=""):
    return "[" + ", ".join(f"{v}{unit}" for v in values) + "]"


def fits_lines(areas, max_gap, rule, wanted, names=("accept_cover_fits", "fits"), locked=None, moved=None):
    """The call that compares a small map with the right answer, in both languages."""

    def text(areas, before):
        """Areas as nested lists, one area a line."""
        lines = [f"{before}[" + ", ".join(f"{before}[" + ", ".join(map(str, ring)) + "]" for ring in rings) + "]" for rings in areas]
        return [f"{before}["] + [f"    {line}," for line in lines] + ["],"]

    wanted_areas = c.nested(*wanted[:3])
    b, r = [f"{names[0]}("], [f"{names[1]}("]
    for lines, before, calls in ((b, "", [f"{max_gap}i64,", f".{rule},"]), (r, "&", [f"{max_gap},", f"{rule.upper()},"])):
        held = [] if locked is None else [f"{before}{numbers(locked, '' if before else 'u64')},"]
        lines += [f"    {line}" for line in text(areas, before) + held + calls + text(wanted_areas, before)]
        if moved is not None:
            lines.append(f"    {before}{numbers(moved, '' if before else 'u64')},")
    b += ["    ["] + [f'        accept_cover_problem("{p.kind}", {numbers(p.areas, "u64")}, {p.double_area}i64, {p.at[0]}i32, {p.at[1]}i32, {numbers(p.given_to, "u64")}),' for p in wanted.problems] + ["    ],", ")?"]
    r += ["    &["] + [f'        problem("{p.kind}", &{numbers(p.areas)}, {p.double_area}, {p.at}, &{numbers(p.given_to)}),' for p in wanted.problems] + ["    ],", ");"]
    return b, r


def write_tests():
    import tests_text as t

    tests = Tests(t.BLOOD_HEAD, t.RUST_HEAD)
    test = tests.add
    places = lambda values: "[" + ", ".join("usize::MAX" if v == MASK else str(v) for v in values) + "]"
    for name, about, areas, max_gap, rule in CASES:
        test(name, about, *fits_lines(areas, max_gap, rule, answer_to(areas, max_gap, rule)))
    makers = {"parcels": "plots", "copies": "copies_of_one_edge", "same": "many_in_one_place", "comb": "comb", "needles": "needles"}
    for name, about, maker, args, max_gap, rule in BIG:
        wanted = answer_to(MAKERS[maker](*args), max_gap, rule)
        came = [n for p in wanted.points for n in p] + wanted.ring_ends + wanted.area_ends
        listed = digest_of(problem_numbers(p._replace(given_to=()) for p in wanted.problems))
        whole = digest_of(came + list(problem_numbers(wanted.problems)))
        counts = [len(wanted.points), len(wanted.ring_ends), len(wanted.problems)]
        b_args = ", ".join(f"{a}i32" for a in args)
        test(
            name,
            about,
            [f"let map = accept_cover_{makers[maker]}({b_args})", f"accept_cover_fits_large(map, {max_gap}i64, .{rule}, {', '.join(f'{n}u64' for n in counts)}, {listed}u64, {whole}u64)?"],
            [f"let map = {makers[maker]}({', '.join(map(str, args))});", f"fits_large(&map, {max_gap}, {rule.upper()}, {counts}, {listed}, {whole});"],
        )
    abouts = {"rings that don't fit": "lists that don't rise or end in the wrong place, short rings, and areas without rings", "corners off the grid": "one coordinate beyond 500,000,000 is enough"}
    abouts |= {"gaps that can't be asked for": "below 0 and above 1,000,000,000, also when there are no areas", "the first error in the table is the answer": "each of these has two or three things wrong"}
    for name, tries in ERRORS.items():
        test(
            name,
            abouts[name],
            [f'accept_cover_refused({numbers(p)}, {numbers(r, "u64")}, {numbers(a, "u64")}, {"i64.MIN" if g == -(2**63) else f"{g}i64"}, "{e}")' for p, r, a, g, e in tries],
            [f'refused(&{numbers(p)}, &{places(r)}, &{places(a)}, {"i64::MIN" if g == -(2**63) else g}, "{e}");' for p, r, a, g, e in tries],
        )
    tests.blood.append(t.BLOOD_TAIL)
    tests.rust.append(t.RUST_TAIL)
    tests.write(BLOOD_TESTS, RUST_TESTS)


# ------------------------------------------------------------------------- the check with the referee


def check_answers():
    """Puts every expected answer before the referee, and asks whether `label_point` would call the
    same pieces gaps that the real width does."""
    everything = [(name, areas, max_gap, rule) for name, _, areas, max_gap, rule in CASES]
    everything += [(name, MAKERS[maker](*args), max_gap, rule) for name, _, maker, args, max_gap, rule in BIG]
    places = pieces = 0
    for name, areas, max_gap, rule in everything:
        found = c.reference_clean(*c.flat(areas), c.Options(max_gap, rule))
        for deep in (True, False):
            places += c.check(*c.flat(areas), (max_gap, rule), found.result, deep=deep)["places"]
        listed = {(p.at, p.double_area) for p in found.problems if p.kind == "Gap"}
        empty = [piece for piece in found.pieces[1:] if not piece.areas and len(piece.rings[0]) < 100]
        for piece in empty[:20]:
            if max_gap:
                width = c.label_width(piece.rings)
                if width is not None:  # In long thin ones it runs out of cells.
                    is_gap = (min(piece.rings[0]), sum(map(c.double_area, piece.rings))) in listed
                    assert (width <= max_gap) == is_gap, (name, piece.rings, width)
                    pieces += 1
    print(f"the referee accepts all {len(everything)} answers, with {places} places looked at; label_point agrees on {pieces} empty pieces")


if __name__ == "__main__":
    write_tests()
    if "--check" in sys.argv[1:]:
        check_answers()
