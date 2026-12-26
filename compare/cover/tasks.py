#!/usr/bin/env python3
"""The hidden tests of the tasks `hunt` and `change`, and the proof that both tasks work.

    python3 compare/cover/tasks.py                  # writes the tests in hunt/ and change/
    python3 compare/cover/tasks.py --hunt [NAME...]  # proves the faults: tests pass, lints are silent, hidden tests fail
    python3 compare/cover/tasks.py --change          # proves the change: good, unfinished and slow solutions

What must come out is worked out by the slow reference in check.py, which also puts every answer
before the rules for locked areas. change/solution-*.patch hold one right solution in each language.
"""
import json
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

sys.dont_write_bytecode = True
sys.path[:0] = [str(Path(__file__).resolve().parent), str(Path(__file__).resolve().parent.parent / "ease")]
import cases  # noqa: E402
import check as c  # noqa: E402
import tests_text as t  # noqa: E402
import trial  # noqa: E402
from cases import FAR, MASK, NESTED, SQUARE, digest_of, numbers, problem_numbers, tri  # noqa: E402
from check import box  # noqa: E402

HERE = Path(__file__).resolve().parent
NAME = HERE.name

# ----------------------------------------------------------------------------------- locked areas

STRIP = [[box(0, 0, 200, 50)], [box(0, 54, 90, 40)], [box(90, 54, 110, 40)], [box(-10, 0, 10, 94)], [box(200, 0, 10, 94)]]
# Two halls and a pillar between them, whose gap touches itself in (30, 10).
PILLAR = [
    [tri(0, 0, 30, 0, 30, 10, 20, 10, 20, 30, 30, 30, 30, 40, 0, 40)],
    [tri(30, 0, 60, 0, 60, 40, 30, 40, 30, 30, 40, 30, 40, 10, 30, 10)],
    [tri(30, 10, 36, 20, 24, 20)],
]
TWINS = [[tri(0, 0, 20, -4, 20, 4)], [box(-20, -30, 60, 60), tri(0, 0, 20, -10, 20, 4, 10, 8)]]

