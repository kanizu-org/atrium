"""What a disk may hold after a power cut, worked out from the system calls of a program.

`World` is a folder tree in two versions: what programs see now, and what is safely on disk, with
every change in between. `World.replay` feeds it the output of `strace`. `World.crashes` gives the
trees that a power cut may leave, by the rules in SPEC.md.

A call that changes files in a way that isn't modelled raises `CantModel`. It never guesses.
"""
import copy
import os
import random
import re


class CantModel(Exception):
    pass


class Write:
    """One change to the contents of a file: bytes at a position, or a new length."""

    def __init__(self, at, data, length=None):
        self.at, self.data, self.length = at, data, length
        self.safe = self.doomed = False


class File:
    kind = "file"

    def __init__(self, data=b"", target=None):
        self.now, self.base, self.writes = data, data, []
        self.target = target  # for symbolic links

    def write(self, at, data, safe=False):
        if data:
            change = Write(at, data)
            change.safe = safe
            self.writes.append(change)
            self.now = put(self.now, at, data)

    def cut(self, length):
        if length != len(self.now):
            self.writes.append(Write(0, b"", length))
            self.now = self.now[:length].ljust(length, b"\0")

    def settle(self):
        while self.writes and self.writes[0].safe:
            self.base = after(self.base, self.writes.pop(0), "kept")

    def sync(self, covered=None):
        for change in self.writes if covered is None else covered:
            change.safe = not change.doomed
        self.settle()

    def unsafe(self):
        return [change for change in self.writes if not change.safe]

    def crashed(self, fate):
        """The contents after a power cut. `fate` says what becomes of each unsafe write."""
        data = self.base
        for change in self.writes:
            data = after(data, change, "kept" if change.safe else fate(change))
        return data


def put(old, at, data):
    old = old.ljust(at, b"\0")
    return old[:at] + data + old[at + len(data) :]


def after(old, change, fate):
    """The contents `old` after a write that was kept, lost, or kept in part."""
    if change.length is not None:
        return old[: change.length].ljust(change.length, b"\0") if fate == "kept" else old
    at, data, half = change.at, change.data, (len(change.data) + 1) // 2
    if fate == "kept":
        return put(old, at, data)
    if fate == "lost":
        return old
    if fate == "too short":
        return put(old, at, data[:half])
    full = old.ljust(at + len(data), b"\0")
    if fate == "zeros":
        return full
    if fate == "zeros at the end":
        return put(full, at, data[:half])
    return put(full, at + half, data[half:])  # zeros at the start


FATES = ["lost", "zeros", "too short", "zeros at the end", "zeros at the start"]


class Change:
    """One change to the names in one folder. It is never kept without the change it `brings`, the
    other half of a rename between two folders."""

    def __init__(self, sets, text, brings=None):
        self.sets, self.text, self.brings, self.safe = sets, text, brings, False


class Folder:
    kind = "folder"

    def __init__(self, names=None):
        self.now = dict(names or {})
        self.base = dict(self.now)
        self.changes = []

    def change(self, sets, text, brings=None):
        change = Change(sets, text, brings)
        self.changes.append(change)
        apply(self.now, sets)
        return change

    def settle(self):
        while self.changes and self.changes[0].safe:
            apply(self.base, self.changes.pop(0).sets)

    def sync(self, covered=None):
        for change in self.changes if covered is None else covered:
            change.safe = True
            if change.brings:
                change.brings.safe = True
        self.settle()


def apply(names, sets):
    for name, node in sets.items():
        if node is None:
            names.pop(name, None)
        else:
            names[name] = node


# A plain tree is a dict of names. Its values are bytes for a file, a dict for a folder and
# ("link", target) for a symbolic link. A `Shared` file has several names.
class Shared(bytes):
    pass


def from_plain(tree):
    return Folder({name: from_plain(node) if isinstance(node, dict) else File(target=node[1]) if isinstance(node, tuple) else File(node) for name, node in tree.items()})


