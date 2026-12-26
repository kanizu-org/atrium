#!/usr/bin/env python3
"""Sets up and scores an agent's try at a task, the same way in Blood and in Rust.

    python3 compare/ease/trial.py new   PART TASK LANGUAGE FOLDER [--fault NAME]
    python3 compare/ease/trial.py score FOLDER...

PART is a folder in compare/ with a part.json, such as `label`. TASK is `write`, `change`,
`blind`, which is `write` for an agent that may check its code but never run it, or `hunt`, which
is to find the fault NAME of `PART/hunt/faults.py` from a user's complaint.
LANGUAGE is `blood` or `rust`. FOLDER should be outside this repository, so that the agent
can't come across the finished code. `new` makes the folder and its TASK.md. Give a fresh agent
that file and nothing else. `score` prints one JSON object for each folder.

In part.json, `source` is one file or a list. `needs` lists other packages that the part depends
on. Then FOLDER is a workspace, with the part and those packages next to each other in `packages`.
"""
import difflib
import fnmatch
import hashlib
import importlib.util
import json
import os
import re
import shutil
import signal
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
        "blind_examples": "`./blood check` and `./blood lint`",
        "help": "Blood is new, so don't rely on what you remember of it. `./blood guide` explains the language, "
        "`./blood guide std` lists the standard library, and `./blood guide list` shows all topics.",
        "default": " When a caller leaves it out, it is off.",
    },
    "rust": {
        "language": "Rust",
        "command": "./cargo",
        "examples": "`./cargo check`, `./cargo test`, `./cargo clippy`",
        "blind_examples": "`./cargo check`, `./cargo clippy` and `./cargo fmt`",
        "help": "Set up nothing else. The toolchain is installed and there are no dependencies.",
        "default": "",
    },
}


def part_of(name):
    return json.loads((ROOT / "compare" / name / "part.json").read_text())


def sources_of(part):
    """The files that hold the part's code, in its package."""
    return [part["source"]] if isinstance(part["source"], str) else part["source"]


def tests_of(part, key):
    """The hidden tests that decide the score of a task."""
    return [ROOT / path for path in ([part[key]] if isinstance(part[key], str) else part[key])]


def package_name(path):
    """What a package's folder is called in a workspace: `mesh` for `compare/mesh/rust`."""
    path = Path(path)
    return path.parent.name if path.name == "rust" else path.name


def home_of(part, folder):
    """Where the part's own package is in a trial."""
    return folder / "packages" / package_name(part["package"]) if "needs" in part else folder


def is_test(path):
    return path.name.endswith("_tests.blood") or "tests" in path.parts


def code_of(part, folder):
    """All code in a trial that isn't a test, by its path. For a part of one file, only that file."""
    if isinstance(part["source"], str):
        path = (home_of(part, folder) / part["source"]).relative_to(folder)
        return {str(path): (folder / path).read_text()}
    code = {}
    for path in sorted((folder / "packages").rglob("*")):
        inside = path.relative_to(folder)
        if path.suffix in (".blood", ".rs", ".toml") and not is_test(inside) and not {"target", ".blood"} & set(inside.parts):
            code[str(inside)] = path.read_text()
    return code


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
        "source": "`, `".join(str(home_of(part, Path()) / name) for name in sources_of(part)),
        "tests": str(home_of(part, Path()) / part["tests"]),
        "target": meta.get("target", "`label_point`"),
        "summary": meta.get("summary", "finds label points for polygons"),
    }
    for key, value in values.items():
        text = text.replace("{%s}" % key, value)
    return text.replace("{{", "{").replace("}}", "}")


