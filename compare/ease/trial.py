#!/usr/bin/env python3
"""Sets up and scores an agent's try at a task, the same way in Blood and in Rust.

    python3 compare/ease/trial.py new   PART TASK LANGUAGE FOLDER
    python3 compare/ease/trial.py score FOLDER...

PART is a folder in compare/ with a part.json, such as `label`. TASK is `write` or `change`.
LANGUAGE is `blood` or `rust`. FOLDER should be outside this repository, so that the agent
can't come across the finished code. `new` makes the folder and its TASK.md. Give a fresh agent
that file and nothing else. `score` prints one JSON object for each folder.
"""
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.dont_write_bytecode = True
EASE = Path(__file__).resolve().parent
ROOT = EASE.parent.parent
TIMEOUT = 300
# Blood keeps tens of megabytes for every folder it has ever worked in, so throwaway packages get
# a cache that goes away with this program.
CACHE = tempfile.TemporaryDirectory(prefix="trial-cache-")

WORDS = {
    "blood": {
        "language": "Blood",
        "command": "./blood",
        "examples": "`./blood check`, `./blood test`, `./blood lint`",
        "help": "Blood is new, so don't rely on what you remember of it. `./blood guide` explains the language, "
        "`./blood guide std` lists the standard library, and `./blood guide list` shows all topics.",
        "default": " When a caller leaves it out, it is off.",
    },
    "rust": {
        "language": "Rust",
        "command": "./cargo",
        "examples": "`./cargo check`, `./cargo test`, `./cargo clippy`",
        "help": "Set up nothing else. The toolchain is installed and there are no dependencies.",
        "default": "",
    },
}


def part_of(name):
    return json.loads((ROOT / "compare" / name / "part.json").read_text())


def fill(text, language, part, meta=None):
    meta = meta or {}
    lang_extra = {
        "int_type": "u64" if language == "blood" else "usize",
        "none_lit": ".None" if language == "blood" else "None",
        "some_prefix": ".Some" if language == "blood" else "Some",
        "slice_type": "[u8]" if language == "blood" else "&[u8]",
        "ret_type": "WkbGeometry fails { WkbError }" if language == "blood" else "Result<WkbGeometry, WkbError>",
        "u32_slice": "[u32]" if language == "blood" else "&[u32]",
        "inf_lit": "std.f64.INFINITY" if language == "blood" else "f64::INFINITY",
    }
    values = {
        **WORDS[language],
        **lang_extra,
        **part.get("words", {}),
        "source": part["source"],
        "tests": part["tests"],
        "target": meta.get("target", "`label_point`"),
        "summary": meta.get("summary", "finds label points for polygons"),
    }
    for key, value in values.items():
        text = text.replace("{%s}" % key, value)
    return text.replace("{{", "{").replace("}}", "}")


def copy_package(part, to):
    """The finished package, without its acceptance tests, build output or unrelated files."""
    unrelated = part.get("leave_out", [])
    skip = shutil.ignore_patterns("target", ".blood", "Cargo.lock", Path(part["acceptance"]).name, *unrelated)
    shutil.copytree(ROOT / part["package"], to, ignore=skip)


def new(name, task, language, folder):
    meta = part_of(name)
    part = meta[language]
    here = ROOT / "compare" / name
    folder = Path(folder).resolve()
    if folder.is_relative_to(ROOT):
        sys.exit("choose a folder outside the repository")
    if task == "write":
        shutil.copytree(here / "starter" / language, folder)
        shutil.copy(here / "SPEC.md", folder)
    else:
        copy_package(part, folder)
        for page in ("QUESTIONS.md", "CHANGE.md"):
            (folder / page).write_text(fill((here / "change" / page).read_text(), language, part, meta))
    (folder / "TASK.md").write_text(fill((EASE / f"{task}.md").read_text(), language, part, meta))
    (folder / "trial.json").write_text(json.dumps({"part": name, "task": task, "language": language}) + "\n")
    tool = "blood" if language == "blood" else "cargo"
    script = folder / tool
    script.write_text(
        f'#!/bin/sh\ncd "$(dirname "$0")" && exec python3 -I "{EASE}/logged.py" "{folder}/runs.jsonl" {shutil.which(tool)} "$@"\n'
    )
    script.chmod(0o755)
    print(folder / "TASK.md")


