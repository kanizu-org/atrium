#!/usr/bin/env python3
"""Runs a toolchain command for an agent and writes one line per run to a log.

    python3 -I logged.py [--blind] LOG TOOL [ARGS...]

`trial.py new` puts `./blood` or `./cargo` in a trial folder that calls this, so every check,
build and test an agent runs is counted the same way in both languages, without the agent
reporting anything itself. Output and exit status pass through unchanged.

`--blind` is for the task where agents may not run code. It refuses every command that would run
some.
"""
import json
import os
import re
import subprocess
import sys
import time


# The commands that read or check code and never run it.
BLIND = {"blood": {"check", "lint", "guide", "map", "show"}, "cargo": {"check", "clippy", "fmt", "help", "tree"}}


def outcome(tool, args, code, text):
    """compile_error, test_failed, docs, ok or other."""
    words = [a for a in args if not a.startswith("-")]
    verb = words[0] if words else ""
    if tool == "blood":
        if verb in ("guide", "map", "show") or "--help" in args or "-h" in args:
            return "docs"
        if code == 0:
            return "ok"
        if re.search(r"\brejected\b|refused request|definition\(s\) refused", text):
            return "compile_error"
        if re.search(r"\bfailed=[1-9]", text):
            return "test_failed"
        return "other"
    if code == 0:
        return "ok"
    if "test result: FAILED" in text:
        return "test_failed"
    if "could not compile" in text:
        return "compile_error"
    return "other"


def main():
    is_blind = sys.argv[1] == "--blind"
    given = sys.argv[1 + is_blind :]
    log, path, args = given[0], given[1], given[2:]
    tool = os.path.basename(path)
    start = time.time()
    if is_blind:
        verb = next((a for a in args if not a.startswith("-")), "help")
        asks_help = "-h" in args or "--help" in args
        if verb not in BLIND[tool] and not asks_help:
            print(f"refused: `{verb}` would run code or build a program, and this task is done without. Use check, lint or the documentation.")
            row = {"at": round(start, 3), "seconds": 0, "tool": tool, "args": args, "exit": 3, "outcome": "refused", "output_chars": 0}
            with open(log, "a") as f:
                f.write(json.dumps(row) + "\n")
            sys.exit(3)
    run = subprocess.run([path, *args], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    took = time.time() - start
    sys.stdout.buffer.write(run.stdout)
    sys.stdout.flush()
    text = run.stdout.decode("utf-8", "replace")
    row = {
        "at": round(start, 3),
        "seconds": round(took, 3),
        "tool": tool,
        "args": args,
        "exit": run.returncode,
        "outcome": outcome(tool, args, run.returncode, text),
        "output_chars": len(text),
    }
    with open(log, "a") as f:
        f.write(json.dumps(row) + "\n")
    sys.exit(run.returncode)


if __name__ == "__main__":
    main()