LOCKED = [
    # (name, what it is about, areas, locked, max_gap, rule)
    ("no locked areas", "the same as without the word, and nothing is moved, though edges are bent", [[tri(0, 0, 40, 13, 40, 40, 0, 40)], [tri(0, -20, 30, -20, 10, 30)]], [], 5, "First"),
    ("a locked area wins from a lower number", "the rule would give it to area 0", [[box(0, 0, 40, 30)], [box(30, 10, 30, 10)]], [1], 0, "First"),
    ("a locked hall wins from the rooms in it", "though the smallest should win, and one of the rooms lies half outside", [[box(0, 0, 100, 100)], [box(20, 20, 60, 60)], [box(90, 40, 20, 20)]], [0], 0, "Smallest"),
    ("one locked area among three", "the other two still share out their own overlap by the rule", [[box(0, 0, 40, 30)], [box(20, 10, 40, 10)], [box(30, -5, 40, 50)]], [1], 0, "Largest"),
    (
        "surfaces are those before the locked area took its share",
        "area 0 is the larger one of the two only with what it loses",
        [[box(0, 0, 60, 20)], [box(50, 0, 40, 25)], [box(-10, -10, 40, 50)]],
        [2],
        0,
        "Largest",
    ),
    ("two locked areas that overlap", "both keep the piece, and it is listed as not solved", [[box(0, 0, 40, 30)], [box(30, 10, 30, 10)]], [0, 1], 0, "First"),
    (
        "two locked areas over a third one",
        "it loses its ground to both, and where both of them lie it is named but nobody wins",
        [[box(0, 0, 100, 60)], [box(20, 10, 40, 30)], [box(50, 20, 30, 30)]],
        [2, 1],
        0,
        "First",
    ),
    ("a locked room in a locked hall", "the hall comes out whole, without a hole", NESTED, [0, 1], 0, "Smallest"),
    ("the same locked area twice", "they have all their sides in common, and a neighbour shares some", [[box(0, 0, 50, 50)], [box(50, 10, 20, 20)], [box(0, 0, 50, 50)]], [0, 2], 5, "First"),
    (
        "locked areas in a row that each overlap the next",
        "with holes, one of them just around the end of another area",
        [[box(0, 0, 40, 40), box(10, 10, 20, 20)], [box(30, 5, 40, 30)], [box(60, 0, 40, 40), box(65, 5, 30, 30)], [box(10, 15, 85, 5)]],
        [0, 1, 2, 3],
        3,
        "Largest",
    ),
    ("a locked area doesn't get the gap beside it", "it has the longest side along it", STRIP, [0], 5, "First"),
    ("a gap beside a locked area is shared out", "two areas below it get their part, and the locked one above gets none", [[box(0, 0, 100, 50)], [box(100, 0, 100, 50)], [box(0, 54, 200, 40)], [box(-10, 0, 10, 94)], [box(200, 0, 10, 94)]], [2], 5, "First"),
    ("a gap with one area that may grow", "a short side is enough for all of it", STRIP, [4, 0, 1, 2], 5, "First"),
    ("a gap between locked areas only stays", "it is listed all the same", STRIP, [0, 1, 2, 3, 4], 5, "First"),
    ("a narrow hole in a locked area stays", "and one in its neighbour is filled", [[box(0, 0, 50, 50), box(10, 10, 3, 30)], [box(50, 0, 50, 50), box(60, 10, 3, 30)]], [0], 5, "First"),
    (
        "a side that was lost to a locked area doesn't count",
        "area 1 is named beside the gap, but the ground there belongs to area 0",
        [[box(0, 0, 30, 30)], [box(10, 5, 20, 20)], [box(33, 0, 30, 30)], [box(0, 30, 63, 10)], [box(0, -10, 63, 10)]],
        [0, 2, 3, 4],
        5,
        "Smallest",
    ),
    (
        "a side that is left over counts",
        "area 1 lost most of its side to area 0, and what is left wins the whole gap",
        [[box(0, 0, 30, 30)], [box(10, 5, 20, 40)], [box(33, 0, 30, 45)], [box(0, 45, 63, 10)], [box(0, -10, 63, 10)]],
        [0, 2, 3, 4],
        5,
        "Smallest",
    ),
    ("a gap that touches itself beside a locked area", "a hall is locked, and the other two share the gap", PILLAR, [0], 14, "First"),
    ("a gap that touches itself between locked areas", "nobody gets it", PILLAR, [1, 2, 0], 14, "First"),
    ("a corner that pulls a locked side", "the corner of area 1 lies half a unit beside it, so area 0 is moved and area 2 isn't", [[tri(0, 0, 11, 1, 0, 20)], [tri(5, 0, 11, -9, 9, 0)], [box(30, 0, 9, 9)]], [2, 0], 0, "First"),
    (
        "locked areas that cross between the steps",
        "both are moved by their crossings, and the one with straight sides isn't",
        [[tri(0, 0, 50, 21, 0, 40)], [tri(20, -10, 33, 50, 60, 50)], [box(-20, -20, 100, 80)]],
        [0, 1, 2],
        0,
        "Largest",
    ),
    ("new corners on a straight line move nothing", "on an upright side, a level one and a slanted one", [[tri(0, 0, 30, 0, 30, 30)], [tri(10, 10, 20, 20, 0, 20)], [tri(10, 0, 20, 0, 15, -9)], [tri(30, 7, 40, 7, 40, 9)]], [0], 0, "First"),
    (
        "a bent edge that is there twice moves nothing",
        "area 0 has a spike that folds back on itself, and area 1 has a corner beside it",
        [[tri(0, 0, 11, 1, 0, 0, 0, 20, -20, 20, -20, 0)], [tri(5, 0, 11, -9, 9, 0)]],
        [0],
        0,
        "First",
    ),
    ("a locked area that rounding flattens", "it is moved and has no rings left", [[tri(0, 0, 10, 1, 5, 0)], [box(0, 5, 9, 9)]], [0, 1], 0, "First"),
    ("a problem that stays comes before one that is solved", "two gaps that are equal in all else, but area 0 lost its side along the upper one", TWINS + [[tri(0, 0, 15, 0, 20, 4), tri(0, 0, 10, -20, 20, -10)]], [1, 2], 9, "First"),
    ("locked numbers in any order and more than once", "all three are moved, and listed once each", [[tri(0, 0, 50, 21, 0, 40)], [tri(20, -10, 33, 50, 60, 50)], [tri(-3, 7, 70, 12, 70, 30)]], [2, 0, 2, 1, 0], 4, "First"),
]

