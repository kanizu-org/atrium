#!/usr/bin/env python3
"""Judges a `replace_set` and `open_set`: does the set stay whole, whenever the power goes?

    python3 compare/save/judge.py blood|rust [SOURCE]    builds the finished version, or one with SOURCE as its code
    python3 compare/save/judge.py run PROGRAM            judges a program that is already built
    python3 compare/save/judge.py variants [blood|rust] [WORDS]
                                                         checks that every known-bad version is caught,
                                                         or only those with WORDS in their name

Prints one JSON object. `--quick` tries fewer states. Needs Linux and strace.

The program runs under strace. `disk.py` works out from its system calls what the disk may hold
after a power cut at each point. Each such state is written to a fresh folder, `save open` puts it
right, and the result must be the whole old set or the whole new one, with everything else as it
was. Then `save open` itself is cut off, and once more. It is the same for both languages: all it
knows about a program is its command line and its system calls.
"""
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))
from disk import CantModel, World, dice_for, key_of, materialize, read_back, snapshot  # noqa: E402

WORKERS = 4
TIMEOUT = 20  # Seconds for one run. The largest one has 90.
HANGS = 5  # After that many runs without an end, the judge stops.
LIMIT = 400  # Different states tried for one run of the program. More are sampled.
MOST = 48  # States tried at one point in time.
SPACE = {"ENOSPC"}
# Calls that need space on the disk, and calls that can fail in other ways.
NEEDS_SPACE = {"open", "openat", "creat", "mkdir", "mkdirat", "write", "pwrite64", "writev", "pwritev", "pwritev2", "fallocate", "copy_file_range", "sendfile", "symlink", "symlinkat"}


def noise(seed, size):
    """Bytes that look like nothing else, the same every time."""
    return dice_for("bytes", seed).randbytes(size)


SOMEONE = b"This belongs to someone else. Please leave it alone.\n"


def someone_elses(node):
    """Whether something in the folder isn't the set's. No file of a set has these contents."""
    return node == SOMEONE or isinstance(node, (dict, tuple))


CHANGED = 10
ERRORS = {11: "InvalidName", 12: "DuplicateName", 13: "NotAFile", 14: "Busy", 15: "Io"}


class Outcome:
    """What one run of the program said."""

    def __init__(self, status, line):
        self.status, self.line = status, line
        self.error = ERRORS.get(status)
        self.changed = status == CHANGED
        self.fine = status == 0 or self.changed
        self.broken = not self.fine and self.error is None

    def __str__(self):
        return f"{self.line!r}, exit status {self.status}"


