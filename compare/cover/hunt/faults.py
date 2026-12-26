"""Faults to hunt: the same mistake in the Blood and the plain Rust version, at the same place.

Each one passes the ordinary tests, and its comments fit the faulty code. `complaint` is all that
the agent hears about it: what a user sees, who isn't a programmer. `cases` are maps on which the
faulty code gives another answer than SPEC.md does: (areas, max_gap, rule). `chosen` marks those for
the tries. They come from the hardest to the easiest, as far as we expect. ../../ease/trial.py plants
them, and `../tasks.py --hunt` proves that each one is there and can be seen.
"""

NODES, FACES, GAPS, OUTLINE, MESH = "nodes", "faces", "gaps", "outline", "mesh"
FILES = {
    "blood": {
        NODES: "packages/marrow/cover_nodes.blood",
        FACES: "packages/marrow/cover_faces.blood",
        GAPS: "packages/marrow/cover_gaps.blood",
        OUTLINE: "packages/marrow/cover_outline.blood",
        MESH: "packages/fibrin/triangulate.blood",
    },
    "rust": {
        NODES: "packages/cover/src/nodes.rs",
        FACES: "packages/cover/src/faces.rs",
        GAPS: "packages/cover/src/gaps.rs",
        OUTLINE: "packages/cover/src/outline.rs",
        MESH: "packages/mesh/src/lib.rs",
    },
}