BIG_LOCKED = [
    # (name, what it is about, count of plots, side, error, which are locked: (every, from), max_gap, rule)
    ("2,000 plots with every third one locked", "corners off by up to 20 units", (2000, 2500, 20), (3, 1), 100, "First"),
    ("400 plots on single units with every second one locked", "errors as large as half a plot, so many locked ones overlap", (400, 12, 6), (2, 0), 30, "Smallest"),
    ("30,000 locked plots that all overlap their neighbours", "it must not take the time of the whole map for each of them", (30000, 2500, 20), (1, 0), 100, "Largest"),
]

T = SQUARE[:3]
LOCKED_ERRORS = [
    # (points, ring_ends, area_ends, locked, max_gap, error)
    (T, [3], [1], [1], 5, "InvalidOption"),
    (T, [3], [1], [0, MASK], 5, "InvalidOption"),
    ([], [], [], [0], 5, "InvalidOption"),
    (T, [3], [1], [0], -1, "InvalidOption"),
    ([(FAR + 1, 0), (0, 5), (0, 0)], [3], [1], [7], 5, "CoordinateOutOfRange"),
    (T, [3], [2], [7], 5, "InvalidRings"),
]

BLOOD_LOCKED_HEAD = '''namespace marrow

// Written by compare/cover/tasks.py. Change that file, not this one. The functions that start with
// `accept_cover_` are in cover_acceptance_tests.blood.

// On a small map. `wanted` is the one right answer.
priv fn accept_locked_fits(
    areas: Vec<Vec<Vec<(i32, i32)>>>,
    locked: Vec<u64>,
    max_gap: i64,
    overlaps: OverlapRule,
    wanted: Vec<Vec<Vec<(i32, i32)>>>,
    moved: Vec<u64>,
    listed: Vec<str>,
) fails { CoverError } {
    let map = accept_cover_map(areas)
    let result = cover_clean_locked(map.points, map.ring_ends, map.area_ends, locked, CoverOptions { max_gap, overlaps })?
    let cover = result.cover.clone()
    let found = accept_cover_problems(cover.problems)
    let came = AcceptCoverMap { points: cover.points.clone(), ring_ends: cover.ring_ends.clone(), area_ends: cover.area_ends.clone() }
    let right = accept_cover_map(wanted)
    assert came.area_ends == right.area_ends
    for area in 0u64..areas.len() {
        assert accept_cover_sides(came, area) == accept_cover_sides(right, area)
    }
    assert came.ring_ends == right.ring_ends
    assert found == listed
    assert result.moved == moved
    if locked.len() == 0u64 {
        assert cover == cover_clean(map.points, map.ring_ends, map.area_ends, CoverOptions { max_gap, overlaps })?
    }
}

priv fn accept_locked_refused(points: Vec<(i32, i32)>, ring_ends: Vec<u64>, area_ends: Vec<u64>, locked: Vec<u64>, max_gap: i64, wanted: str) {
    let corners = accept_cover_corners(points)
    let found = ""
    try {
        let _ = cover_clean_locked(corners, ring_ends, area_ends, locked, CoverOptions { max_gap, overlaps: .First })?
    } catch {
        error => found = accept_cover_error(error),
    }
    assert found == wanted
}

// On a map where every `every`th area is locked, from `first` on: how many corners, rings, problems
// and moved areas come out, and a digest of every number in the one right answer.
priv fn accept_locked_fits_large(
    map: AcceptCoverMap,
    every: u64,
    first: u64,
    max_gap: i64,
    overlaps: OverlapRule,
    counts: Vec<u64>,
    wanted: u64,
) fails { CoverError } {
    let locked: Vec<u64> = []
    for area in 0u64..map.area_ends.len() {
        if area % every == first { locked.push(area) }
    }
    let result = cover_clean_locked(map.points, map.ring_ends, map.area_ends, locked, CoverOptions { max_gap, overlaps })?
    let found: Vec<u64> = [result.cover.points.len(), result.cover.ring_ends.len(), result.cover.problems.len(), result.moved.len()]
    assert found == counts
    let digest = 0u64
    for p in result.cover.points {
        accept_cover_digest(mut digest, p.x.to_i64())
        accept_cover_digest(mut digest, p.y.to_i64())
    }
    for end in result.cover.ring_ends { accept_cover_digest(mut digest, end.to_i64()) }
    for end in result.cover.area_ends { accept_cover_digest(mut digest, end.to_i64()) }
    for area in result.moved { accept_cover_digest(mut digest, area.to_i64()) }
    accept_cover_digest_problems(mut digest, result.cover.problems)
    assert digest == wanted
}
'''