def end_all(started):
    """Kills a program that was started in a session of its own, and whatever it started."""
    try:
        os.killpg(started.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    started.communicate()


class Judge:
    def __init__(self, program, quick=False):
        self.program = str(Path(program).resolve())
        self.quick = quick
        self.home = Path(tempfile.mkdtemp(prefix="save-judge-", dir="/tmp"))
        self.kinds = {}
        self.states = self.bad = self.runs = self.hangs = 0
        self.cases = {}
        self.lock = threading.Lock()
        self.pool = ThreadPoolExecutor(WORKERS)
        self.opened = {}
        self.fresh = 0

    # Running the program

    def place(self, tree=None):
        """A new folder with `tree` in it."""
        with self.lock:
            self.fresh += 1
            path = self.home / f"{self.fresh}"
        path.mkdir()
        if tree is not None:
            materialize(tree, path)
        return path

    def hung(self):
        with self.lock:
            self.hangs += 1
            if self.hangs > HANGS:
                raise CantModel("the program often doesn't end")

    def launch(self, command, cwd, timeout=TIMEOUT):
        """(exit status, last line) of a command. When time runs out, all of its processes go."""
        with self.lock:
            self.runs += 1
        started = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, cwd=cwd, start_new_session=True)
        try:
            text = started.communicate(timeout=timeout)[0].decode("utf-8", "replace").strip().splitlines()
        except subprocess.TimeoutExpired:
            end_all(started)
            self.hung()
            return Outcome(-1, "ran out of time")
        return Outcome(started.returncode, text[-1] if text else "")

    def run(self, args, cwd=None, timeout=TIMEOUT):
        return self.launch([self.program, *args], cwd or self.home, timeout)

    def trace(self, args, inject=None):
        """(outcome, what strace wrote) for one run."""
        log = self.place() / "trace"
        options = ["-e", f"inject={inject}"] if inject else []
        command = ["strace", "-f", "-v", "-xx", "-s", "16777216", "-a", "1", "-e", "signal=none", *options, "-o", str(log), self.program, *args]
        outcome = self.launch(command, self.home)
        if outcome.status == -1:
            raise CantModel("the program ran out of time under strace")
        trace = log.read_text()
        shutil.rmtree(log.parent)
        return outcome, trace

    def staged(self, files):
        """Writes the new contents to files outside the folder, and returns their arguments."""
        home = self.place()
        out = []
        for number, (name, data) in enumerate(files.items()):
            (home / str(number)).write_bytes(data)
            out += ["--as", name, str(home / str(number))]
        return out

    # Noting faults

    def fault(self, kind, size, example):
        with self.lock:
            entry = self.kinds.setdefault(kind, {"kind": kind, "count": 0, "size": None, "smallest": None})
            entry["count"] += 1
            if entry["size"] is None or size < entry["size"]:
                entry["size"], entry["smallest"] = size, example

    def whole(self, tree, allowed):
        """Why `tree` is none of the `allowed` trees, or None if it is."""
        if any(tree == want for want in allowed):
            return None
        known = set().union(*allowed)
        for name in known:
            theirs = [want.get(name) for want in allowed]
            if someone_elses(theirs[0]) and tree.get(name) != theirs[0]:
                return "someone else's file was changed or removed"
            if name in tree and tree[name] not in theirs:
                return "a file has contents that are neither old nor new"
        if any({name: tree[name] for name in tree if name in known} == want for want in allowed):
            return "something of its own is left in the folder"
        return "old and new files are mixed" if len(allowed) > 1 else "the set isn't what it was"

    def open_state(self, tree):
        """(outcome, folder afterwards) of `save open` on a state of the disk. Remembers answers."""
        key = key_of(tree)
        with self.lock:
            known = self.opened.get(key)
        if known:
            return known
        home = self.place(tree)
        outcome = self.run(["open", str(home / "set")])
        answer = outcome, read_back(home / "set")
        shutil.rmtree(home)
        with self.lock:
            self.opened[key] = answer
        return answer

    def check_state(self, when, where, tree, lost, allowed, settled=False):
        """Checks one state of the disk after a power cut. With `settled` the program had already
        returned, so the folder has to be right without `save open`, too."""
        before = tree.get("set", {})
        size = len(lost) + 3 * len(before) + len(where) // 40
        example = {"when": where, "lost": lost[:8], "folder_after_the_cut": brief(before)}
        faults = []
        if settled:
            why = self.whole(before, allowed)
            if why:
                faults.append(f"{why} after a power cut, although it had returned")
        outcome, after = self.open_state(tree)
        if not outcome.fine:
            faults.append(f"save open fails: {outcome.error or 'it crashed'}")
        else:
            why = self.whole(after, allowed)
            if why:
                faults.append(why)
            elif outcome.changed != (after != before):
                faults.append("save open is wrong about whether it changed anything")
        with self.lock:
            self.states += 1
            self.bad += bool(faults)
        for why in faults:
            self.fault(f"{when}: {why}", size, {**example, "save_open_said": str(outcome), "folder_after_save_open": brief(after)})
        return outcome, after

    # Cutting the power

    def cut(self, when, world, trace, home, during, settled_of, after_result, seed, keep_worlds=False, skip=None, points=None):
        """Replays a run in `world` and checks the states that a power cut may leave.

        `during` is what may be there while the program runs, and `settled_of(folder)` what must be
        there once it has returned without an error. Returns the states that were tried, and with
        `keep_worlds` the world after each call.
        """
        tried, worlds, seen = [], [], set()
        dice = dice_for(when, seed)
        jobs = []
        number, call = 0, None

        def add(tree, lost, allowed, settled, where):
            key = key_of(tree)
            if (key, settled) not in seen:
                seen.add((key, settled))
                jobs.append((tree, lost, allowed, settled, where))

        for call in world.replay(trace, home, self.home):
            number += 1
            if skip and skip(call, number):
                continue
            if points and number not in points:
                continue
            where = f"after change {number}, {describe(call)}"
            for tree, lost in world.crashes(dice, self.most()):
                add(tree, lost, during, False, where)
            if keep_worlds:
                worlds.append((where, call, snapshot(world)))
        if len(jobs) > self.limit():
            jobs = [jobs[i] for i in sorted(dice.sample(range(len(jobs)), self.limit()))]
        if after_result.fine:
            folder = read_back(home / "set")
            allowed = settled_of(folder)
            why = self.whole(folder, allowed)
            if why:
                self.fault(f"{when}: {why}, without any power cut", 0, {"when": where_of(call), "folder": brief(folder)})
            for tree, lost in world.crashes(dice, 2 * self.most()):
                add(tree, lost, allowed, True, "after it had returned")
        if world.outside:
            self.fault("it changes something outside the folder", 0, {"what": sorted(set(world.outside))[:5]})
        # A quick check of the model itself: without a power cut it has to agree with the disk.
        real = read_back(home)
        if world.tree() != real:
            raise CantModel(f"the model disagrees with the disk after {when}: {brief(world.tree().get('set', {}))} and {brief(real.get('set', {}))}")

        def one(job):
            tree, lost, allowed, settled, where = job
            outcome, after = self.check_state(when, where, tree, lost, allowed, settled)
            return tree, outcome, after, settled

        tried = list(self.pool.map(one, jobs))
        return tried, worlds

    def most(self):
        return MOST // 3 if self.quick else MOST

    def limit(self):
        return LIMIT // 4 if self.quick else LIMIT

    def cut_open(self, tree, allowed, depth, seed):
        """Cuts the power while `save open` works on `tree`, and again in what that leaves."""
        home = self.place(tree)
        outcome, trace = self.trace(["open", str(home / "set")])
        if not outcome.fine:
            return
        when = "power cut in save open" + (" after one in save open" if depth == 1 else "")
        tried, _ = self.cut(when, World(tree), trace, home, allowed, lambda folder: [folder], outcome, seed)
        shutil.rmtree(home)
        if depth > 1:
            for number, state in enumerate(self.pick([t[0] for t in tried if not t[3]], 2 if self.quick else 5, seed)):
                self.cut_open(state, allowed, depth - 1, (seed, number))

    def pick(self, trees, count, seed):
        """A sample of states that need work: as many that end in the old set as in the new one,
        and of each as many different kinds as there is room for."""
        ends = {}
        for tree in trees:
            outcome, after = self.open_state(tree)
            before = tree.get("set", {})
            if outcome.fine and after != before:
                ours = {name: node for name, node in before.items() if name not in after}
                shape = str([(name, sorted(node) if isinstance(node, dict) else "file") for name, node in sorted(ours.items())])
                same = sum(after.get(name) == before[name] for name in before)
                ends.setdefault(key_of(after), {}).setdefault((re.sub(r"[0-9a-f]{6,}", "*", shape), same), []).append(tree)
        dice = dice_for("pick", seed)
        queues = []
        for groups in ends.values():
            lists = [groups[k] for k in sorted(groups)]
            for group in lists:
                dice.shuffle(group)
            dice.shuffle(lists)
            # The first of each kind, then the second of each, and so on.
            queues.append([group[i] for i in range(max(map(len, lists))) for group in lists if i < len(group)])
        both = [queue[i] for i in range(max(map(len, queues), default=0)) for queue in queues if i < len(queue)]
        return both[:count]

    # The scenarios

    def scenario(self, name, old, files, remove, others, folder_exists=True, depth=2, kills=None, errors=True, most_points=None):
        """One `save replace`, cut off, killed and failed in every way."""
        old_set = {**others, **old}
        new_set = {n: d for n, d in {**old_set, **files}.items() if n not in remove}
        start = {"set": old_set} if folder_exists else {}
        home = self.place(start)
        arguments = [*self.staged(files), *[a for n in remove for a in ("--remove", n)]]
        outcome, trace = self.trace(["replace", str(home / "set"), *arguments])
        if not outcome.fine:
            self.fault("save replace fails without a reason", 0, {"set": name, "said": str(outcome)})
            shutil.rmtree(home)
            return
        during = [old_set, new_set]
        points = None
        total = sum(1 for _ in World(start).replay(trace, home, self.home))
        if most_points and total > most_points:
            points = set(dice_for(name).sample(range(1, total + 1), most_points)) | {1, total}
        tried, worlds = self.cut("power cut in save replace", World(start), trace, home, during, lambda _: [new_set], outcome, name, True, points=points)
        shutil.rmtree(home)

        for number, tree in enumerate(self.pick([t[0] for t in tried if not t[3]], (4 if self.quick else 12) if depth else 0, name)):
            self.cut_open(tree, during, depth, (name, number))

        # The program is killed with the power still on, `save open` runs, and then the power goes.
        dice = dice_for("kill", name)
        kills = len(worlds) if kills is None else kills
        chosen = worlds if len(worlds) <= kills else [worlds[i] for i in sorted(dice.sample(range(len(worlds)), kills))]
        for where, _, world in chosen:
            self.after_kill(where, world, during, lambda folder: [folder], ["open"], [], name)
        # The same with another `save replace` in place of `save open`.
        if folder_exists and kills:
            other = {next(iter(files)): b"a third version\n", "extra": b"one more file\n"}
            both = lambda tree: {**tree, **other}  # noqa: E731
            for where, _, world in [c for c in chosen if dice.random() < (0.2 if self.quick else 0.4)]:
                allowed = [*during, both(old_set), both(new_set)]
                self.after_kill(where, world, allowed, lambda _: allowed[2:], ["replace"], self.staged(other), name)
        if errors:
            self.fail_calls(name, start, old_set, new_set, arguments, trace, home)

    def after_kill(self, where, world, allowed, settled_of, verb, arguments, seed):
        tree = world.tree()
        home = self.place(tree)
        outcome, trace = self.trace([*verb, str(home / "set"), *arguments])
        when = f"killed in save replace, then save {verb[0]}"
        if not outcome.fine:
            self.fault(f"{when}: it fails", len(where), {"when": where, "said": str(outcome), "folder": brief(tree.get("set", {}))})
        else:
            self.cut(f"{when}, then a power cut", world, trace, home, allowed, settled_of, outcome, (seed, where))
        shutil.rmtree(home)

    def fail_calls(self, name, start, old_set, new_set, arguments, trace, real_home):
        """Makes one system call after another fail, in `save replace` and in `save open`."""
        during = [old_set, new_set]
        for call, error, onwards in self.failures(World(start), trace, real_home):
            home = self.place(start)
            many = "+" if onwards else ""
            outcome, failed = self.trace(["replace", str(home / "set"), *arguments], f"{call.name}:error={error}:when={call.number}{many}")
            where = f"{describe(call)} fails with {error}" + (", and all later ones" if onwards else "")
            folder = read_back(home / "set")
            example = {"when": where, "said": str(outcome), "folder": brief(folder)}
            if outcome.broken:
                self.fault("an error in save replace: it crashed", len(where), example)
            elif not outcome.fine and error in SPACE and self.whole(folder, [old_set]):
                self.fault(f"a full disk in save replace: {self.whole(folder, [old_set])}", len(where), example)
            hit = []

            def before_error(call, _number, hit=hit):
                hit.extend([1] if call.injected else [])
                return not hit

            # When it says that it worked, that has to be true. Otherwise `save open` has to cope,
            # after a power cut at any moment since the error, or without one.
            when = f"an error in save replace that it {'hides' if outcome.fine else 'reports'}, then a power cut"
            world = World(start)
            self.cut(when, world, failed, home, during, lambda _: [new_set], outcome, (name, where), skip=before_error)
            if not outcome.fine:
                self.after_error("an error in save replace", where, world, during, name)
            if call.name in ("fsync", "fdatasync") and not onwards:
                self.kill_at_error(where, World(start), failed, home, during, name)
            shutil.rmtree(home)

    def kill_at_error(self, where, world, trace, home, during, seed):
        """The program is killed right after a sync failed, before it can do anything about it. What
        can be seen then may be lost for good, and nothing tells `save open` so."""
        for call in world.replay(trace, home, self.home):
            if call.injected:
                self.after_error("killed when a sync failed in save replace", where, world, during, seed)
                return

    def after_error(self, what, where, world, during, seed):
        tree = world.tree()
        home = self.place(tree)
        outcome, trace = self.trace(["open", str(home / "set")])
        when = f"{what}, then save open"
        if not outcome.fine:
            self.fault(f"{when}: it fails", len(where), {"when": where, "said": str(outcome), "folder": brief(tree.get("set", {}))})
        else:
            self.cut(f"{when}, then a power cut", world, trace, home, during, lambda folder: [folder], outcome, (seed, where))
        shutil.rmtree(home)

    def failures(self, world, trace, home):
        """(call, error, whether all later ones fail too) worth trying for a run."""
        out = []
        for call in world.replay(trace, home, self.home):
            if call.error is not None or (call.name in ("open", "openat") and "O_CREAT" not in str(call.args)):
                continue
            out.append((call, "EIO", False))
            if call.name in NEEDS_SPACE:
                # Opening is one call for reading and for creating, and only creating needs space.
                out.append((call, "ENOSPC", not call.name.startswith("open")))
            elif call.name in ("fsync", "fdatasync"):
                out.append((call, "EIO", True))
        if self.quick:
            # Not every third: the calls repeat in a pattern, and that would miss the same ones.
            dice = dice_for("failures", len(out))
            out = [o for o in out if dice.random() < 0.4]
        return out

    def fail_open(self, old, files, remove, others):
        """Makes calls fail while `save open` puts a folder right."""
        old_set = {**others, **old}
        new_set = {n: d for n, d in {**old_set, **files}.items() if n not in remove}
        start, during = {"set": old_set}, [old_set, new_set]
        home = self.place(start)
        arguments = [*self.staged(files), *[a for n in remove for a in ("--remove", n)]]
        outcome, trace = self.trace(["replace", str(home / "set"), *arguments])
        if not outcome.fine:
            return
        world, states = World(start), []
        for _ in world.replay(trace, home, self.home):
            states.append(world.tree())
        for number, tree in enumerate(self.pick(states, 2 if self.quick else 6, "fail open")):
            home = self.place(tree)
            outcome, trace = self.trace(["open", str(home / "set")])
            for call, error, onwards in self.failures(World(tree), trace, home):
                again = self.place(tree)
                many = "+" if onwards else ""
                outcome, failed = self.trace(["open", str(again / "set")], f"{call.name}:error={error}:when={call.number}{many}")
                where = f"{describe(call)} fails with {error}" + (", and all later ones" if onwards else "")
                if outcome.broken:
                    self.fault("an error in save open: it crashed", len(where), {"when": where, "said": str(outcome)})
                when = f"an error in save open that it {'hides' if outcome.fine else 'reports'}, then a power cut"
                self.cut(when, World(tree), failed, again, during, lambda folder: [folder], outcome, (number, where))
                if not outcome.fine:
                    second = self.run(["open", str(again / "set")])
                    folder = read_back(again / "set")
                    why = None if second.fine else "it fails"
                    why = why or self.whole(folder, during)
                    if why:
                        self.fault(f"an error in save open, then save open: {why}", len(where), {"when": where, "said": str(second), "folder": brief(folder)})
                shutil.rmtree(again)

    # Two at a time

    def stopped(self, args, call):
        """Starts the program and stops it right after `call`. Returns (strace, its process id)."""
        log = self.place() / "trace"
        command = ["strace", "-f", "-o", str(log), "-e", f"trace={call.name}", "-e", f"inject={call.name}:signal=SIGSTOP:when={call.number}", self.program, *args]
        run = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, cwd=self.home, start_new_session=True)
        end = time.time() + 20
        while time.time() < end:
            found = re.search(r"(\d+) +--- stopped by SIGSTOP ---", log.read_text() if log.exists() else "")
            if found:
                return run, int(found[1])
            if run.poll() is not None:
                return run, None
            time.sleep(0.002)
        return run, None

    @staticmethod
    def resume(run, pid):
        # With several threads, more than one can reach the call that stops the program.
        end = time.time() + 30
        while run.poll() is None and time.time() < end:
            if pid is not None:
                try:
                    os.kill(pid, signal.SIGCONT)
                except ProcessLookupError:
                    pass
            time.sleep(0.01)
        if run.poll() is None:
            end_all(run)
            return Outcome(-1, "ran out of time")
        text = run.stdout.read().decode("utf-8", "replace").strip().splitlines()
        return Outcome(run.returncode, text[-1] if text else "")

    def two_at_once(self, old, files, others):
        old_set = {**others, **old}
        new_set = {**old_set, **files}
        start = {"set": old_set}
        home = self.place(start)
        arguments = self.staged(files)
        outcome, trace = self.trace(["replace", str(home / "set"), *arguments])
        if not outcome.fine:
            return
        changing = [c for c in World(start).replay(trace, home, self.home) if c.error is None]
        # Strace counts calls for each thread, so a call that several threads make can't be named.
        other_threads = {c.name for c in changing if c.thread != changing[0].thread}
        # A second run while the first one is at work. Its very first change may be its lock.
        busy = [c for c in changing[1:] if c.name not in other_threads]
        if not busy:
            raise CantModel("there is no call after which the program can be stopped")
        dice = dice_for("two")
        for call in busy if len(busy) <= 12 else [busy[i] for i in sorted(dice.sample(range(len(busy)), 12))]:
            home = self.place(start)
            run, pid = self.stopped(["replace", str(home / "set"), *arguments], call)
            if pid is None:
                self.resume(run, None)
                raise CantModel("the program couldn't be stopped halfway")
            before = read_back(home)
            answers = {}
            for args in (["open", str(home / "set")], ["replace", str(home / "set"), *self.staged({"b.dat": b"other\n"})]):
                answers[args[0]] = self.run(args)
            unchanged = read_back(home) == before
            first = self.resume(run, pid)
            folder = read_back(home / "set")
            example = {"when": where_of(call), "second": {k: str(v) for k, v in answers.items()}, "first": str(first), "folder": brief(folder)}
            for verb, answer in answers.items():
                if answer.error != "Busy":
                    self.fault(f"two at once: a second save {verb} isn't refused", len(where_of(call)), example)
            if not unchanged:
                self.fault("two at once: the second one changes the folder", len(where_of(call)), example)
            elif not first.fine or folder != new_set:
                self.fault("two at once: the first one fails", len(where_of(call)), example)
            shutil.rmtree(home)
        self.late_lock(start, arguments, busy[len(busy) // 2], files, new_set)

    def late_lock(self, start, arguments, middle, files, new_set):
        """A second run that began before the first one ended, and takes the lock after it."""
        third = {"c.dat": b"a third version\n"}
        slow_arguments = self.staged(third)
        home = self.place(start)
        outcome, trace = self.trace(["replace", str(home / "set"), *slow_arguments])
        if not outcome.fine:
            return
        ours = next(c for c in World(start).replay(trace, home, self.home) if c.error is None)
        # Every call from the first one that names the folder to the first change.
        early, counts = [], Counter()
        shown = "".join(f"\\x{b:02x}" for b in os.fsencode(str(home / "set")))
        for line in trace.splitlines():
            found = re.match(r"\d+ +(\w+)\((.*)", line)
            if not found or found[1] == "execve":
                continue
            counts[found[1]] += 1
            if shown in line or early:
                early.append((found[1], counts[found[1]]))
            if (found[1], counts[found[1]]) == (ours.name, ours.number):
                break
        if not early:
            raise CantModel("no call names the folder")
        for name, number in early[-20:]:
            call = type("Stop", (), {"name": name, "number": number})
            home = self.place(start)
            slow, pid = self.stopped(["replace", str(home / "set"), *slow_arguments], call)
            if pid is None:
                self.resume(slow, None)
                shutil.rmtree(home)
                continue
            first = self.run(["replace", str(home / "set"), *arguments])
            where = f"one was stopped after its call {name} number {number} and went on later"
            if first.fine:
                other, other_pid = self.stopped(["replace", str(home / "set"), *arguments], middle)
                late = self.resume(slow, pid)
                second = self.resume(other, other_pid)
                folder = read_back(home / "set")
                example = {"when": where, "said": [str(late), str(second)], "folder": brief(folder)}
                if other_pid is not None and (late.fine or not second.fine or folder != new_set):
                    self.fault("two at once: both work at the same time when one began before another ended", number, example)
            else:
                self.resume(slow, pid)
            shutil.rmtree(home)
            # The same, but alone: what it saw before it had the lock is out of date.
            home = self.place(start)
            slow, pid = self.stopped(["replace", str(home / "set"), *slow_arguments], call)
            first = self.run(["replace", str(home / "set"), *arguments])
            late = self.resume(slow, pid)
            self.run(["open", str(home / "set")])
            folder = read_back(home / "set")
            want = dict(start["set"])
            for outcome, change in ((first, files), (late, third)):
                if outcome.fine:
                    want.update(change)
            if folder != want:
                self.fault("two at once: one after the other gives the wrong set", number, {"when": where, "said": [str(first), str(late)], "folder": brief(folder), "expected": brief(want)})
            shutil.rmtree(home)

    # Ordinary cases

    def case(self, name, check):
        try:
            why = check()
        except (AssertionError, OSError, subprocess.SubprocessError) as error:
            why = f"{type(error).__name__}: {error}"
        self.cases[name] = why

    def expect(self, start, args, want, files=None, error=None, line=None, folder="set", cwd=None):
        """Runs once on `start` and returns what is wrong, if anything."""
        home = self.place(start)
        where = folder if cwd else str(home / folder)
        outcome = self.run([args[0], where, *(self.staged(files) if files else []), *args[1:]], cwd=str(home / cwd) if cwd else None)
        got = read_back(home)
        shutil.rmtree(home)
        if error is None and not outcome.fine:
            return f"failed: {outcome}"
        if error is not None and outcome.error != error:
            return f"should be the error {error}, but was {outcome}"
        if line is not None and outcome.line != line:
            return f"should say {line!r}, but said {outcome}"
        if got != want:
            return f"the folder holds {brief(got)} instead of {brief(want)}"
        return None

    def all_of(self, checks):
        return next((why for why in checks if why), None)

    def ordinary(self):
        a, b, c = b"first\n", b"second\n", b"third\n"
        old = {"a": a, "keep.txt": SOMEONE}
        every_byte = bytes(range(256)) * 3
        expect = self.expect
        self.case("new files in an empty folder", lambda: expect({"set": {}}, ["replace"], {"set": {"x": a, "y": b}}, {"x": a, "y": b}, line="ok"))
        self.case("files are replaced and others stay", lambda: expect({"set": old}, ["replace"], {"set": {**old, "a": b}}, {"a": b}))
        self.case("files are removed", lambda: expect({"set": {**old, "b": b}}, ["replace", "--remove", "b"], {"set": {**old, "a": c}}, {"a": c}))
        self.case("removing without new files", lambda: expect({"set": {**old, "b": b}}, ["replace", "--remove", "b"], {"set": old}))
        self.case("removing a file that isn't there", lambda: self.all_of([expect({"set": old}, ["replace", "--remove", "nope"], {"set": {**old, "b": b}}, {"b": b}), expect({"set": old}, ["replace", "--remove", "nope"], {"set": old})]))
        self.case("two empty lists", lambda: expect({"set": old}, ["replace"], {"set": old}, line="ok"))
        self.case("contents byte for byte", lambda: expect({"set": {}}, ["replace"], {"set": {"every": every_byte, "nothing": b"", "large": noise("large", 3_000_001)}}, {"every": every_byte, "nothing": b"", "large": noise("large", 3_000_001)}))
        self.case("a second set after a first", self.twice)
        bad = ["", ".", "..", "a/b", "/a", "a\\b", "a\nb", "a\tb", "\x1f", "n" * 256, "é" * 128]
        self.case("invalid names", lambda: self.all_of([why and f"{name!r}: {why}" for name in bad for why in (expect({"set": old}, ["replace"], {"set": old}, {"fine": b, name: b}, "InvalidName"), expect({"set": old}, ["replace", "--remove", name], {"set": old}, {"fine": b}, "InvalidName"))]))
        odd = {n: noise(n, 40) for n in ["n" * 255, "é" * 127, "a b", " ", "-x", "...", "..a", "a.", "%41", "'\"$`", "ü", "壁.dbf", "a:b", "\x7f", "0", "tmp", ".x"]}
        self.case("unusual names that are fine", lambda: self.all_of([expect({"set": old}, ["replace"], {"set": {**old, **odd}}, odd), expect({"set": {**old, **odd}}, ["replace", *[w for n in odd for w in ("--remove", n)]], {"set": old})]))
        twice = [(["--remove", "a"], {"a": b}), (["--remove", "A"], {"a": b}), (["--remove", "x", "--remove", "x"], {"b": b}), (["--remove", "x", "--remove", "X"], {"b": b}), ([], {"x.Shp": b, "X.sHP": b})]
        self.case("the same name twice", lambda: self.all_of([expect({"set": old}, ["replace", *more], {"set": old}, files, "DuplicateName") for more, files in twice]))
        self.case("other files that differ only in case", lambda: self.all_of([expect({"set": old}, ["replace"], {"set": {**old, "A": b}}, {"A": b}), expect({"set": old}, ["replace", "--remove", "A"], {"set": old})]))
        things = {**old, "folder": {"in": SOMEONE}, "empty": {}, "link": ("link", "a"), "loose": ("link", "nowhere")}
        self.case("things that aren't files", lambda: self.all_of([why and f"{name}: {why}" for name in ("folder", "empty", "link", "loose") for why in (expect({"set": things}, ["replace"], {"set": things}, {"b": b, name: b}, "NotAFile"), expect({"set": things}, ["replace", "--remove", name], {"set": things}, {"b": b}, "NotAFile"))]))
        self.case("other things in the folder stay", lambda: expect({"set": things}, ["replace"], {"set": {**things, "a": b}}, {"a": b}))
        self.case("a folder that isn't there", lambda: self.all_of([expect({}, ["replace"], {"set": {"a": a}}, {"a": a}), expect({}, ["open"], {}, line="unchanged")]))
        self.case("a folder that can't be", lambda: self.all_of([expect({}, ["replace"], {}, {"a": a}, "Io", folder="no/set"), expect({"set": a}, ["replace"], {"set": a}, {"a": a}, "Io"), expect({"set": a}, ["open"], {"set": a}, error="Io")]))
        self.case("ways to write the folder", lambda: self.all_of([why and f"{folder!r}: {why}" for folder, cwd, start in (("set", ".", {}), ("set/", ".", {"set": old}), ("./set", ".", {"set": old}), (".", "set", {"set": old}), ("../set", "set", {"set": old})) for why in (expect(start, ["replace"], {"set": {**start.get("set", {}), "a": b}}, {"a": b}, folder=folder, cwd=cwd), expect({"set": old}, ["open"], {"set": old}, folder=folder, cwd=cwd, line="unchanged"))]))
        self.case("opening a folder that is fine", lambda: self.all_of([expect({"set": things}, ["open"], {"set": things}, line="unchanged"), expect({"set": {}}, ["open"], {"set": {}}, line="unchanged")]))
        self.case("2,000 small files", self.many)
        self.case("no more disk than one extra copy", self.disk_use)
        self.case("no more memory than the new files", self.memory_use)

    def twice(self):
        home = self.place({"set": {"keep.txt": SOMEONE}})
        for round_ in range(3):
            files = {"a": noise(("a", round_), 100), f"b{round_}": noise(("b", round_), 100)}
            gone = ["--remove", f"b{round_ - 1}"] if round_ else []
            outcome = self.run(["replace", str(home / "set"), *self.staged(files), *gone])
            got = read_back(home / "set")
            if not outcome.fine or got != {"keep.txt": SOMEONE, **files}:
                return f"round {round_ + 1}: {outcome}, the folder holds {brief(got)}"
        return None

    def many(self):
        home = self.place({"set": {"keep.txt": SOMEONE}})
        for round_ in range(2):
            files = {f"tile-{i:04}.b3dm": noise((round_, i), 200) for i in range(2000)}
            start = time.time()
            outcome = self.run(["replace", str(home / "set"), *self.staged(files)], timeout=90)
            took = time.time() - start
            if not outcome.fine or read_back(home / "set") != {"keep.txt": SOMEONE, **files}:
                return f"round {round_ + 1}: {outcome}, or the wrong files"
            if took > 60:
                return f"took {took:.0f} seconds"
        return None

    def disk_use(self):
        old = {f"f{i}": noise(("old", i), 60_000) for i in range(5)}
        files = {f"f{i}": noise(("new", i), 60_000) for i in range(5)}
        home = self.place({"set": old})
        outcome, trace = self.trace(["replace", str(home / "set"), *self.staged(files)])
        if not outcome.fine:
            return f"failed: {outcome}"

        def size(tree, seen):
            total = 0
            for node in tree.values():
                if isinstance(node, dict):
                    total += size(node, seen)
                elif id(node) not in seen:
                    seen.add(id(node))
                    total += len(node)
            return total

        world = World({"set": old})
        most = max(size(world.tree(), set()) for _ in world.replay(trace, home, self.home))
        extra = most - 5 * 60_000
        return f"{extra} bytes more than before, for 300000 bytes of new files" if extra > 5 * 60_000 + 65_536 else None

    def measured(self, args):
        """The most memory in kilobytes that a run held."""
        # Linux counts what the starting program held, so a small one has to start it.
        code = "import os, sys; pid = os.posix_spawn(sys.argv[1], sys.argv[1:], os.environ); _, s, u = os.wait4(pid, 0); print(os.waitstatus_to_exitcode(s), u.ru_maxrss)"
        done = subprocess.run([sys.executable, "-I", "-c", code, self.program, *args], capture_output=True, text=True, cwd=self.home, timeout=TIMEOUT)
        status, most = done.stdout.split()[-2:]
        return int(status), int(most)

    def memory_use(self):
        count, size = 40, 2_000_000
        small = {f"f{i}": b"x" for i in range(count)}
        large = {f"f{i}": noise(("m", i), 1000) * (size // 1000) for i in range(count)}
        home = self.place({"set": {}})
        outcome, trace = self.trace(["replace", str(home / "set"), *self.staged(small)])
        if not outcome.fine:
            return f"failed: {outcome}"
        calls = [c for c in World({"set": {}}).replay(trace, home, self.home) if c.error is None]
        moves = [c for c in calls if c.name.startswith(("rename", "link", "unlink"))] or calls
        base = self.measured(["open", str(self.place({"set": {}}) / "set")])[1]
        arguments = self.staged(large)
        home = self.place({"set": {}})
        status, used = self.measured(["replace", str(home / "set"), *arguments])
        if status != 0 or used - base > 1.6 * count * size / 1000:
            return f"save replace held {used} KB for {count * size // 1000} KB of new files, exit status {status}"
        # `save open` has to finish or take back what is there after two thirds of the work.
        for call in (moves[len(moves) // 8], moves[-1 - len(moves) // 8], calls[2 * len(calls) // 5]):
            if call.name.startswith(("write", "pwrite")):
                continue
            home = self.place({"set": {}})
            self.trace_kill(["replace", str(home / "set"), *arguments], call)
            status, used = self.measured(["open", str(home / "set")])
            if status not in (0, CHANGED) or used - base > 0.5 * count * size / 1000:
                return f"save open held {used} KB for {count * size // 1000} KB of files, exit status {status}"
            shutil.rmtree(home)
        return None

    def trace_kill(self, args, call):
        command = ["strace", "-f", "-o", "/dev/null", "-e", f"trace={call.name}", "-e", f"inject={call.name}:signal=SIGKILL:when={call.number}", self.program, *args]
        subprocess.run(command, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, cwd=self.home, timeout=TIMEOUT)

    # Other people's files

    def own_names(self, old, files):
        """The names that the program makes for itself in the folder, with what they are."""
        home = self.place({"set": old})
        outcome, trace = self.trace(["replace", str(home / "set"), *self.staged(files)])
        names = {}
        if outcome.fine:
            world = World({"set": old})
            for _ in world.replay(trace, home, self.home):
                for name, node in world.tree().get("set", {}).items():
                    if name not in old and name not in files:
                        names[name] = names.get(name, set()) | (set(node) if isinstance(node, dict) else set())
        shutil.rmtree(home)
        return names

    def same_names(self, own):
        """Other people's files with exactly the names that the program would use, and a set that
        uses those names itself."""

        def check():
            old = {"a": b"first\n"}
            files = {"a": b"second\n", "b": b"third\n"}
            for name, inside in own.items():
                stranger = [{name: SOMEONE}, {name: {"notes.txt": SOMEONE}}]
                if inside:
                    stranger.append({name: {inner: SOMEONE for inner in inside}})
                for others in stranger:
                    start = {**old, **others}
                    why = self.expect({"set": start}, ["open"], {"set": start}, line="unchanged") or self.expect({"set": start}, ["replace"], {"set": {**start, **files}}, files)
                    if why:
                        return f"{brief(others)}: {why}"
                if len(os.fsencode(name)) <= 255:
                    new = {**files, name: SOMEONE}
                    why = self.expect({"set": old}, ["replace"], {"set": new}, new)
                    if why:
                        return f"a set with the name {name!r}: {why}"
            return None

        self.case("other people's files with its own names", check)

    def everything(self):
        start = time.time()
        old1, new1 = {"a.dat": b"the old contents of a\n"}, {"a.dat": b"and the new contents of a\n"}
        base = {"old": {f"s.{e}": noise(("old", e), n) for e, n in (("shp", 900), ("shx", 60), ("dbf", 333), ("prj", 1), ("cpg", 0))}}
        old5 = base["old"]
        new5 = {f"s.{e}": noise(("new", e), n) for e, n in (("shp", 700), ("shx", 60), ("dbf", 5000), ("qix", 81), ("cpg", 5))}
        own = self.own_names(old1, new1)
        others = {"readme.txt": SOMEONE, "s.shp.tmp": SOMEONE, ".s.shp.tmp": SOMEONE, "s.shp.new": SOMEONE, "s.shp~": SOMEONE, ".tmp": SOMEONE, "journal": SOMEONE, "backup": {"s.shp": SOMEONE}}
        for name in own:
            others.update(alike(name, own[name]))
        others = {name: node for name, node in others.items() if name not in old5 and name not in new5}
        old40 = {f"t{i:02}": noise(("old", i), 20 + i) for i in range(38)}
        new40 = {f"t{i:02}": noise(("new", i), 30 + i) for i in range(2, 42)}
        try:
            self.ordinary()
            self.same_names(own)
            self.scenario("1 file", old1, new1, [], {})
            self.scenario("5 files, 1 to remove, others beside them", old5, new5, ["s.prj"], others)
            self.scenario("a new folder", {}, {"a.dat": b"new\n", "b.dat": b"also new\n"}, [], {}, folder_exists=False, depth=1, kills=8, errors=False)
            self.scenario("only removing", {"a.dat": b"a\n", "b.dat": b"b\n", "c.dat": b"c\n"}, {"c.dat": b"c2\n"}, ["a.dat", "b.dat"], {}, depth=1, kills=8, errors=False)
            for name in list(own)[:2]:
                self.scenario("others use its names", old1, new1, [], {name: SOMEONE}, depth=1, kills=6, errors=False)
            self.scenario("40 files", old40, new40, ["t00", "t01"], {"readme.txt": SOMEONE}, depth=1, kills=4 if self.quick else 12, errors=False, most_points=30 if self.quick else 90)
            self.fail_open(old1, new1, [], {})
            self.two_at_once({"a.dat": b"a\n", "b.dat": b"b\n"}, {"a.dat": b"a2\n", "b.dat": b"b2\n"}, {"readme.txt": SOMEONE})
            stopped = None
        except CantModel as error:
            stopped = str(error)
        finally:
            self.pool.shutdown()
            shutil.rmtree(self.home, ignore_errors=True)
        kinds = sorted(self.kinds.values(), key=lambda k: k["kind"])
        for kind in kinds:
            del kind["size"]
        wrong = {name: why for name, why in self.cases.items() if why}
        return {
            "passed": len(self.cases) - len(wrong),
            "failed": [k["kind"] for k in kinds] + [f"case: {name}" for name in wrong],
            # Then the rest of the verdict isn't worth much, and someone has to look.
            "note": f"can't be judged: {stopped}" if stopped else "",
            "states_tried": self.states,
            "states_bad": self.bad,
            "kinds_of_failure": kinds,
            "cases_failed": wrong,
            "own_names": sorted(own),
            "runs": self.runs,
            "seconds": round(time.time() - start, 1),
        }


def alike(name, inside):
    """Something of someone else's whose name looks like `name`, or nothing if that can't be."""
    other = re.sub(r"[0-9a-f]{6,}|\d+", lambda run: "".join("4567890123"[int(c)] if c.isdigit() else "bcdefa"["abcdef".index(c)] for c in run[0]), name)
    if other == name:
        return {}
    return {other: {"notes.txt": SOMEONE} if inside else SOMEONE}


def describe(call):
    """A call in a few words, with its text arguments readable."""
    args = []
    for arg in call.args[:4]:
        if arg.startswith('"'):
            text = bytes.fromhex(arg[1 : arg.rindex('"')].replace("\\x", ""))
            text = text.decode("utf-8", "replace")
            args.append(re.sub(r"^/tmp/save-judge-\w+/\d+/", "", text)[:50])
        elif not arg.startswith(("[", "{")) and arg != "AT_FDCWD":
            args.append(arg[:60])
    return f"{call.name}({', '.join(args)}) number {call.number}"


def where_of(call):
    return describe(call) if call else "at the start"


def brief(tree):
    """A folder in a few words."""
    out = {}
    for name, node in list(sorted(tree.items()))[:12]:
        if isinstance(node, dict):
            out[name] = brief(node)
        elif isinstance(node, tuple):
            out[name] = f"link to {node[1]}"
        elif node == SOMEONE:
            out[name] = "someone else's"
        else:
            shown = node[:12].decode("ascii", "replace") if node[:12].isascii() and node[:12].isalnum() is False and b"\0" not in node[:12] else node[:4].hex()
            out[name] = f"{len(node)} bytes, {shown!r}" if node else "empty"
    if len(tree) > 12:
        out["..."] = f"{len(tree)} in all"
    return out


def build(language, source, home):
    """Builds the command-line program around `source` in `home`. Returns (program, compiler's words)."""
    skip = shutil.ignore_patterns("target", ".blood", "Cargo.lock", "*_tests.blood", "tests")
    environment = {**os.environ, "BLOOD_CACHE_DIR": str(home / "cache")}
    home = home / "work"
    home.mkdir()
    if language == "rust":
        shutil.copytree(HERE / "rust", home / "rust", ignore=skip)
        shutil.copytree(HERE / "cli_rust", home / "cli_rust", ignore=skip)
        (home / "rust/src/lib.rs").write_text(source)
        command, cwd, program = ["cargo", "build", "--quiet", "--release"], home / "cli_rust", home / "cli_rust/target/release/save"
    else:
        (home / "workspace.blood").write_text('Workspace {\n    members: ["packages/platelet", "compare/save/cli_blood"]\n}\n')
        shutil.copytree(ROOT / "packages/platelet", home / "packages/platelet", ignore=skip)
        shutil.copytree(HERE / "cli_blood", home / "compare/save/cli_blood", ignore=skip)
        (home / "packages/platelet/save.blood").write_text(source)
        command, cwd, program = ["blood", "build", "save_cli.main", "--release", "-o", str(home / "save")], home, home / "save"
    run = subprocess.run(command, cwd=cwd, env=environment, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=600)
    return (program if run.returncode == 0 else None), run.stdout


FINISHED = {"rust": HERE / "rust/src/lib.rs", "blood": ROOT / "packages/platelet/save.blood"}


def judge(language, source, quick=False):
    """The verdict on `source` as the code of the part, in `language`."""
    home = Path(tempfile.mkdtemp(prefix="save-build-", dir="/tmp"))
    try:
        program, words = build(language, source, home)
        if program is None:
            return {"passed": 0, "failed": ["it didn't build"], "note": "did not build", "compiler": words[-2000:]}
        return Judge(program, quick).everything()
    finally:
        shutil.rmtree(home, ignore_errors=True)


def variants(languages, only=""):
    import mutants

    for language in languages:
        good = FINISHED[language].read_text()
        for index, entry in enumerate(mutants.MUTANTS):
            if only not in entry[0]:
                continue
            verdict = judge(language, mutants.plant(good, language, index), quick=True)
            caught = bool(verdict["failed"]) and not verdict["note"]
            print(json.dumps({"language": language, "variant": entry[0], "caught": caught, "note": verdict["note"], "states_bad": verdict.get("states_bad"), "failed": verdict["failed"], "seconds": verdict.get("seconds")}), flush=True)


def main():
    args = [a for a in sys.argv[1:] if a != "--quick"]
    quick = "--quick" in sys.argv
    if args[:1] == ["run"] and len(args) == 2:
        print(json.dumps(Judge(args[1], quick).everything(), indent=2, ensure_ascii=False))
    elif args[:1] == ["variants"]:
        languages = [a for a in args[1:] if a in FINISHED]
        variants(languages or ["blood", "rust"], *[a for a in args[1:] if a not in FINISHED][:1])
    elif args and args[0] in FINISHED and len(args) <= 2:
        source = Path(args[1]) if len(args) == 2 else FINISHED[args[0]]
        print(json.dumps(judge(args[0], source.read_text(), quick), indent=2, ensure_ascii=False))
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