# In `rust` and `blood`: (file, before, after), or (file, before, after, how often it is there).
FAULTS = [
    {
        "name": "stale-meeting",
        "what": "A planned crossing still counts after another line has come between the two",
        "chosen": True,
        "complaint": """We clean the floor plans of a whole campus in one go. In almost all of them the result is fine, but now and then two areas still lie over each other in one spot, or a border runs across another one without a corner there. When I clean just the two areas that meet there, nothing is wrong with them. It has to do with what else is on the plan, but I can't say what.""",
        "cases": [
            ([[[(12, 5), (18, 9), (0, 0)]], [[(18, 4), (0, 8), (0, 0)]], [[(15, 6), (0, 3), (2, 1)]]], 1, "Smallest"),
            ([[[(0, 3), (8, 3), (6, 8)]], [[(0, 0), (13, 5), (7, 5)]], [[(5, 4), (15, 1), (1, 9)]]], 3, "Smallest"),
        ],
        "rust": [
            (NODES, "    /// For each line, its latest entry in `meetings`, and the line above that it meets there.\n    /// Older entries no longer count.\n    meeting: Vec<(u64, usize)>,", "    /// For each line, its latest entry in `meetings`. Older entries no longer count.\n    meeting: Vec<u64>,"),
            (NODES, "meeting: vec![(0, NONE); lines.len()]", "meeting: vec![0; lines.len()]"),
            (NODES, "self.meeting[low] = (entry, high);", "self.meeting[low] = entry;"),
            (NODES, "self.meeting[low] != (entry, self.slots[above].line)", "self.meeting[low] != entry"),
            (NODES, "self.meeting[low].1 = NONE;", "self.meeting[low] = 0;"),
        ],
        "blood": [
            (NODES, "    // For each line, its latest entry in `meetings`, and the line above that it meets there. Older\n    // entries no longer count.\n    entry: Vec<u64>\n    partner: Vec<u64>\n", "    // For each line, its latest entry in `meetings`. Older entries no longer count.\n    entry: Vec<u64>\n"),
            (NODES, "        partner: Vec.filled(count, none),\n", ""),
            (NODES, "    order.partner[low] = high\n", ""),
            (NODES, "order.entry[low] != entry || order.partner[low] != order.slots[above].line {", "order.entry[low] != entry {"),
            (NODES, "order.partner[low] = COVER_NONE", "order.entry[low] = COVER_NONE"),
        ],
    },
    {
        "name": "one-edge-erased",
        "what": "Where two halves of a mesh are joined, only one edge that no longer fits is erased on the left, and not all of them. It lies in the package that cuts gaps into triangles",
        "chosen": True,
        "complaint": """Between our plots there is sometimes a patch that belongs to nobody, with an uneven border of ten or twenty corners. It is shared out among the plots around it, and mostly that looks sensible. But for a few of them the result changes when I turn the whole drawing by a quarter, clean it and turn it back: then other plots get the patch, and one of the two results has a long tail in it. Patches with few corners have always been fine.""",
        "cases": [
            ([[[(8, 184), (18, 192), (44, 184)]], [[(13, 140), (1, 163), (8, 184)]], [[(4, 102), (0, 130), (1, 163)]], [[(12, 49), (14, 41), (26, 33), (41, 38), (8, 0), (0, 130)]], [[(41, 38), (45, 54), (44, 0)]], [[(45, 54), (48, 93), (46, 124), (43, 136), (29, 141), (44, 184), (81, 54)]]], 140, "First"),
            ([[[(89, 106), (68, 137), (38, 155), (20, 148), (5, 192), (126, 132)]], [[(1, 148), (2, 174), (5, 192)]], [[(3, 107), (0, 116), (1, 148)]], [[(4, 81), (0, 84), (0, 116)]], [[(16, 44), (1, 52), (0, 84)]], [[(16, 44), (50, 53), (61, 58), (74, 73), (24, 0)]], [[(74, 73), (84, 92), (89, 106), (110, 39)]]], 140, "First"),
        ],
        "rust": [
            (
                MESH,
                """            while left_fits && self.job[left >> 1] == self.current_job {
                let next = self.arrows[left].ccw;
                if !self.circle_holds(p, q, self.head(left), self.head(next)) {
                    break;
                }
                self.erase(left);
                left = next;
            }
""",
                """            if left_fits && self.job[left >> 1] == self.current_job {
                let next = self.arrows[left].ccw;
                if self.circle_holds(p, q, self.head(left), self.head(next)) {
                    self.erase(left);
                    left = next;
                }
            }
""",
            ),
        ],
        "blood": [
            (
                MESH,
                """        while left_fits && w.job[left >> 1] == w.current_job {
            let next = w.arrows[left].ccw
            if !w.circle_holds(p, q, w.head(left), w.head(next)) { break }
            w.erase(left)
            left = next
        }
""",
                """        if left_fits && w.job[left >> 1] == w.current_job {
            let next = w.arrows[left].ccw
            if w.circle_holds(p, q, w.head(left), w.head(next)) {
                w.erase(left)
                left = next
            }
        }
""",
            ),
        ],
    },
    {
        "name": "meeting-too-early",
        "what": "Two lines change places at the whole step nearest to their crossing, which can lie before it",
        "chosen": True,
        "complaint": """I work on a coarse grid, one step is half a metre, and there are many slanted walls. After cleaning, here and there a small corner of an area is missing, or two walls run past each other where they should share a corner. With steps of a millimetre I have hardly ever seen it in the same drawing. Moving the whole drawing to another place doesn't change where it happens.""",
        "cases": [
            ([[[(8, 0), (1, 14), (12, 0)], [(0, 0), (5, 12), (0, 5)]]], 5, "Largest"),
            ([[[(0, 0), (6, 1), (0, 6)], [(1, 1), (4, 5), (8, 7)]]], 1, "Smallest"),
        ],
        "rust": [
            (NODES, "    fn rounded_up(self, length: i64) -> i64 {\n        let (whole, rest) = self.times(length);\n        if rest > 0 { whole + 1 } else { whole }\n    }\n", ""),
            (NODES, "        if rest >= self.of - rest { whole + 1 } else { whole }\n    }\n\n}", "        if rest >= self.of - rest { whole + 1 } else { whole }\n    }\n}"),
            (NODES, "along.rounded_up(a.b.x - a.a.x)", "along.rounded(a.b.x - a.a.x)"),
            (NODES, "    /// The next crossings, by the first whole `x` at or after them: that in the high half of the\n    /// number, the lower line in the low half.", "    /// The next crossings, by the whole `x` of each: that in the high half of the number, the lower\n    /// line in the low half."),
        ],
        "blood": [
            (NODES, "priv fn cover_rounded_up(share: CoverShare, length: i64) -> i64 {\n    let got = cover_times(share, length)\n    if got.rest > 0 { got.steps + 1 } else { got.steps }\n}\n\n", ""),
            (NODES, "cover_rounded_up(along, way_a.x)", "cover_rounded(along, way_a.x)"),
            (NODES, "    // The next crossings, by the first whole `x` at or after them: that in the high half of the\n    // number, the lower line in the low half.", "    // The next crossings, by the whole `x` of each: that in the high half of the number, the lower\n    // line in the low half."),
        ],
    },
    {
        "name": "three-is-none",
        "what": "An edge that an area has three times counts as none, where only pairs cancel out",
        "chosen": True,
        "complaint": """Our coastline was drawn by hand with a very fine pen, so in places it runs back and forth within a single step of the grid. After cleaning, one island was simply gone, and another time the sea ran out over half of the land beside it. The rest of the same map is perfect. I looked at the shore in the drawing, and it is closed and doesn't look any different there.""",
        "cases": [
            ([[[(1, 0), (1, 1), (0, 0), (3, 2), (0, 2)]]], 0, "Smallest"),
            ([[[(1, 0), (2, 3), (0, 0)], [(0, 0), (1, 4), (3, 0)]]], 5, "Largest"),
        ],
        "rust": [
            (NODES, "    /// Adds the list of all areas that are in `areas` an odd number of times. Sorts `areas`.\n    pub fn push_odd(", "    /// Adds the list of the areas in `areas`, without those that cancel out. Sorts `areas`.\n    pub fn push_uncancelled("),
            (NODES, "            if same.len() % 2 == 1 {\n", "            if same.len() == 1 {\n"),
            (NODES, "    /// Adds a side with all areas that are in `areas` an odd number of times, if there are any.\n", "    /// Adds a side with the areas in `areas`, if some are left that don't cancel out.\n"),
            (NODES, "/// The edges that came in, each place once, and the areas that have them an odd number of times.\n", "/// The edges that came in, each place once, and the areas that have them as a border.\n"),
            (NODES, "self.areas.push_odd(areas);", "self.areas.push_uncancelled(areas);"),
            (NODES, "        areas.push_odd(&mut owners);", "        areas.push_uncancelled(&mut owners);"),
            (FACES, "inside.push_odd(", "inside.push_uncancelled(", 2),
        ],
        "blood": [
            (NODES, "// Adds the list of all areas that are in `areas` an odd number of times. Sorts `areas`.\npriv fn cover_push_odd(", "// Adds the list of the areas in `areas`, without those that cancel out. Sorts `areas`.\npriv fn cover_push_uncancelled("),
            (
                NODES,
                """    let start = lists.areas.len()
    for area in areas {
        // The second one of a pair takes the first one away.
        let count = lists.areas.len()
        if count > start && lists.areas[count - 1] == area {
            lists.areas.truncate(count - 1)
        } else {
            lists.areas.push(area)
        }
    }
""",
                """    for i in 0..areas.len() {
        let has_same_before = i > 0 && areas[i - 1] == areas[i]
        let has_same_after = i + 1 < areas.len() && areas[i + 1] == areas[i]
        if !has_same_before && !has_same_after { lists.areas.push(areas[i]) }
    }
""",
            ),
            (NODES, "// Adds a side with all areas that are in `areas` an odd number of times, if there are any.\n", "// Adds a side with the areas in `areas`, if some are left that don't cancel out.\n"),
            (NODES, "// The edges that came in, each place once, and the areas that have them an odd number of times.\n", "// The edges that came in, each place once, and the areas that have them as a border.\n"),
            (NODES, "    cover_push_odd(mut borders.areas", "    cover_push_uncancelled(mut borders.areas"),
            (NODES, "            cover_push_odd(mut areas", "            cover_push_uncancelled(mut areas"),
            (FACES, "cover_push_odd(", "cover_push_uncancelled(", 2),
        ],
    },
    {
        "name": "passes-over",
        "what": "A line that ends above the top of an upright edge is taken to pass over it, though it crosses lower down",
        "chosen": True,
        "complaint": """Most of our walls are straight up or straight across, and there the result is always right. But a ramp that rises through several rooms was cleaned wrong: at some walls the ramp and the room behind the wall still overlap, and at others they don't. The same plan turned on its side comes out right, and so does the mirrored one.""",
        "cases": [
            ([[[(2, 0), (2, 3), (0, 0)]], [[(1, 0), (3, 4), (0, 0)]]], 8, "First"),
            ([[[(0, 0), (3, 1), (1, 2)]], [[(2, 0), (2, 1), (0, 0)]]], 1, "Smallest"),
        ],
        "rust": [(NODES, "            if turn(a, b, upright.b) < 0 {\n                break;\n            }\n            let along = Share {", "            if b.y > upright.b.y {\n                break;\n            }\n            let along = Share {")],
        "blood": [(NODES, "            if cover_turn(line.a, line.b, upright.b) < 0 { break }\n            let along", "            if line.b.y > upright.b.y { break }\n            let along")],
    },
    {
        "name": "endless-walls",
        "what": "The distance to a side is taken to the endless line through it, so a place beyond its end counts as close",
        "chosen": True,
        "complaint": """We only want slits up to 12 cm filled, and that is what we ask for. Most courtyards and shafts stay, as they should, but every few plans one that is clearly wider than that is gone afterwards and its ground was given to the rooms around it. It is never a plain rectangle, always one with a few odd corners.""",
        "cases": [
            ([[[(0, 0), (1, 0), (0, 1)]], [[(0, 0), (2, 4), (8, 37)]], [[(1, 0), (8, 2), (2, 1)]], [[(7, 2), (10, 3), (8, 37)]]], 5, "First"),
            ([[[(0, 0), (3, 1), (0, 1)]], [[(0, 0), (2, 2), (0, 3)]], [[(2, 0), (3, 0), (3, 3)]], [[(0, 3), (3, 3), (0, 4)]]], 1, "Largest"),
        ],
        "rust": [
            (GAPS, "    /// The way to `p` from the nearest place on a side.\n", "    /// The way to `p` from a side, straight across.\n"),
            (GAPS, "        let along = along.clamp(0.0, 1.0);\n", ""),
        ],
        "blood": [
            (GAPS, "// The way to `p` from the nearest place on a side.\n", "// The way to `p` from a side, straight across.\n"),
            (GAPS, "    let part = (x * way_x + y * way_y) / (way_x * way_x + way_y * way_y)\n    let along = if part < 0.0 { 0.0 } else if part > 1.0 { 1.0 } else { part }\n", "    let along = (x * way_x + y * way_y) / (way_x * way_x + way_y * way_y)\n"),
        ],
    },
    {
        "name": "surface-with-islands",
        "what": "The surface that decides an overlap counts the ground of an island in a hole",
        "complaint": """We let the larger area win where two overlap. A ring road around a big park was given ground that belongs to the square beside it, although the square is clearly larger than the road itself. When the road isn't a full ring, the square wins as it should.""",
        "cases": [
            ([[[(0, 0), (5, 0), (5, 6), (0, 5)], [(1, 2), (2, 1), (1, 1)]], [[(0, 4), (3, 5), (3, 14), (0, 14)]]], 3, "Largest"),
        ],
        "rust": [
            (FACES, "    for (face, Face { double_area, .. }) in faces.faces.iter().enumerate() {\n        for &area in faces.inside.get(face) {\n            surface[area] += double_area;\n        }\n    }\n", "    for around in faces.loops.iter().filter(|around| around.double_area > 0) {\n        for &area in faces.inside.get(around.face) {\n            surface[area] += around.double_area;\n        }\n    }\n"),
        ],
        "blood": [
            (FACES, "    for face in 0..faces.faces.len() {\n        for area in cover_list(faces.inside, face) { surface[area] += faces.faces[face].double_area }\n    }\n", "    for around in faces.loops {\n        if around.double_area > 0 {\n            for area in cover_list(faces.inside, around.face) { surface[area] += around.double_area }\n        }\n    }\n"),
        ],
    },
    {
        "name": "crossing-in-floats",
        "what": "Where two edges cross is worked out in floats, which is one step off for some crossings halfway between two steps",
        "complaint": """We have thousands of slanted lines that cross each other. At a handful of them the lines have no corner in common afterwards: there is a corner right beside the crossing, but at least one of the two lines runs past it, and the areas overlap by next to nothing. I see nothing special about these few.""",
        "cases": [
            ([[[(0, 0), (25, 2), (0, 2)]], [[(2, 3), (27, 1), (0, 0)]]], 3, "Largest"),
        ],
        "rust": [(NODES, "        let (whole, rest) = self.times(length);\n        if rest >= self.of - rest { whole + 1 } else { whole }\n", "        (length as f64 * (self.part as f64 / self.of as f64) + 0.5).floor() as i64\n")],
        "blood": [(NODES, "    let got = cover_times(share, length)\n    if got.rest >= share.whole - got.rest { got.steps + 1 } else { got.steps }\n", "    (length.to_f64() * (share.part.to_f64() / share.whole.to_f64()) + 0.5).floor().to_i64()\n")],
    },
    {
        "name": "surface-in-floats",
        "what": "Surfaces are added up in floats, so that two large areas of the same size no longer count as the same",
        "complaint": """Two map sheets of exactly the same size overlap along a strip. The first one in the list should get it, and on small maps it does. With our sheets of a hundred kilometres the second one sometimes gets it, and whether it does depends on other areas that lie on the sheets.""",
        "cases": [
            ([[[(108189817, 5812700), (117052409, 5850337), (108191987, 10973088)]], [[(0, 0), (132849662, 0), (132849662, 79938051), (0, 79938051)]], [[(115699322, 5812698), (248548984, 5812698), (248548984, 85750749), (115699322, 85750749)]]], 0, "Smallest"),
        ],
        "rust": [
            (FACES, "let mut surface = vec![0; areas];", "let mut surface = vec![0.0; areas];"),
            (FACES, "            surface[area] += double_area;\n", "            surface[area] += *double_area as f64;\n"),
            (FACES, "    let pick = |inside: &[usize]| match rule {\n", "    let by_surface = |&a: &usize, &b: &usize| f64::total_cmp(&surface[a], &surface[b]);\n    let pick = |inside: &[usize]| match rule {\n"),
            (FACES, "inside.iter().copied().min_by_key(|&area| (surface[area], area)),", "inside.iter().copied().min_by(|a, b| by_surface(a, b).then(a.cmp(b))),"),
            (FACES, "inside.iter().copied().min_by_key(|&area| (-surface[area], area)),", "inside.iter().copied().min_by(|a, b| by_surface(b, a).then(a.cmp(b))),"),
        ],
        "blood": [
            (FACES, "    let surface = Vec.filled(areas, 0i64)\n", "    let surface = Vec.filled(areas, 0.0f64)\n"),
            (FACES, "surface[area] += faces.faces[face].double_area }", "surface[area] += faces.faces[face].double_area.to_f64() }"),
        ],
    },
    {
        "name": "toward-zero",
        "what": "A share of a way down is rounded towards zero first, so that crossings on falling edges lie one step too high",
        "complaint": """Where two slanted walls cross, the corner often ends up one step too high, and then the walls don't really meet in it. It is only so with walls that go down from left to right. I mirrored the plan, and then the other half of the crossings was wrong.""",
        "cases": [
            ([[[(0, 0), (2, 2), (0, 4)]], [[(1, 1), (0, 0), (0, 7)]]], 2, "Smallest"),
        ],
        "rust": [
            (NODES, "    /// This share of `length`, rounded down, and what is left over, as a part of `of`.\n", "    /// This share of `length` in whole steps, and what is left over, as a part of `of`.\n"),
            (NODES, "(product.div_euclid(of) as i64, product.rem_euclid(of) as i64)", "((product / of) as i64, (product % of) as i64)"),
        ],
        "blood": [
            (NODES, "// This share of `length`, rounded down, and what is left over, as a part of `whole`.\n", "// This share of `length` in whole steps, and what is left over, as a part of `whole`.\n"),
            (NODES, "    } else if rest == 0 {\n        CoverQuotient { steps: -steps.to_i64(), rest: 0 }\n    } else {\n        CoverQuotient { steps: -steps.to_i64() - 1, rest: share.whole - rest.to_i64() }\n    }\n", "    } else {\n        CoverQuotient { steps: -steps.to_i64(), rest: -rest.to_i64() }\n    }\n"),
        ],
    },
    {
        "name": "ring-starts-at-the-cut",
        "what": "A ring that is cut out of a longer one starts where it was cut, and not at its lowest corner",
        "complaint": """I compare the file from before with the one from after to see what was changed. Areas with a hole that touches the outside in a corner show up as changed, though on the map they look the same. When I clean the result once more, they show up again.""",
        "cases": [
            ([[[(3, 0), (3, 3), (0, 0)], [(0, 2), (3, 1), (0, 0)]], [[(0, 1), (3, 0), (0, 3)]]], 8, "First"),
        ],
        "rust": [
            (OUTLINE, "/// Takes the path from `start` on as a ring, which then starts at its lowest node.\n", "/// Takes the path from `start` on as a ring.\n"),
            (OUTLINE, "    let mut ring = path.split_off(start);\n", "    let ring = path.split_off(start);\n"),
            (OUTLINE, "    let lowest = (0..ring.len()).min_by_key(|&i| ring[i]).unwrap_or(0);\n    ring.rotate_left(lowest);\n", ""),
        ],
        "blood": [
            (OUTLINE, "// A ring from its lowest node on.\n", "// A ring of an area.\n"),
            (OUTLINE, "// Takes the path from `start` on as a ring, which then starts at its lowest node.\n", "// Takes the path from `start` on as a ring.\n"),
            (
                OUTLINE,
                """    let lowest = start
    for i in start..path.len() {
        place[path[i]] = COVER_NONE
        if path[i] < path[lowest] { lowest = i }
    }
    let ring: Vec<u64> = Vec.with_capacity(path.len() - start)
    for node in path[lowest..path.len()] { ring.push(node) }
    for node in path[start..lowest] { ring.push(node) }
""",
                """    for i in start..path.len() { place[path[i]] = COVER_NONE }
    let ring = path[start..path.len()].to_vec()
""",
            ),
        ],
    },
    {
        "name": "nearest-line-only",
        "what": "Of the lines that run below a node, only the nearest one is asked whether it passes the pixel",
        "complaint": """Where several borders run close together past a corner, only one of them is pulled to that corner. The others run past it, and the areas between them overlap a little.""",
        "cases": [
            ([[[(0, 0), (2, 2), (0, 0)]], [[(0, 0), (3, 2), (0, 1)]]], 0, "Smallest"),
        ],
        "rust": [(NODES, "        let mut slot = order.around(Spot { x: node.x, y: node.y - 1 }).1;\n", "        let (below, above) = order.around(node);\n        let mut slot = if below == NONE { above } else { below };\n")],
        "blood": [(NODES, "        let slot = cover_around(order, CoverSpot { x: node.x, y: node.y - 1 }).above\n", "        let around = cover_around(order, node)\n        let slot = if around.below == COVER_NONE { around.above } else { around.below }\n")],
    },
    {
        "name": "falling-is-flat",
        "what": "A steep side that goes down counts as flat, because its fall is a number below zero",
        "complaint": """Steep walls that go down from left to right are sometimes not joined to the corners that lie on them. The same walls going up are fine.""",
        "cases": [
            ([[[(1, 0), (0, 1), (0, 2)]]], 0, "Smallest"),
        ],
        "rust": [(NODES, "        (b.y - a.y).abs() <= b.x - a.x\n", "        b.y - a.y <= b.x - a.x\n")],
        "blood": [(NODES, "        if (b.y - a.y).abs() <= b.x - a.x {\n", "        if b.y - a.y <= b.x - a.x {\n")],
    },
]


def names():
    return [fault["name"] for fault in FAULTS]


def of(name):
    return next(fault for fault in FAULTS if fault["name"] == name)


def complaint(name):
    return "# Complaint\n\n" + of(name)["complaint"] + "\n"


def planted(language, name, read):
    """The texts of the files that a fault changes, with it in them. `read` gives the good text of a path."""
    texts = {}
    for file, before, after, *times in of(name)[language]:
        path = FILES[language][file]
        text = texts.get(path) or read(path)
        assert text.count(before) == (times or [1])[0], (name, language, text.count(before), before)
        texts[path] = text.replace(before, after)
    return texts