def copy_package(language, part, to):
    """The finished package, without acceptance tests, build output or unrelated files.

    When it needs others, `to` becomes a workspace of them all.
    """
    needs = part.get("needs", [])
    for path in [part["package"], *needs]:
        own = path == part["package"]
        unrelated = part.get("leave_out", []) if own else []
        keep = ["package.blood", *part["keep"]] if own and "keep" in part else ["*"]
        home = home_of({**part, "package": path}, to)
        skip = shutil.ignore_patterns("target", ".blood", "Cargo.lock", "*acceptance*", *unrelated)

        def ignore(inside, names, skip=skip, keep=keep):
            return {*skip(inside, names), *(n for n in names if not any(fnmatch.fnmatch(n, k) for k in keep))}

        shutil.copytree(ROOT / path, home, ignore=ignore)
        if language == "rust" and needs:
            manifest = home / "Cargo.toml"
            # Profiles and the workspace belong in the Cargo.toml around them all.
            tables = re.split(r"^(?=\[)", manifest.read_text(), flags=re.M)
            text = "".join(table for table in tables if not table.startswith(("[profile", "[workspace")))
            manifest.write_text(re.sub(r'path = "([^"]+)"', lambda found: f'path = "../{package_name(found[1])}"', text))
        elif language == "blood" and not needs:
            # Other files of the package may need more than this part does.
            manifest = home / "package.blood"
            manifest.write_text(re.sub(r"^    deps: \[.*?^    \]\n", "", manifest.read_text(), flags=re.M | re.S))
    if needs and language == "rust":
        profile = "[profile.release]\nopt-level = 3\noverflow-checks = true\n"
        (to / "Cargo.toml").write_text(f'[workspace]\nmembers = ["packages/*"]\nresolver = "3"\n\n{profile}')
    elif needs:
        toolchain = re.search(r"toolchain: .*\n", (ROOT / "workspace.blood").read_text())[0]
        (to / "workspace.blood").write_text(f'Workspace {{\n    {toolchain}    members: ["packages/*"]\n}}\n')


