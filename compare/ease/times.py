#!/usr/bin/env python3
"""Times the everyday toolchain steps on the same package in Blood and in Rust.

    python3 compare/ease/times.py PART      # such as `label`

Every step runs on a throwaway copy with an empty cache of its own, on nothing else at the time,
and the table shows the middle of 5 tries. "After an edit" changes one number inside a function
body, back and forth, so that the edited code really compiles again.
"""
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
import trial

TRIES = 5

STEPS = {
    "check": {"blood": ["blood", "check"], "rust": ["cargo", "check", "--quiet"]},
    "test": {"blood": ["blood", "test"], "rust": ["cargo", "test", "--quiet"]},
    "optimized tests": {"blood": ["blood", "test", "--release"], "rust": ["cargo", "test", "--quiet", "--release"]},
    "lint": {"blood": ["blood", "lint"], "rust": ["cargo", "clippy", "--quiet"]},
}


def seconds(command, folder, env):
    start = time.perf_counter()
    run = subprocess.run(command, cwd=folder, env=env, capture_output=True, text=True)
    took = time.perf_counter() - start
    if run.returncode != 0:
        sys.exit(" ".join(command) + " failed:\n" + run.stdout + run.stderr)
    return took


def measure(language, part, step):
    command = STEPS[step][language]
    fresh, edited, again = [], [], []
    for _ in range(TRIES):
        home = Path(tempfile.mkdtemp(prefix="times-"))
        folder = home / "package"
        trial.copy_package(language, part, home / "finished")
        code = trial.code_of(part, home / "finished")
        tests = [*(trial.tests_of(part, "acceptance") if "acceptance" in part else []), trial.ROOT / part["package"] / part["tests"]]
        staged = trial.stage(language, part, code, tests)
        shutil.move(staged, folder)
        staged.parent.rmdir()
        env = {**os.environ, "BLOOD_CACHE_DIR": str(home / "cache")}
        env.pop("RUSTFLAGS", None)
        fresh.append(seconds(command, folder, env))
        again.append(seconds(command, folder, env))
        before, after = part["edit"]
        [path] = [path for path, text in code.items() if text.count(before) == 1]
        (folder / path).write_text(code[path].replace(before, after))
        edited.append(seconds(command, folder, env))
        shutil.rmtree(home)
    return [statistics.median(times) for times in (fresh, edited, again)]


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    parts = trial.part_of(sys.argv[1])
    print("| Step | Blood, empty cache | Rust, empty cache | Blood, after an edit | Rust, after an edit | Blood, no change | Rust, no change |")
    print("|---|---:|---:|---:|---:|---:|---:|")
    for step in STEPS:
        b, r = (measure(language, parts[language], step) for language in ("blood", "rust"))
        cells = [x for pair in zip(b, r) for x in pair]
        print("| %s | %s |" % (step, " | ".join("%.2f s" % x for x in cells)), flush=True)


if __name__ == "__main__":
    main()
