"""Planted bugs: the same small mistake in the Blood and the plain Rust version.

Each entry is (what is wrong, Blood before, Blood after, Rust before, Rust after). A set of tests
that passes on the right code is scored by how many of these it turns red.
"""

BLOOD = "packages/plasma/step.blood"
RUST = "compare/step/rust/src/lib.rs"

MUTANTS = [
    (
        "tabs don't count as blanks",
        r"if b == ' ' || b == '\n' || b == '\r' || b == '\t' {",
        r"if b == ' ' || b == '\n' || b == '\r' {",
        r"b' ' | b'\t' | b'\r' | b'\n' => self.at += 1,",
        r"b' ' | b'\r' | b'\n' => self.at += 1,",
    ),
    (
        "a comment may end with the star it began with",
        'std.bytes.find(bytes, at + 2u64, bytes.len(), b"*/")',
        'std.bytes.find(bytes, at + 1u64, bytes.len(), b"*/")',
        "let body = &self.bytes[self.at + 2..];",
        "let body = &self.bytes[self.at + 1..];",
    ),
    (
        "anything may follow the end of the file",
        "    if at < bytes.len() {\n        fail unexpected(at)\n    }\n}",
        "}",
        "        if self.at < self.bytes.len() {\n            return Err(self.unexpected());\n        }\n        Ok(())",
        "        Ok(())",
    ),
    (
        "only the first data section is read",
        "if peek(bytes, mut at)? == 'D' {",
        "if peek(bytes, mut at)? == 'd' {",
        "if self.peek()? != b'D' {",
        "if self.peek()? != b'd' {",
    ),
    (
        "digits aren't allowed in names",
        "if is_name_start(b) || is_digit(b) {",
        "if is_name_start(b) {",
        "while matches!(self.byte()?, b'A'..=b'Z' | b'_' | b'0'..=b'9') {",
        "while matches!(self.byte()?, b'A'..=b'Z' | b'_') {",
    ),
    (
        "only the first of several records side by side is kept",
        "            records.push(read_record(bytes, mut at)?)\n            if peek",
        "            let next = read_record(bytes, mut at)?\n            if records.is_empty() {\n                records.push(move next)\n            }\n            if peek",
        "                records.push(self.record()?);\n                if self.peek()?",
        "                let next = self.record()?;\n                if records.is_empty() {\n                    records.push(next);\n                }\n                if self.peek()?",
    ),
    (
        "a repeated record number is fine",
        "if index[i].id == index[i - 1u64].id && index[i].at < (first ?? u64.MAX) {",
        "if false && index[i].id == index[i - 1u64].id && index[i].at < (first ?? u64.MAX) {",
        "filter(|pair| pair[0].id == pair[1].id)",
        "filter(|pair| false && pair[0].id == pair[1].id)",
    ),
    (
        "reals that are too large become infinite",
        "    if !x.is_finite() {\n",
        "    if x.is_nan() {\n",
        "x.filter(|x: &f64| x.is_finite())",
        "x.filter(|x: &f64| !x.is_nan())",
    ),
    (
        "lists may be nested one deeper",
        "if depth > STEP_MAX_DEPTH {",
        "if depth > STEP_MAX_DEPTH + 1u64 {",
        "if depth > MAX_DEPTH {",
        "if depth > MAX_DEPTH + 1 {",
    ),
    (
        "typed values don't count towards the depth",
        "let value = read_value(bytes, mut at, depth + 1u64)?",
        "let value = read_value(bytes, mut at, depth)?",
        "let value = Box::new(self.value(depth + 1)?);",
        "let value = Box::new(self.value(depth)?);",
    ),
    (
        "a doubled quote gives two quotes",
        "            out.push_byte('\\'')\n            at += 1u64\n",
        "            out.push_str(\"''\")\n            at += 1u64\n",
        "                    out.push('\\'');\n                    self.at += 1;\n",
        "                    out.push_str(\"''\");\n                    self.at += 1;\n",
    ),
    (
        "line ends stay in text",
        r"""        } else if special == '\r' || special == '\n' {
            at += 1u64
""",
        r"""        } else if special == '\r' || special == '\n' {
            out.push_byte(special)
            at += 1u64
""",
        "\n                b'\\r' | b'\\n' => self.at += 1,",
        "\n                b'\\r' | b'\\n' => {\n                    out.push(char::from(special));\n                    self.at += 1;\n                }",
    ),
    (
        "the second half of a surrogate pair isn't checked",
        "if low < 0xDC00u32 || low > 0xDFFFu32 {",
        "if low < 0xDC00u32 {",
        "if !(0xDC00..0xE000).contains(&low) {",
        "if low < 0xDC00 {",
    ),
    (
        r"\X2\ gives only its first character",
        "        push_scalar(mut out, code, invalid)?\n        if byte_at",
        "        if bytes[at - digits - 1u64] == '\\\\' {\n            push_scalar(mut out, code, invalid)?\n        }\n        if byte_at",
        "                    out.push(char::from_u32(code).ok_or(invalid)?);\n                    if self.byte()? == b'\\\\' {",
        "                    if self.bytes[self.at - digits - 1] == b'\\\\' {\n                        out.push(char::from_u32(code).ok_or(invalid)?);\n                    }\n                    if self.byte()? == b'\\\\' {",
    ),
    (
        "missing references inside typed values are overlooked",
        ".Typed { value, .. } => collect_missing(index, value.view_of(), mut missing),",
        ".Typed { .. } => {}",
        "StepValue::Typed { value, .. } => {\n                    self.collect_missing(std::slice::from_ref(value), missing)\n                }",
        "StepValue::Typed { .. } => {}",
    ),
    (
        "only the first of several records counts for its type",
        "            if record.name == name {\n                ids.push(entity.id)\n                break\n            }",
        "            if record.name == name {\n                ids.push(entity.id)\n            }\n            break",
        "entity.records.iter().any(|record| record.name == name)",
        "entity.records.first().is_some_and(|record| record.name == name)",
    ),
]


def plant(source, language, index):
    """`source` with bug `index` in it."""
    entry = MUTANTS[index]
    before, after = (entry[1], entry[2]) if language == "blood" else (entry[3], entry[4])
    assert source.count(before) == 1, (entry[0], language, source.count(before))
    return source.replace(before, after)
