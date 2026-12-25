#!/usr/bin/env python3
"""Runs a toolchain command for an agent and writes one line per run to a log.

    python3 -I logged.py LOG TOOL [ARGS...]

`trial.py new` puts `./blood` or `./cargo` in a trial folder that calls this, so every check,
build and test an agent runs is counted the same way in both languages, without the agent
reporting anything itself. Output and exit status pass through unchanged.
"""
import json
import os
import re
import subprocess
import sys
import time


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
    log, path, args = sys.argv[1], sys.argv[2], sys.argv[3:]
    tool = os.path.basename(path)
    start = time.time()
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