def key_of(tree):
    """Something hashable that is the same for equal trees."""
    return tuple(sorted((name, key_of(node) if isinstance(node, dict) else node) for name, node in tree.items()))


def materialize(tree, path, made=None):
    """Writes a plain tree to the real folder `path`, which must exist."""
    made = {} if made is None else made
    for name, node in tree.items():
        where = os.path.join(path, name)
        if isinstance(node, dict):
            os.mkdir(where)
            materialize(node, where, made)
        elif isinstance(node, tuple):
            os.symlink(node[1], where)
        elif isinstance(node, Shared) and id(node) in made:
            os.link(made[id(node)], where)
        else:
            made[id(node)] = where
            with open(where, "wb") as f:
                f.write(node)


def read_back(path):
    """The plain tree at `path`, or an empty one if nothing is there."""
    tree = {}
    try:
        entries = list(os.scandir(path))
    except FileNotFoundError:
        return tree
    for entry in entries:
        if entry.is_symlink():
            tree[entry.name] = ("link", os.readlink(entry.path))
        elif entry.is_dir():
            tree[entry.name] = read_back(entry.path)
        else:
            with open(entry.path, "rb") as f:
                tree[entry.name] = f.read()
    return tree


class Handle:
    """An open file description. `outside` is the path of a file that isn't in the world."""

    def __init__(self, node, flags=(), outside=None, path=""):
        self.node, self.flags, self.outside, self.at, self.path = node, flags, outside, 0, path


class Call:
    def __init__(self, name, args, result, error, injected, number, thread):
        self.name, self.args, self.result, self.error = name, args, result, error
        self.injected, self.number, self.thread = injected, number, thread


SYNCED = {"O_SYNC", "O_DSYNC"}
# Calls that change nothing on disk, or only what SPEC.md leaves open, such as dates.
HARMLESS = set(
    """access alarm arch_prctl brk capget clock_getres clock_gettime clock_nanosleep epoll_create1
    epoll_ctl epoll_pwait epoll_wait eventfd2 exit exit_group faccessat faccessat2 fadvise64 fchmod fchmodat
    chmod chown fchown fchownat lchown flock fstat fstatfs futex futimesat getcwd getdents getdents64 getegid geteuid getgid getitimer
    getpgrp getpid getppid getrandom getrlimit getrusage gettid gettimeofday getuid getxattr
    fgetxattr lgetxattr ioctl kill lstat madvise membarrier mincore mlock mprotect mremap munlock munmap nanosleep
    newfstatat pipe pipe2 poll ppoll prctl pread64 preadv preadv2 prlimit64 pselect6 readahead
    readlink readlinkat restart_syscall rseq rt_sigaction rt_sigprocmask rt_sigreturn
    rt_sigtimedwait sched_getaffinity sched_getparam sched_getscheduler sched_setaffinity sched_yield select
    set_robust_list set_tid_address setitimer sigaltstack stat statfs statx sync_file_range
    sysinfo tgkill time times umask uname utime utimensat utimes wait4 waitid""".split()
)


def split_args(text):
    """The top-level arguments of a call. Strings are in hex, so quotes can't confuse this."""
    args, depth, start, quoted = [], 0, 0, False
    for i, c in enumerate(text):
        if c == '"':
            quoted = not quoted
        elif quoted:
            continue
        elif c in "[{(":
            depth += 1
        elif c in "]})":
            depth -= 1
        elif c == "," and depth == 0:
            args.append(text[start:i].strip())
            start = i + 1
    last = text[start:].strip()
    return args + [last] if last else args


def text_of(arg):
    """The bytes of a string argument."""
    if not arg.startswith('"'):
        raise CantModel(f"an argument that isn't text: {arg[:60]}")
    if arg.endswith("..."):
        raise CantModel("a string that strace cut short")
    return bytes.fromhex(arg[1 : arg.rindex('"')].replace("\\x", ""))


def number_of(arg):
    return int(arg, 0)