RUST_LOCKED_HEAD = '''
/// On a small map. `wanted` is the one right answer.
fn locked_fits(areas: Areas, locked: &[usize], max_gap: i64, overlaps: OverlapRule, wanted: Areas, moved: &[usize], listed: &[String]) {
    let map = Map::from(areas);
    let options = CoverOptions { max_gap, overlaps };
    let result = match cover_clean_locked(&map.points, &map.ring_ends, &map.area_ends, locked, options) {
        Ok(result) => result,
        Err(error) => panic!("{}", name(error)),
    };
    if locked.is_empty() {
        assert_eq!(result.cover, clean(&map, max_gap, overlaps));
    }
    let LockedCover { cover, moved: found } = result;
    let came = Map { points: cover.points, ring_ends: cover.ring_ends, area_ends: cover.area_ends };
    let wanted = Map::from(wanted);
    assert_eq!(came.area_ends, wanted.area_ends, "area_ends");
    for area in 0..areas.len() {
        assert_eq!(came.sides(area), wanted.sides(area), "area {area}");
    }
    assert_eq!(came.ring_ends, wanted.ring_ends, "ring_ends");
    assert_eq!(problems(&cover.problems), listed);
    assert_eq!(found, moved, "moved");
}

fn locked_refused(points: &[(i32, i32)], ring_ends: &[usize], area_ends: &[usize], locked: &[usize], max_gap: i64, wanted: &str) {
    let points: Vec<GridPoint> = points.iter().map(|&(x, y)| GridPoint { x, y }).collect();
    let options = CoverOptions { max_gap, overlaps: FIRST };
    let found = cover_clean_locked(&points, ring_ends, area_ends, locked, options).err().map(name);
    assert_eq!(found, Some(wanted), "{points:?} {ring_ends:?} {area_ends:?} {locked:?} {max_gap}");
}

/// On a map where every `every`th area is locked, from `first` on: how many corners, rings, problems
/// and moved areas come out, and a digest of every number in the one right answer.
fn locked_fits_large(map: &Map, every: usize, first: usize, max_gap: i64, overlaps: OverlapRule, counts: [usize; 4], wanted: u64) {
    let locked: Vec<usize> = (first..map.area_ends.len()).step_by(every).collect();
    let options = CoverOptions { max_gap, overlaps };
    let result = match cover_clean_locked(&map.points, &map.ring_ends, &map.area_ends, &locked, options) {
        Ok(result) => result,
        Err(error) => panic!("{}", name(error)),
    };
    let LockedCover { cover, moved } = result;
    assert_eq!([cover.points.len(), cover.ring_ends.len(), cover.problems.len(), moved.len()], counts);
    let mut digest = 0;
    for p in &cover.points {
        add(&mut digest, p.x.into());
        add(&mut digest, p.y.into());
    }
    for &number in cover.ring_ends.iter().chain(&cover.area_ends).chain(&moved) {
        add(&mut digest, number as i64);
    }
    add_problems(&mut digest, &cover.problems);
    assert_eq!(digest, wanted);
}
'''


