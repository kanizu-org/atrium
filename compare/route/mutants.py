"""Planted bugs: the same small mistake in the Blood and the plain Rust version.

Each entry is (what is wrong, Blood before, Blood after, Rust before, Rust after). A set of tests
that passes on the right code is scored by how many of these it turns red.
"""

BLOOD = "packages/capillary/route.blood"
RUST = "compare/route/rust/src/lib.rs"

MUTANTS = [
    (
        "negative link costs are accepted",
        "if !l.cost.is_finite() || l.cost < 0.0 {",
        "if !l.cost.is_finite() {",
        "if !l.cost.is_finite() || l.cost < 0.0 {",
        "if !l.cost.is_finite() {",
    ),
    (
        "infinite link costs are accepted",
        "if !l.cost.is_finite() || l.cost < 0.0 {",
        "if l.cost.is_nan() || l.cost < 0.0 {",
        "if !l.cost.is_finite() || l.cost < 0.0 {",
        "if l.cost.is_nan() || l.cost < 0.0 {",
    ),
    (
        "one-way links are treated as two-way",
        "if !l.one_way && l.from != l.to {\n            let ti = l.to.to_u64()\n            let pos_t",
        "if l.from != l.to {\n            let ti = l.to.to_u64()\n            let pos_t",
        "if !l.one_way && l.from != l.to {\n                let ti = l.to as usize;\n                let pos_t",
        "if l.from != l.to {\n                let ti = l.to as usize;\n                let pos_t",
    ),
    (
        "two-way links are only traversable forward",
        "if !l.one_way && l.from != l.to {\n            let ti = l.to.to_u64()\n            counts[ti]",
        "if false && !l.one_way && l.from != l.to {\n            let ti = l.to.to_u64()\n            counts[ti]",
        "if !l.one_way && l.from != l.to {\n                counts[l.to as usize] += 1;",
        "if false && !l.one_way && l.from != l.to {\n                counts[l.to as usize] += 1;",
    ),
    (
        "closed links are ignored during search",
        "if has_closed && is_closed(closed_bits, e.link) {",
        "if false && has_closed && is_closed(closed_bits, e.link) {",
        "if has_closed && is_closed(closed_bits, e.link) {",
        "if false && has_closed && is_closed(closed_bits, e.link) {",
    ),
    (
        "closed link indices above 63 wrap into the first bitset word",
        "let idx = c.to_u64() >> 6u64",
        "let idx = 0u64",
        "let idx = (c as usize) >> 6;",
        "let idx = 0;",
    ),
    (
        "out-of-range closed link indices are silently ignored",
        "if c >= link_count {\n            fail RouteError.LinkOutOfRange",
        "if false && c >= link_count {\n            fail RouteError.LinkOutOfRange",
        "if c >= link_count {\n            return Err(RouteError::LinkOutOfRange",
        "if false && c >= link_count {\n            return Err(RouteError::LinkOutOfRange",
    ),
    (
        "tie-breaking ignores hop count at equal cost",
        "else if next_hops < cur.hops {\n                    true\n                } else if next_hops > cur.hops {\n                    false\n                }",
        "else if false {\n                    true\n                } else if false {\n                    false\n                }",
        "else if next_hops < cur.hops {\n                        true\n                    } else if next_hops > cur.hops {\n                        false\n                    }",
        "else if false {\n                        true\n                    } else if false {\n                        false\n                    }",
    ),
    (
        "tie-breaking ignores start node ID at equal cost and hops",
        "top.start < cur.start",
        "false",
        "top.start < cur.start",
        "false",
    ),
    (
        "tie-breaking prefers larger parent node ID instead of smaller",
        "if u < cur.parent_node || (u == cur.parent_node && e.link < cur.parent_link) {",
        "if u > cur.parent_node || (u == cur.parent_node && e.link < cur.parent_link) {",
        "&& (u < cur.parent_node\n                            || (u == cur.parent_node && e.link < cur.parent_link))",
        "&& (u > cur.parent_node\n                            || (u == cur.parent_node && e.link < cur.parent_link))",
    ),
    (
        "tie-breaking prefers larger parallel link ID instead of smaller",
        "u == cur.parent_node && e.link < cur.parent_link",
        "u == cur.parent_node && e.link > cur.parent_link",
        "u == cur.parent_node && e.link < cur.parent_link",
        "u == cur.parent_node && e.link > cur.parent_link",
    ),
    (
        "nearest_of prefers larger target ID on tie",
        "else {\n                t < best\n            }",
        "else {\n                t > best\n            }",
        "else {\n                    t < best\n                };",
        "else {\n                    t > best\n                };",
    ),
    (
        "nearest_of ignores hop count when two targets tie on cost",
        "else if st.hops != bs.hops {\n                st.hops < bs.hops\n            }",
        "else if false {\n                st.hops < bs.hops\n            }",
        "else if st.hops != bs.hops {\n                    st.hops < bs.hops\n                }",
        "else if false {\n                    st.hops < bs.hops\n                }",
    ),
    (
        "cost_to returns None instead of NodeOutOfRange for an out-of-range node",
        "pub fn ShortestTree.cost_to(tree: ShortestTree, target: u32) -> Option<f64> fails { RouteError } {\n    if target >= tree.nodes {\n        fail RouteError.NodeOutOfRange { node: target }\n    }",
        "pub fn ShortestTree.cost_to(tree: ShortestTree, target: u32) -> Option<f64> fails { RouteError } {\n    if target >= tree.nodes {\n        return .None\n    }",
        "pub fn cost_to(&self, target: u32) -> Result<Option<f64>, RouteError> {\n        if target >= self.nodes {\n            return Err(RouteError::NodeOutOfRange { node: target });\n        }",
        "pub fn cost_to(&self, target: u32) -> Result<Option<f64>, RouteError> {\n        if target >= self.nodes {\n            return Ok(None);\n        }",
    ),
]


def plant(source, language, index):
    """`source` with bug `index` in it."""
    entry = MUTANTS[index]
    before, after = (entry[1], entry[2]) if language == "blood" else (entry[3], entry[4])
    assert source.count(before) == 1, (entry[0], language, source.count(before))
    return source.replace(before, after)