LINE = re.compile(r"(\d+) +(.*)")
RESUMED = re.compile(r"<\.\.\. (\w+) resumed>,? ?(.*)", re.S)


class World:
    """`root` is a `Folder` that stands for the real folder that a program works in."""

    def __init__(self, tree):
        self.root = from_plain(tree)
        self.outside = []

    # Trees

    def tree(self):
        """What programs see now."""
        return self._build(lambda change: True, lambda file: file.now)

    def _build(self, kept, contents):
        files, inside = {}, set()

        def names_of(folder):
            names = dict(folder.base)
            for change in folder.changes:
                if change.safe or kept(change):
                    apply(names, change.sets)
            return names

        def plain(folder):
            inside.add(id(folder))
            out = {}
            for name, node in names_of(folder).items():
                if node.kind == "folder":
                    # Only possible when a folder was renamed into itself, which no call allows.
                    assert id(node) not in inside
                    out[name] = plain(node)
                elif node.target is not None:
                    out[name] = ("link", node.target)
                else:
                    if id(node) not in files:
                        files[id(node)] = Shared(contents(node))
                    out[name] = files[id(node)]
            inside.discard(id(folder))
            return out

        return plain(self.root)

    def crashes(self, dice, most=48):
        """(tree, what was lost) for the trees a power cut may leave now: all of them if they are
        few, otherwise the telling ones and a sample."""
        changes, files, seen = [], [], set()

        def visit(node):
            if id(node) in seen:
                return
            seen.add(id(node))
            if node.kind == "file":
                if node.unsafe():
                    files.append(node)
                return
            below = list(node.base.values())
            for change in node.changes:
                if not change.safe:
                    changes.append(change)
                below += [n for n in change.sets.values() if n is not None]
            for n in below:
                visit(n)

        visit(self.root)
        fates = {id(f): self._fates(f) for f in files}

        def build(kept, fate_of):
            # The old name can't be gone before the new one is there.
            whole = set(kept)
            for change in changes:
                if id(change) in whole and change.brings is not None:
                    whole.add(id(change.brings))
            lost = [change.text for change in changes if id(change) not in whole]
            lost += [f"the contents of a file: {fate_of[id(f)][0]}" for f in files if fate_of[id(f)][0] != "kept"]
            tree = self._build(lambda c: id(c) in whole, lambda f: f.crashed(fate_of[id(f)][1]) if id(f) in fate_of else f.crashed(lambda w: "lost"))
            return tree, lost

        everything = [id(c) for c in changes]
        good = {id(f): fates[id(f)][0] for f in files}
        count = 2 ** len(changes)
        for f in files:
            count *= len(fates[id(f)])
        if count <= most:
            for bits in range(count):
                kept = []
                for change in changes:
                    if bits % 2:
                        kept.append(id(change))
                    bits //= 2
                fate_of = {}
                for f in files:
                    bits, which = divmod(bits, len(fates[id(f)]))
                    fate_of[id(f)] = fates[id(f)][which]
                yield build(kept, fate_of)
            return
        yield build([], good)
        yield build(everything, good)
        for f in files:
            for fate in fates[id(f)][1:]:
                yield build(everything, {**good, id(f): fate})
        few = max(2, most // 4)
        steps = range(len(changes)) if len(changes) <= few else sorted(dice.sample(range(len(changes)), few))
        for i in steps:
            yield build(everything[:i] + everything[i + 1 :], good)
            yield build([everything[i]], good)
            yield build(everything[:i], good)
        for _ in range(few):
            share = dice.random()
            kept = [c for c in everything if dice.random() < share]
            yield build(kept, {id(f): dice.choice(fates[id(f)]) for f in files})

    @staticmethod
    def _fates(file):
        """(name, what becomes of each unsafe write) for one file. The first keeps everything."""
        unsafe = file.unsafe()
        out = [("kept", lambda w: "kept")]
        out += [(fate, lambda w, fate=fate: fate) for fate in (FATES if any(w.data for w in unsafe) else FATES[:1])]
        if len(unsafe) > 1:
            for one in {unsafe[0], unsafe[len(unsafe) // 2], unsafe[-1]}:
                out.append(("one write lost", lambda w, one=one: "lost" if w is one else "kept"))
                out.append(("one write zeros", lambda w, one=one: "zeros" if w is one else "kept"))
            middle = unsafe[len(unsafe) // 2 :]
            out.append(("later writes lost", lambda w: "lost" if w in middle else "kept"))
        return out

    # Replaying system calls

    def replay(self, trace, real_root, cwd):
        """Feeds the world the calls in `trace`, the output of strace. Yields each `Call` in the
        world's folder after it was applied, so that the caller can look at the world in between.
        """
        self.real_root, self.cwd = os.path.realpath(real_root), os.path.realpath(cwd)
        table = {n: Handle(None, path=f"fd {n}") for n in range(3)}
        tables, begun, counts, first_exec = {}, {}, {}, True
        for line in trace.splitlines():
            found = LINE.match(line)
            if not found:
                raise CantModel(f"a line of strace: {line[:80]}")
            thread, rest = int(found[1]), found[2]
            if rest.startswith(("+++", "---")):
                continue
            fds = tables.setdefault(thread, table)
            if rest.startswith("<..."):
                name, tail = RESUMED.match(rest).groups()
                head, number, covered = begun.pop(thread)
                if name == "close":
                    continue
                rest = head + tail
            else:
                name = rest[: rest.index("(")]
                number = counts[thread, name] = counts.get((thread, name), 0) + 1
                covered = None
                if rest.endswith("<unfinished ...>"):
                    head = rest[: -len("<unfinished ...>")]
                    if name == "close":
                        # Another thread may get the same number before this call has ended.
                        fds.pop(number_of(head[head.index("(") + 1 :].strip(" ,)")), None)
                    if name in ("fsync", "fdatasync"):
                        handle = fds.get(number_of(head[head.index("(") + 1 :].strip(" ,)")))
                        if handle and handle.node:
                            covered = list(handle.node.writes if handle.node.kind == "file" else handle.node.changes)
                    begun[thread] = head, number, covered
                    continue
            call = self._parse(name, rest, number, thread)
            if call is None:
                continue
            if name == "execve":
                if not first_exec and call.error is None:
                    raise CantModel("the program starts another program")
                first_exec = first_exec and call.error is not None
                continue
            if name in ("clone", "clone3", "fork", "vfork"):
                if call.error is None and "CLONE_FILES" not in rest:
                    raise CantModel("the program starts another process")
                continue
            try:
                changed = self._apply(call, fds, covered)
            except (KeyError, IndexError, ValueError, TypeError) as error:
                raise CantModel(f"couldn't follow {rest[:200]} ({type(error).__name__} {error})") from error
            if changed:
                yield call

    @staticmethod
    def _parse(name, rest, number, thread):
        # `) = ` can't be inside a string, because strings are in hex.
        end = rest.rfind(") = ")
        result = rest[end + 4 :].split()
        if result[0] == "?":
            return None
        value = number_of(result[0])
        error = result[1] if value == -1 and len(result) > 1 and result[1].startswith("E") else None
        return Call(name, split_args(rest[len(name) + 1 : end]), value, error, "(INJECTED)" in rest, number, thread)

    def _find(self, path, at=None):
        """(folder, last name, node or None) for a path, or None if it is outside the world."""
        path = os.fsdecode(path)
        if not path.startswith("/"):
            start = self.cwd if at is None else at
            path = f"{start}/{path}"
        parts = []
        # `..` after a link would need more care, but there are no links on the way in the world.
        for part in path.split("/"):
            if part == "..":
                parts = parts[:-1]
            elif part not in ("", "."):
                parts.append(part)
        real = "/" + "/".join(parts)
        if real == self.real_root:
            return None, "", self.root
        if not real.startswith(self.real_root + "/"):
            return None
        names = real[len(self.real_root) + 1 :].split("/")
        folder = self.root
        for name in names[:-1]:
            folder = folder.now.get(name)
            if folder is None or folder.kind != "folder":
                raise CantModel(f"a path through something that isn't a folder: {real}")
        return folder, names[-1], folder.now.get(names[-1])

    def _path(self, args, fds):
        """Resolves a (folder fd, path) pair of arguments."""
        at = None
        if args[0] != "AT_FDCWD":
            at = fds[number_of(args[0])].path
        return self._find(text_of(args[1]), at)

    def _inside(self, found, what):
        """`found`, if it is in the world. Otherwise notes that the program changes other places."""
        if found is None:
            self.outside.append(what)
            return None
        return found

    def _apply(self, call, fds, covered):
        """Applies a call. Says whether it changed or synced something in the world."""
        name, args = call.name, call.args
        if name in ("fsync", "fdatasync"):
            node = fds[number_of(args[0])].node
            if node is None:
                return False
            if call.error is None:
                node.sync(covered)
            elif node.kind == "file":
                for change in node.writes if covered is None else covered:
                    change.doomed = not change.safe
            return True
        if name in ("sync", "syncfs"):
            if call.error is None and (name == "sync" or fds[number_of(args[0])].node):
                self._sync_all()
            return True
        if name in ("open", "openat", "openat2", "creat"):
            return self._open(call, fds)
        if name == "close":
            if call.error is None:
                fds.pop(number_of(args[0]), None)
            return False
        if name in ("dup", "dup2", "dup3"):
            if call.error is None:
                fds[call.result] = fds[number_of(args[0])]
            return False
        if name == "fcntl":
            if call.error is None and args[1].startswith("F_DUPFD"):
                fds[call.result] = fds[number_of(args[0])]
            elif args[1] not in KNOWN_FCNTL:
                raise CantModel(f"fcntl {args[1]}")
            return False
        if name == "lseek":
            if call.error is None:
                fds[number_of(args[0])].at = call.result
            return False
        if name in ("read", "readv"):
            handle = fds.get(number_of(args[0]))
            if handle and call.result > 0:
                handle.at += call.result
            return False
        if name in ("write", "pwrite64", "writev", "pwritev", "pwritev2"):
            return self._write(call, fds)
        if name in ("copy_file_range", "sendfile"):
            return self._copy(call, fds)
        if name in ("ftruncate", "truncate"):
            node = fds[number_of(args[0])].node if name == "ftruncate" else self._node(self._find(text_of(args[0])), text_of(args[0]))
            if node is None:
                return False
            if call.error is None:
                node.cut(number_of(args[1]))
            return True
        if name == "fallocate":
            node = fds[number_of(args[0])].node
            if args[1] not in ("0", "FALLOC_FL_KEEP_SIZE"):
                raise CantModel(f"fallocate {args[1]}")
            if node is not None and call.error is None and args[1] == "0":
                node.cut(max(len(node.now), number_of(args[2]) + number_of(args[3])))
            return node is not None
        if name in ("rename", "renameat", "renameat2", "link", "linkat"):
            return self._move(call, fds)
        if name in ("unlink", "unlinkat", "rmdir"):
            found = self._path(args, fds) if name == "unlinkat" else self._find(text_of(args[0]))
            if call.error is not None:
                return found is not None
            if self._inside(found, name) is None:
                return False
            found[0].change({found[1]: None}, f"{name} {found[1]}")
            return True
        if name in ("mkdir", "mkdirat", "symlink", "symlinkat"):
            link = name.startswith("symlink")
            rest = args[1:] if link else args
            found = self._path(rest, fds) if name.endswith("at") else self._find(text_of(rest[0]))
            if call.error is not None:
                return found is not None
            if self._inside(found, name) is None:
                return False
            node = File(target=os.fsdecode(text_of(args[0]))) if link else Folder()
            found[0].change({found[1]: node}, f"{name} {found[1]}")
            return True
        if name == "mmap":
            handle = fds.get(number_of(args[4])) if args[4] != "-1" else None
            if handle and "MAP_SHARED" in args[3] and "PROT_WRITE" in args[2] and call.error is None and (handle.node or handle.outside):
                raise CantModel("the program writes to a file through shared memory (mmap)")
            return False
        if name in ("chdir", "fchdir"):
            if call.error is None:
                where = os.fsdecode(text_of(args[0])) if name == "chdir" else fds[number_of(args[0])].path
                self.cwd = os.path.normpath(os.path.join(self.cwd, where))
            return False
        if name in HARMLESS or name.startswith(("get", "sched_get", "clock_get")):
            if name == "ioctl" and call.error is None and args[1].startswith(("FI", "FS", "BTRFS", "EXT4")) and args[1] != "FIOCLEX":
                raise CantModel(f"ioctl {args[1]}")
            return False
        if name in ("socket", "connect", "bind", "sendto", "recvfrom", "sendmsg", "recvmsg", "socketpair", "shutdown"):
            return False
        raise CantModel(f"the system call {name}")

    @staticmethod
    def _node(found, path):
        if found is None:
            raise CantModel(f"a change to a file outside the folder: {path}")
        return found[2]

    def _sync_all(self):
        seen = set()

        def visit(node):
            if id(node) in seen:
                return
            seen.add(id(node))
            below = []
            if node.kind == "folder":
                below = [*node.base.values(), *node.now.values()]
                below += [n for c in node.changes for n in c.sets.values() if n is not None]
            node.sync()
            for n in below:
                visit(n)

        visit(self.root)

    def _open(self, call, fds):
        name, args = call.name, call.args
        if name == "openat2":
            flags = re.search(r"flags=([\w|]+)", args[2])[1]
        else:
            flags = {"open": args[1:2], "openat": args[2:3], "creat": ["O_WRONLY|O_CREAT|O_TRUNC"]}[name][0]
        flags = set(flags.split("|"))
        relative = name in ("openat", "openat2")
        raw = text_of(args[1] if relative else args[0])
        found = self._path(args, fds) if relative else self._find(raw)
        temporary = "O_TMPFILE" in flags
        makes = "O_CREAT" in flags or temporary
        if call.error is not None:
            return found is not None and makes
        path = os.fsdecode(raw)
        if not path.startswith("/"):
            path = os.path.join(fds[number_of(args[0])].path if relative and args[0] != "AT_FDCWD" else self.cwd, path)
        path = os.path.normpath(path)
        if found is None:
            if flags & {"O_WRONLY", "O_RDWR"} or makes:
                if not path.startswith(("/dev/", "/proc/")):
                    self.outside.append(path)
            fds[call.result] = Handle(None, flags, path, path)
            return False
        folder, last, node = found
        changed = False
        if temporary:
            node = File()
        elif node is None:
            if not makes:
                raise CantModel(f"{path} was opened but isn't in the model")
            node = File()
            folder.change({last: node}, f"create {last}")
            changed = True
        elif node.kind == "file" and node.target is not None:
            raise CantModel(f"{path} was opened through a link")
        elif "O_TRUNC" in flags and node.kind == "file":
            node.cut(0)
            changed = True
        fds[call.result] = Handle(node, flags, None, path)
        return changed

    def _write(self, call, fds):
        name, args = call.name, call.args
        handle = fds.get(number_of(args[0]))
        if handle is None or handle.node is None:
            return False
        if call.error is not None:
            return True
        if name in ("write", "pwrite64"):
            data = text_of(args[1])
        else:
            data = b"".join(text_of(found) for found in re.findall(r'iov_base=("[^"]*"(?:\.\.\.)?)', args[1]))
            if args[1].rstrip("]").endswith("..."):
                raise CantModel("a list that strace cut short")
        data = data[: call.result]
        if len(data) != call.result:
            raise CantModel("a write whose bytes strace didn't show")
        safe = bool(handle.flags & SYNCED) or (name == "pwritev2" and "SYNC" in args[4])
        if name.startswith("p") and args[3] != "-1":
            at = number_of(args[3])
        else:
            at = len(handle.node.now) if "O_APPEND" in handle.flags else handle.at
            handle.at = at + len(data)
        handle.node.write(at, data, safe)
        return True

    def _copy(self, call, fds):
        args, sending = call.args, call.name == "sendfile"
        to = fds[number_of(args[0] if sending else args[2])]
        source = fds[number_of(args[1] if sending else args[0])]
        if to.node is None:
            return False
        if call.error is not None or call.result == 0:
            return True
        from_at = args[2] if sending else args[1]
        to_at = "NULL" if sending else args[3]
        if from_at == "NULL":
            start = source.at
            source.at += call.result
        else:
            # For both calls strace may show the position before and after, as [0] => [10].
            start = number_of(re.search(r"\d+", from_at)[0])
        if source.node is not None:
            data = source.node.now[start : start + call.result]
        else:
            with open(source.outside, "rb") as f:
                f.seek(start)
                data = f.read(call.result)
        if to_at == "NULL":
            at = len(to.node.now) if "O_APPEND" in to.flags else to.at
            to.at = at + len(data)
        else:
            at = number_of(re.search(r"\d+", to_at)[0])
        to.node.write(at, data, bool(to.flags & SYNCED))
        return True

    def _move(self, call, fds):
        name, args = call.name, call.args
        links = name.startswith("link")
        if name.endswith(("at", "at2")):
            flags = args[4] if len(args) > 4 else "0"
            source = None
            if links:
                node = self._node_of_handle(args, flags, fds)
                source = (None, "", node) if node else None
            source = source or self._path(args[:2], fds)
            target = self._path(args[2:4], fds)
        else:
            flags = "0"
            source, target = self._find(text_of(args[0])), self._find(text_of(args[1]))
        if call.error is not None:
            return source is not None or target is not None
        if source is None and target is None:
            self.outside.append(name)
            return False
        if source is None or target is None:
            raise CantModel(f"{name} between the folder and somewhere else")
        folder, last, node = source
        to, new, old = target
        if node is None:
            raise CantModel(f"{name} of {last}, which isn't in the model")
        if links:
            to.change({new: node}, f"link {new}")
            return True
        if "RENAME_WHITEOUT" in flags:
            raise CantModel("RENAME_WHITEOUT")
        text = f"rename {last} to {new}"
        if "RENAME_EXCHANGE" in flags:
            if folder is to:
                folder.change({last: old, new: node}, text)
                return True
            # Each half brings the other, or a file would have no name at all.
            one = folder.change({last: old}, text)
            one.brings = to.change({new: node}, text, one)
            return True
        if node is old:
            return True  # Two names of one file: rename does nothing.
        if folder is to:
            folder.change({last: None, new: node}, text)
            return True
        arrives = to.change({new: node}, text)
        folder.change({last: None}, f"{text}: old name gone", arrives)
        return True

    @staticmethod
    def _node_of_handle(args, flags, fds):
        """The file for the two ways to name a file that was opened with O_TMPFILE."""
        path = os.fsdecode(text_of(args[1]))
        if path == "" and "AT_EMPTY_PATH" in flags:
            return fds[number_of(args[0])].node
        found = re.fullmatch(r"/(?:proc/self|dev)/fd/(\d+)", path)
        if found and "AT_SYMLINK_FOLLOW" in flags:
            return fds[int(found[1])].node
        return None


KNOWN_FCNTL = {"F_GETFD", "F_SETFD", "F_GETFL", "F_SETFL", "F_SETLK", "F_SETLKW", "F_GETLK", "F_UNLCK", "F_OFD_SETLK", "F_OFD_SETLKW", "F_OFD_GETLK", "F_SETLEASE", "F_GETLEASE"}


def snapshot(world):
    return copy.deepcopy(world)


def dice_for(*what):
    return random.Random(repr(what))