def right_answer(areas, locked, max_gap, rule, whole=True):
    came = c.flat(areas)
    found = c.reference_clean(*came, (max_gap, rule), locked)
    assert not found.unsure, "floats decide here"
    if whole:
        c.check_locked(*came, locked, (max_gap, rule), found.result, found.moved, whole=False)
    return found.result, found.moved


def rust_head(file):
    # Not every test file uses all of these.
    first, rest = t.RUST_HEAD.split("\n", 1)
    return first.replace("cases.py", "tasks.py") + "\n#![allow(dead_code)]\n" + rest


def write_locked_tests():
    tests = cases.Tests(BLOOD_LOCKED_HEAD, rust_head("locked.rs") + RUST_LOCKED_HEAD)
    for name, about, areas, locked, max_gap, rule in LOCKED:
        wanted, moved = right_answer(areas, locked, max_gap, rule)
        tests.add(name, about, *cases.fits_lines(areas, max_gap, rule, wanted, ("accept_locked_fits", "locked_fits"), locked, moved))
    for name, about, plots, (every, first), max_gap, rule in BIG_LOCKED:
        areas = cases.MAKERS["parcels"](*plots)
        wanted, moved = right_answer(areas, range(first, len(areas), every), max_gap, rule, whole=len(areas) < 1000)
        came = [n for p in wanted.points for n in p] + wanted.ring_ends + wanted.area_ends + moved
        digest = digest_of(came + list(problem_numbers(wanted.problems)))
        counts = [len(wanted.points), len(wanted.ring_ends), len(wanted.problems), len(moved)]
        tests.add(
            name,
            about,
            [f"let map = accept_cover_plots({', '.join(f'{n}i32' for n in plots)})", f"accept_locked_fits_large(map, {every}u64, {first}u64, {max_gap}i64, .{rule}, {numbers(counts, 'u64')}, {digest}u64)?"],
            [f"let map = plots({', '.join(map(str, plots))});", f"locked_fits_large(&map, {every}, {first}, {max_gap}, {rule.upper()}, {counts}, {digest});"],
        )
    places = lambda values: "[" + ", ".join("usize::MAX" if v == MASK else str(v) for v in values) + "]"
    tests.add(
        "locked areas that aren't there",
        "a number that no area has is the last of the errors",
        [f'accept_locked_refused({numbers(p)}, {numbers(r, "u64")}, {numbers(a, "u64")}, {numbers(k, "u64")}, {g}i64, "{e}")' for p, r, a, k, g, e in LOCKED_ERRORS],
        [f'locked_refused(&{numbers(p)}, &{places(r)}, &{places(a)}, &{places(k)}, {g}, "{e}");' for p, r, a, k, g, e in LOCKED_ERRORS],
    )
    tests.write(HERE / "change/locked_tests.blood", HERE / "change/locked.rs")


# ------------------------------------------------------------------------------------------ faults

FAULTS = trial.faults_of(NAME)


def write_hunt_tests():
    head = "namespace marrow\n\n// Written by compare/cover/tasks.py. Change hunt/faults.py, not this file. The functions that start\n// with `accept_cover_` are in cover_acceptance_tests.blood.\n"
    tests = cases.Tests(head, rust_head("hunt.rs"))
    for fault in FAULTS.FAULTS:
        for i, (areas, max_gap, rule) in enumerate(fault["cases"], 1):
            about = f"goes wrong with the fault `{fault['name']}`"
            tests.add(f"hunt {fault['name'].replace('-', ' ')} {i}", about, *cases.fits_lines(areas, max_gap, rule, cases.answer_to(areas, max_gap, rule)))
    tests.write(HERE / "hunt/hunt_tests.blood", HERE / "hunt/hunt.rs")