def run_tests(language, folder):
    """(passed, failed, note). A build that fails or runs out of time counts as one failure."""
    tool = ["blood", "test"] if language == "blood" else ["cargo", "test", "--no-fail-fast"]
    try:
        run = subprocess.run(tool, cwd=folder, capture_output=True, text=True, timeout=TIMEOUT, env={**os.environ, "BLOOD_CACHE_DIR": CACHE.name})
    except subprocess.TimeoutExpired:
        return 0, 1, "timeout"
    text = run.stdout + run.stderr
    if language == "blood":
        found = re.findall(r"passed=(\d+) failed=(\d+) skipped=\d+ refused=(\d+)", text)
        counts = [(int(a), int(b) + int(c)) for a, b, c in found]
    else:
        counts = [(int(a), int(b)) for a, b in re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed", text)]
    passed, failed = sum(c[0] for c in counts), sum(c[1] for c in counts)
    if run.returncode != 0 and failed == 0:
        return passed, 1, "did not build"
    return passed, failed, ""


def stage(language, part, source, tests):
    """A throwaway package holding `source` and only the given test files."""
    folder = Path(tempfile.mkdtemp(prefix="trial-")) / "package"
    copy_package(part, folder)
    if language == "blood":
        for old in folder.glob("*_tests.blood"):
            old.unlink()
        homes = folder
    else:
        homes = folder / "tests"
        shutil.rmtree(homes, ignore_errors=True)
        homes.mkdir()
    (folder / part["source"]).write_text(source)
    for test in tests:
        shutil.copy(test, homes / Path(test).name)
    return folder


def try_tests(language, part, source, tests):
    """What `run_tests` says about `source` with the given test files."""
    folder = stage(language, part, source, tests)
    try:
        return run_tests(language, folder)
    finally:
        shutil.rmtree(folder.parent, ignore_errors=True)


def missed_bugs(language, part, good, mutants, tests, already_red=0):
    """The planted bugs that turn no more of `tests` red than the good code does."""

    def red(index):
        return try_tests(language, part, mutants.plant(good, language, index), tests)[1] > already_red

    with ThreadPoolExecutor(4) as pool:
        found = list(pool.map(red, range(len(mutants.MUTANTS))))
    return [entry[0] for entry, seen in zip(mutants.MUTANTS, found) if not seen]


def code_lines(path):
    lines = [line.strip() for line in Path(path).read_text().splitlines()]
    return sum(1 for line in lines if line and not line.startswith("//"))


def until_tests_passed(rows):
    """Outcome of each round of work up to the first one whose tests passed.

    Agents often run check, lint and test in one go. Runs less than a second apart are one round,
    so one mistake that stops all three counts once.
    """
    rounds, end = [], None
    for row in rows:
        if row["outcome"] == "docs":
            continue
        if end is None or row["at"] - end > 1.0:
            rounds.append([])
        rounds[-1].append(row)
        end = row["at"] + row["seconds"]
    outcomes = []
    for group in rounds:
        seen = {row["outcome"] for row in group}
        worst = next((kind for kind in ("compile_error", "test_failed", "other") if kind in seen), "ok")
        outcomes.append(worst)
        if worst == "ok" and any("test" in row["args"] for row in group) and len(outcomes) > 1:
            break
    return outcomes


def score(folder):
    folder = Path(folder).resolve()
    info = json.loads((folder / "trial.json").read_text())
    language = info["language"]
    part = part_of(info["part"])[language]
    here = ROOT / "compare" / info["part"]
    source = (folder / part["source"]).read_text()
    own = folder / part["tests"]
    rows = [json.loads(line) for line in (folder / "runs.jsonl").read_text().splitlines()] if (folder / "runs.jsonl").exists() else []
    kinds = Counter(row["outcome"] for row in rows)
    early = until_tests_passed(rows)
    out = {
        **info,
        "folder": folder.name,
        "code_lines": code_lines(folder / part["source"]),
        "test_lines": code_lines(own),
        # Until the tests first pass, a stop is a mistake. Later on, agents often break their own
        # code on purpose to try their tests, so the totals are not a measure of trouble.
        "rounds_until_tests_passed": len(early),
        "compiler_stops_until_tests_passed": early.count("compile_error"),
        "test_failures_until_tests_passed": early.count("test_failed"),
        "toolchain_runs": len(rows) - kinds["docs"],
        "documentation_lookups": kinds["docs"],
    }
    key = "acceptance" if info["task"] == "write" else "change_acceptance"
    passed, failed, note = try_tests(language, part, source, [ROOT / part[key]])
    out["acceptance_passed"], out["acceptance_failed"], out["acceptance_note"] = passed, failed, note
    if info["task"] == "write":
        sys.path.insert(0, str(here))
        import mutants

        good = (ROOT / part["package"] / part["source"]).read_text()
        passed, failed, note = try_tests(language, part, good, [own])
        out["own_tests"] = passed + failed
        out["own_tests_wrong_on_good_code"] = failed
        out["own_tests_note"] = note
        if passed > 0:
            missed = missed_bugs(language, part, good, mutants, [own], failed)
            out["planted_bugs"] = len(mutants.MUTANTS)
            out["planted_bugs_caught"] = len(mutants.MUTANTS) - len(missed)
            out["planted_bugs_missed"] = missed
    else:
        answers = {}
        if (folder / "answers.json").exists():
            answers = json.loads((folder / "answers.json").read_text())
        want = json.loads((here / "change/key.json").read_text())
        wrong = [q for q, a in want.items() if str(answers.get(q, "")).strip().lower() != a.lower()]
        out["questions"] = len(want)
        out["questions_right"] = len(want) - len(wrong)
        out["questions_wrong"] = wrong
    return out


def main():
    if len(sys.argv) == 6 and sys.argv[1] == "new" and sys.argv[3] in ("write", "change") and sys.argv[4] in WORDS:
        new(*sys.argv[2:])
    elif len(sys.argv) > 2 and sys.argv[1] == "score":
        for folder in sys.argv[2:]:
            print(json.dumps(score(folder)), flush=True)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