def module_of(name, path):
    """A Python file of a part, such as its mutants.py."""
    spec = importlib.util.spec_from_file_location(f"{name}_{Path(path).stem}", ROOT / "compare" / name / path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def faults_of(name):
    return module_of(name, "hunt/faults.py")


def seal(fault):
    """Stands for a fault in a trial folder, where its name would give it away."""
    return hashlib.sha256(fault.encode()).hexdigest()[:8]


def plant(name, language, fault, folder):
    """Puts a fault into the finished code in `folder`."""
    for path, text in faults_of(name).planted(language, fault, lambda path: (folder / path).read_text()).items():
        (folder / path).write_text(text)


def new(name, task, language, folder, fault=None):
    meta = part_of(name)
    part = meta[language]
    here = ROOT / "compare" / name
    folder = Path(folder).resolve()
    if folder.is_relative_to(ROOT):
        sys.exit("choose a folder outside the repository")
    if task in ("write", "blind"):
        shutil.copytree(here / "starter" / language, folder)
        shutil.copy(here / "SPEC.md", folder)
        if task == "blind":
            (folder / part["tests"]).unlink()
    elif task == "hunt":
        copy_package(language, part, folder)
        plant(name, language, fault, folder)
        (folder / "COMPLAINT.md").write_text(faults_of(name).complaint(fault))
    else:
        copy_package(language, part, folder)
        for page in ("QUESTIONS.md", "CHANGE.md"):
            (folder / page).write_text(fill((here / "change" / page).read_text(), language, part, meta))
    (folder / "TASK.md").write_text(fill((EASE / f"{task}.md").read_text(), language, part, meta))
    info = {"part": name, "task": task, "language": language}
    if task == "hunt":
        info["fault"] = seal(fault)
    (folder / "trial.json").write_text(json.dumps(info) + "\n")
    tool = "blood" if language == "blood" else "cargo"
    script = folder / tool
    blind = '--blind ' if task == "blind" else ""
    # A copy, because the path of this file would lead to the finished code.
    shutil.copy(EASE / "logged.py", folder / ".logged.py")
    script.write_text(
        f'#!/bin/sh\ncd "$(dirname "$0")" && exec python3 -I ./.logged.py {blind}"{folder}/runs.jsonl" {shutil.which(tool)} "$@"\n'
    )
    script.chmod(0o755)
    print(folder / "TASK.md")


def run_tests(language, folder, names=None):
    """(passed, failed, note). A build that fails or runs out of time counts as one failure.

    The names of the failed tests are added to the list `names`, when there is one.
    """
    tool = ["blood", "test"] if language == "blood" else ["cargo", "test", "--no-fail-fast"]
    env = {**os.environ, "BLOOD_CACHE_DIR": CACHE.name}
    run = subprocess.Popen(tool, cwd=folder, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, env=env, start_new_session=True)
    try:
        text = "".join(run.communicate(timeout=TIMEOUT))
    except subprocess.TimeoutExpired:
        # The tests are a program of their own, which would go on without the tool.
        os.killpg(run.pid, signal.SIGKILL)
        run.communicate()
        return 0, 1, "timeout"
    if names is not None:
        pattern = r"^\S+?\.(?:accept )?(.+) \(depth .*\n\s+fail" if language == "blood" else r"^test (\S+) .*\bFAILED$"
        names.extend(re.findall(pattern, text, re.M))
    if language == "blood":
        found = re.findall(r"passed=(\d+) failed=(\d+) skipped=\d+ refused=(\d+)", text)
        counts = [(int(a), int(b) + int(c)) for a, b, c in found]
    else:
        counts = [(int(a), int(b)) for a, b in re.findall(r"test result: \w+\. (\d+) passed; (\d+) failed", text)]
    passed, failed = sum(c[0] for c in counts), sum(c[1] for c in counts)
    if run.returncode != 0 and failed == 0:
        return passed, 1, "did not build"
    return passed, failed, ""


def stage(language, part, code, tests):
    """A throwaway trial holding `code`, as `code_of` gives it, and only the given test files."""
    folder = Path(tempfile.mkdtemp(prefix="trial-")) / "package"
    copy_package(language, part, folder)
    for path in list(folder.rglob("*")):
        if path.is_file() and is_test(path.relative_to(folder)):
            path.unlink()
    for path in code_of(part, folder).keys() - code.keys():
        (folder / path).unlink()
    for path, text in code.items():
        (folder / path).parent.mkdir(parents=True, exist_ok=True)
        (folder / path).write_text(text)
    homes = home_of(part, folder) if language == "blood" else home_of(part, folder) / "tests"
    homes.mkdir(exist_ok=True)
    for test in tests:
        shutil.copy(test, homes / Path(test).name)
    return folder


def try_tests(language, part, code, tests, names=None):
    """What `run_tests` says about `code` with the given test files."""
    folder = stage(language, part, code, tests)
    try:
        return run_tests(language, folder, names)
    finally:
        shutil.rmtree(folder.parent, ignore_errors=True)


def try_hidden(info, code, names, out):
    """What `run_tests` says about `code` with the part's hidden tests.

    A part whose `part.json` names a `judge` has that program in place of them. It gets the language
    and the file with the code, and prints one JSON object with `passed` (a number), `failed` (a list of names),
    `note`, and anything else worth keeping, which goes into `out`.
    """
    meta, language = part_of(info["part"]), info["language"]
    key = "change_acceptance" if info["task"] == "change" else "acceptance"
    if "judge" not in meta:
        return try_tests(language, meta[language], code, tests_of(meta[language], key), names)
    with tempfile.TemporaryDirectory(prefix="trial-") as home:
        source = meta[language]["source"]
        file = Path(home) / Path(source).name
        file.write_text(code[source])
        run = subprocess.run([sys.executable, ROOT / meta["judge"], language, file], capture_output=True, text=True)
    if run.returncode != 0:
        sys.exit(f"{meta['judge']} failed:\n{run.stderr}")
    out["judge"] = verdict = json.loads(run.stdout)
    names.extend(verdict["failed"])
    return verdict["passed"], len(verdict["failed"]), verdict["note"]


def missed_bugs(language, part, good, mutants, tests, already_red=0):
    """The planted bugs that turn no more of `tests` red than the good code does."""

    def red(index):
        return try_tests(language, part, {part["source"]: mutants.plant(good, language, index)}, tests)[1] > already_red

    with ThreadPoolExecutor(4) as pool:
        found = list(pool.map(red, range(len(mutants.MUTANTS))))
    return [entry[0] for entry, seen in zip(mutants.MUTANTS, found) if not seen]


def lines_of(text):
    """The lines that aren't empty and aren't comments."""
    lines = [line.strip() for line in text.splitlines()]
    return [line for line in lines if line and not line.startswith("//")]


def code_lines(path):
    return len(lines_of(Path(path).read_text()))


def lines_changed(old, new):
    """Lines of code that were added or taken away, by file. Moving a line to the side is no change."""
    found = {}
    for path in sorted(old.keys() | new.keys()):
        before, after = lines_of(old.get(path, "")), lines_of(new.get(path, ""))
        count = sum(line[0] in "+-" for line in list(difflib.unified_diff(before, after, lineterm="", n=0))[2:])
        if count:
            found[path] = count
    return found


def rounds_of(rows, stop=lambda worst, group: False):
    """Outcome of each round of work, up to the first one for which `stop` says so.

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
        if len(outcomes) > 1 and stop(worst, group):
            break
    return outcomes


def until_tests_passed(rows):
    """Outcome of each round of work up to the first one whose tests passed."""
    return rounds_of(rows, lambda worst, group: worst == "ok" and any("test" in row["args"] for row in group))


def score_blind(folder, info):
    """What is wrong with code that its author never ran, and what the compiler had caught before."""
    language = info["language"]
    part = part_of(info["part"])[language]
    source = (folder / part["source"]).read_text()
    log = folder / "runs.jsonl"
    rows = [json.loads(line) for line in log.read_text().splitlines()] if log.exists() else []
    names, more = [], {}
    passed, failed, note = try_hidden(info, {part["source"]: source}, names, more)
    out = {
        **info,
        "folder": folder.name,
        "code_lines": code_lines(folder / part["source"]),
        "rounds_stopped_by_compiler": rounds_of(rows).count("compile_error"),
        "documentation_lookups": sum(row["outcome"] == "docs" for row in rows),
        "tried_to_run_code": sum(row["outcome"] == "refused" for row in rows),
        "acceptance_passed": passed,
        "acceptance_failed": failed,
        "acceptance_note": note,
        "failed": sorted(names),
        **more,
    }
    return out


def score_hunt(info, part, code, own, out):
    """Whether the fault is gone, whether the agent's test sees it, and how much was changed."""
    language = info["language"]
    fault = next(fault for fault in faults_of(info["part"]).names() if seal(fault) == info["fault"])
    names = []
    out["fault"] = fault
    out["hidden_passed"], out["hidden_failed"], out["hidden_note"] = try_tests(language, part, code, tests_of(part, "hunt_acceptance"), names)
    out["failed"] = sorted(names)
    with tempfile.TemporaryDirectory(prefix="trial-") as home:
        folder = Path(home) / "package"
        copy_package(language, part, folder)
        good = code_of(part, folder)
        plant(info["part"], language, fault, folder)
        faulty = code_of(part, folder)
    on_good, on_faulty = try_tests(language, part, good, own), try_tests(language, part, faulty, own)
    out["fixed"] = out["hidden_failed"] == 0
    out["own_tests_wrong_on_good_code"], out["own_tests_note"] = on_good[1:]
    # What the tests in the folder saw before the agent came is nothing, so whatever fails is new.
    out["own_tests_see_the_fault"] = on_good[1] == 0 and on_faulty[1] > 0 and on_faulty[2] == ""
    out["lines_changed"] = lines_changed(faulty, code)
    return out


def own_tests(language, part, folder):
    """All test files in the part's own package."""
    home = home_of(part, folder)
    found = home.glob("*_tests.blood") if language == "blood" else (home / "tests").glob("*.rs")
    return sorted(found)


def score(folder):
    folder = Path(folder).resolve()
    info = json.loads((folder / "trial.json").read_text())
    if info["task"] == "blind":
        return score_blind(folder, info)
    language = info["language"]
    part = part_of(info["part"])[language]
    here = ROOT / "compare" / info["part"]
    code = code_of(part, folder)
    own = home_of(part, folder) / part["tests"]
    rows = [json.loads(line) for line in (folder / "runs.jsonl").read_text().splitlines()] if (folder / "runs.jsonl").exists() else []
    kinds = Counter(row["outcome"] for row in rows)
    early = until_tests_passed(rows)
    out = {
        **info,
        "folder": folder.name,
        "code_lines": sum(code_lines(home_of(part, folder) / name) for name in sources_of(part)),
        "test_lines": code_lines(own),
        # Until the tests first pass, a stop is a mistake. Later on, agents often break their own
        # code on purpose to try their tests, so the totals are not a measure of trouble.
        "rounds_until_tests_passed": len(early),
        "compiler_stops_until_tests_passed": early.count("compile_error"),
        "test_failures_until_tests_passed": early.count("test_failed"),
        "toolchain_runs": len(rows) - kinds["docs"],
        "documentation_lookups": kinds["docs"],
    }
    if info["task"] == "hunt":
        return score_hunt(info, part, code, own_tests(language, part, folder), out)
    passed, failed, note = try_hidden(info, code, [], out)
    out["acceptance_passed"], out["acceptance_failed"], out["acceptance_note"] = passed, failed, note
    if info["task"] == "write":
        mutants = module_of(info["part"], "mutants.py")
        good = (ROOT / part["package"] / part["source"]).read_text()
        passed, failed, note = try_tests(language, part, {part["source"]: good}, [own])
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
    is_new = len(sys.argv) in (6, 8) and sys.argv[1] == "new" and sys.argv[4] in WORDS
    if is_new and len(sys.argv) == 6 and sys.argv[3] in ("write", "change", "blind"):
        new(*sys.argv[2:])
    elif is_new and len(sys.argv) == 8 and sys.argv[3] == "hunt" and sys.argv[6] == "--fault":
        if sys.argv[7] not in faults_of(sys.argv[2]).names():
            sys.exit("the faults are " + ", ".join(faults_of(sys.argv[2]).names()))
        new(*sys.argv[2:6], sys.argv[7])
    elif len(sys.argv) > 2 and sys.argv[1] == "score":
        for folder in sys.argv[2:]:
            print(json.dumps(score(folder)), flush=True)
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