def own_test(language, areas, max_gap, rule):
    """A test as an agent could add it to the ordinary ones."""
    wanted = c.nested(*cases.answer_to(areas, max_gap, rule)[:3])
    if language == "blood":
        return f'\ntest "a map from a complaint" {{\n    assert cover_test_once({areas}, {max_gap}, .{rule})?.areas == {wanted}\n}}\n'
    nested = lambda areas: str(areas).replace("[", "vec![")
    return f"\n#[test]\nfn a_map_from_a_complaint() {{\n    let (areas, _) = clean_once(&{nested(areas)}, {max_gap}, {rule});\n    let wanted: Vec<Vec<Ring>> = {nested(wanted)};\n    assert_eq!(areas, wanted);\n}}\n"


def findings(language, folder):
    """What check and lint say about a folder: nothing, when all is well."""
    commands = [["blood", "check"], ["blood", "lint"]] if language == "blood" else [["cargo", "clippy", "--all-targets", "--quiet"]]
    said = ""
    for command in commands:
        run = subprocess.run(command, cwd=folder, capture_output=True, text=True)
        said += "" if language == "blood" and run.returncode == 0 and "ok:" in run.stdout and "warning" not in run.stdout else run.stdout + run.stderr
    return said


def prove_hunt(names):
    for name in names or FAULTS.names():
        fault = FAULTS.of(name)
        for language in ("rust", "blood"):
            part = trial.part_of(NAME)[language]
            with tempfile.TemporaryDirectory(prefix="prove-") as home:
                folder = Path(home) / "try"
                trial.new(NAME, "hunt", language, folder, name)
                passed, failed, note = trial.run_tests(language, folder)
                assert passed and not failed, (name, language, "ordinary tests", failed, note)
                assert not findings(language, folder), findings(language, folder)
                before = trial.score(folder)
                own = [test for test in before["failed"] if name.replace("-", " ") in test.replace("_", " ")]
                assert len(own) == len(fault["cases"]) and not before["fixed"] and not before["own_tests_see_the_fault"], before
                # Now as if the agent had found it.
                good = Path(home) / "good"
                trial.copy_package(language, part, good)
                for path, text in trial.code_of(part, good).items():
                    (folder / path).write_text(text)
                file = trial.home_of(part, folder) / part["tests"]
                file.write_text(file.read_text() + own_test(language, *fault["cases"][0]))
                after = trial.score(folder)
                assert after["fixed"] and after["own_tests_see_the_fault"] and not after["failed"], after
                print(f"{name}, {language}: {passed} ordinary tests pass, check and lint are silent, {before['hidden_failed']} of {before['hidden_failed'] + before['hidden_passed']} hidden tests fail ({len(own)} written for it), a repair changes {sum(after['lines_changed'].values())} lines", flush=True)


# ---------------------------------------------------------------------------------- the change

# Ways to get the change wrong, planted in the Rust solution: (what is wrong, file, before, after).
TRAPS = [
    ("the lowest of several locked areas gets the piece", "faces.rs", "        if keepers.is_empty() {\n", "        keepers.truncate(1);\n        if keepers.is_empty() {\n"),
    ("a piece that stays is said to go to the areas that keep it", "lib.rs", "        [owner] => vec![*owner],\n        _ => Vec::new(),\n", "        owners => owners.to_vec(),\n"),
    ("a locked area grows into a gap", "lib.rs", "            &[owner] if !is_locked[owner] => owner,\n", "            &[owner] => owner,\n"),
    ("a gap that nobody gets isn't listed", "lib.rs", "        problems.push(describe_gap(&net, &faces, &gap, given_to));\n", "        if !given_to.is_empty() {\n            problems.push(describe_gap(&net, &faces, &gap, given_to));\n        }\n"),
    ("an area that lost its side along a gap still gets a part of it", "lib.rs", "            &[owner] if !is_locked[owner] => owner,\n            _ => NONE,\n", "            &[owner] if !is_locked[owner] => owner,\n            _ => faces.inside.get(faces.of_arrow(arrow)).iter().copied().find(|&area| !is_locked[area]).unwrap_or(NONE),\n"),
    ("rounding isn't reported", "lib.rs", "    moved.retain(|&area| is_locked[area]);\n", "    moved.clear();\n"),
    ("every new corner counts as moved", "nodes.rs", "        if run.iter().any(|&pass| turn(nodes[side.low], nodes[side.high], nodes[node_of(pass)]) != 0) {\n", "        if run.len() > 2 {\n"),
    ("areas that aren't locked are listed as moved", "lib.rs", "    moved.retain(|&area| is_locked[area]);\n", ""),
    ("surfaces leave out what lies in locked areas", "faces.rs", "        for &area in faces.inside.get(face) {\n            surface[area] += double_area;\n        }\n", "        for &area in faces.inside.get(face) {\n            if !faces.inside.get(face).iter().any(|&other| is_locked[other]) {\n                surface[area] += double_area;\n            }\n        }\n"),
    ("a number that comes twice is unlocked again", "lib.rs", "        *is_locked.get_mut(area).ok_or(CoverError::InvalidOption)? = true;\n", "        *is_locked.get_mut(area).ok_or(CoverError::InvalidOption)? ^= true;\n"),
    ("a locked area that isn't there is left out", "lib.rs", "        *is_locked.get_mut(area).ok_or(CoverError::InvalidOption)? = true;\n", "        if let Some(locked) = is_locked.get_mut(area) {\n            *locked = true;\n        }\n"),
    ("areas that overlap are traced as if they didn't", "lib.rs", "        owners.iter().for_each(|&area| overlaps[area] = true);\n", "        owners.iter().for_each(|&area| overlaps[area] = false);\n"),
    ("each overlapping area is traced in a net of the whole map", "outline.rs", "        numbers.dedup();\n", "        numbers.dedup();\n        numbers = (0..net.nodes.len()).collect();\n"),
]


def prove_change():
    answers = json.dumps(json.loads((HERE / "change/key.json").read_text()))
    for language in ("rust", "blood"):
        with tempfile.TemporaryDirectory(prefix="prove-") as home:
            folder = Path(home) / "try"
            trial.new(NAME, "change", language, folder)
            before = trial.score(folder)
            assert before["acceptance_failed"] and before["questions_right"] == 0, before
            print(f"{language}, untouched: {before['acceptance_passed']} hidden tests pass, {before['acceptance_failed']} fail, {before['acceptance_note']}")
            subprocess.run(["patch", "-p1", "--quiet", "-i", HERE / f"change/solution-{language}.patch"], cwd=folder, check=True)
            (folder / "answers.json").write_text(answers)
            assert not findings(language, folder), findings(language, folder)
            after = trial.score(folder)
            assert not after["acceptance_failed"] and after["questions_right"] == after["questions"], after
            print(f"{language}, solution: {after['acceptance_passed']} hidden tests pass, {after['questions_right']} questions right", flush=True)
            if language == "blood":
                continue
            part = trial.part_of(NAME)[language]
            code = trial.code_of(part, folder)
            for what, file, old, new in TRAPS:
                path = f"packages/cover/src/{file}"
                assert code[path].count(old) == 1, (what, code[path].count(old))
                names = []
                passed, failed, note = trial.try_tests(language, part, {**code, path: code[path].replace(old, new)}, trial.tests_of(part, "change_acceptance"), names)
                print(f"    {what}: {failed} hidden tests fail {note}", flush=True)
                assert failed, what


if __name__ == "__main__":
    if sys.argv[1:2] == ["--hunt"]:
        prove_hunt(sys.argv[2:])
    elif sys.argv[1:] == ["--change"]:
        prove_change()
    elif len(sys.argv) == 1:
        write_locked_tests()
        write_hunt_tests()
    else:
        sys.exit(__doc__)
