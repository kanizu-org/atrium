#!/usr/bin/env python3
"""Checks `disk.py` itself:  python3 compare/save/test_disk.py

A small program makes every kind of call that `disk.py` models, under strace. Afterwards the model
has to agree with the real folder. Then a few short programs, whose possible states after a power
cut are written out by hand.
"""
import ctypes
import os
import subprocess
import sys
import tempfile
import threading
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parent))
from disk import CantModel, World, dice_for, key_of, read_back  # noqa: E402

AT_FDCWD, RENAME_NOREPLACE, RENAME_EXCHANGE = -100, 1, 2


def every_call(libc):
    """Runs in a folder that holds `old`, 10 bytes."""

    def renameat2(a, b, flags):
        assert libc.renameat2(AT_FDCWD, a, AT_FDCWD, b, flags) == 0, os.strerror(ctypes.get_errno())

    a = os.open("a", os.O_RDWR | os.O_CREAT, 0o644)
    os.write(a, b"0123456789")
    os.pwrite(a, b"AB", 2)
    os.pwrite(a, b"far", 20)
    os.writev(a, [b"one", b"two", b""])
    os.pwritev(a, [b"x", b"y"], 5)
    os.lseek(a, -3, os.SEEK_END)
    os.write(a, b"end!")
    os.ftruncate(a, 22)
    os.posix_fallocate(a, 10, 30)
    double = os.dup(a)
    os.write(double, b"after dup")
    os.close(a)
    os.fsync(double)
    b = os.open("b", os.O_WRONLY | os.O_CREAT | os.O_APPEND | os.O_SYNC, 0o644)
    os.write(b, b"appended")
    os.write(b, b", twice")
    old = os.open("old", os.O_RDONLY)
    os.lseek(old, 4, os.SEEK_SET)
    c = os.open("c", os.O_RDWR | os.O_CREAT | os.O_EXCL, 0o644)
    os.copy_file_range(old, c, 3)
    os.copy_file_range(old, c, 2, 1, 8)
    os.sendfile(c, old, 0, 5)
    os.sendfile(c, old, None, 2)
    os.fdatasync(c)
    os.mkdir("sub")
    os.rename("b", "sub/b")
    os.rename("sub/b", "sub/bb")
    os.link("c", "sub/c2")
    os.link("sub/c2", "sub/c3")
    os.rename("sub/c2", "sub/c3")  # two names of one file, so nothing happens
    renameat2(b"a", b"new", RENAME_NOREPLACE)
    renameat2(b"new", b"c", RENAME_EXCHANGE)
    renameat2(b"c", b"sub/c3", RENAME_EXCHANGE)
    os.symlink("c", "link")
    os.truncate("c", 3)
    os.mkdir("gone")
    os.rename("gone", "gone2")
    os.rmdir("gone2")
    os.open("d", os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o644)
    folder = os.open("sub", os.O_RDONLY)
    os.fsync(folder)
    e = os.open("e", os.O_WRONLY | os.O_CREAT, 0o644, dir_fd=folder)
    os.write(e, b"in sub")
    os.rename("e", "../e", src_dir_fd=folder, dst_dir_fd=folder)
    os.unlink("bb", dir_fd=folder)
    unnamed = os.open(".", os.O_TMPFILE | os.O_WRONLY, 0o644)
    os.write(unnamed, b"no name yet")
    follow = 0x400  # AT_SYMLINK_FOLLOW, which os.link leaves out
    assert libc.linkat(AT_FDCWD, f"/proc/self/fd/{unnamed}".encode(), AT_FDCWD, b"named", follow) == 0, os.strerror(ctypes.get_errno())
    os.chdir("sub")
    Path("here").write_bytes(b"from sub")
    os.chdir("..")
    threads = [threading.Thread(target=lambda n=n: Path(f"thread{n}").write_bytes(b"t" * n)) for n in range(4)]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    os.sync()
    Path("last").write_bytes(b"last")


def write(name, data, sync=False):
    fd = os.open(name, os.O_WRONLY | os.O_CREAT | os.O_TRUNC)
    os.write(fd, data)
    if sync:
        os.fsync(fd)
    os.close(fd)


def sync(name):
    fd = os.open(name, os.O_RDONLY)
    os.fsync(fd)
    os.close(fd)


def mapped():
    import mmap

    fd = os.open("old", os.O_RDWR)
    mmap.mmap(fd, 10)[0:2] = b"no"


def unsynced_replace():
    write("t", b"new.")
    os.rename("t", "old")


def synced_name():
    write("t", b"new.", True)
    sync(".")
    os.rename("t", "old")
    os.mkdir("x")


def two_folders():
    os.mkdir("x")
    sync(".")
    write("x/t", b"new.", True)
    sync("x")
    os.rename("x/t", "old")
    sync(".")


def exchange():
    os.mkdir("x")
    sync(".")
    write("x/t", b"new.", True)
    sync("x")
    ctypes.CDLL(None).renameat2(AT_FDCWD, b"x/t", AT_FDCWD, b"old", RENAME_EXCHANGE)


def failed_sync():
    write("t", b"new.", True)
    sync("t")
    sync(".")


OLD = b"0123456789"
PARTS = [b"", b"new.", b"\0\0\0\0", b"ne", b"ne\0\0", b"\0\0w."]
# (program, what strace makes fail, the trees that a power cut may leave at the end)
SHORT = [
    # The create and the rename are lost or kept on their own, and the contents in part.
    (unsynced_replace, None, [{"old": OLD}, *[{"old": p} for p in PARTS], *[{"old": OLD, "t": p} for p in PARTS]]),
    (synced_name, None, [{"old": OLD, "t": b"new."}, {"old": b"new."}, {"old": OLD, "t": b"new.", "x": {}}, {"old": b"new.", "x": {}}]),
    # The folder it went to is synced, so the new name is safe. The old name may come back.
    (two_folders, None, [{"old": b"new.", "x": {}}, {"old": b"new.", "x": {"t": b"new."}}]),
    # Both files change places, or neither.
    (exchange, None, [{"old": OLD, "x": {"t": b"new."}}, {"old": b"new.", "x": {"t": OLD}}]),
    # The first sync fails. The second one succeeds, but the contents may be lost all the same.
    (failed_sync, "fsync:error=EIO:when=1", [{"old": OLD, "t": p} for p in PARTS]),
]


def replayed(name, inject=None):
    with tempfile.TemporaryDirectory(prefix="save-test-", dir="/tmp") as home:
        folder = Path(home) / "folder"
        folder.mkdir()
        (folder / "old").write_bytes(OLD)
        log = Path(home) / "trace"
        more = ["-e", f"inject={inject}"] if inject else []
        subprocess.run(["strace", "-f", "-v", "-xx", "-s", "100000", "-a", "1", "-e", "signal=none", *more, "-o", log, sys.executable, "-B", __file__, "run", name], cwd=folder, check=not inject)
        world = World({"old": OLD})
        changes = sum(1 for _ in world.replay(log.read_text(), folder, folder))
        assert world.tree() == read_back(folder), f"{name}: the model has {world.tree()}, the disk {read_back(folder)}"
        assert not world.outside, world.outside
        return world, changes


def main():
    world, changes = replayed("every_call")
    assert changes > 40, changes
    after_sync = {key_of(tree) for tree, _ in world.crashes(dice_for(1), 10_000)}
    assert len(after_sync) == 1 + 6, "everything but the last file was synced"
    for program, inject, want in SHORT:
        world, _ = replayed(program.__name__, inject)
        got = {key_of(tree) for tree, _ in world.crashes(dice_for(1), 10_000)}
        want = {key_of(tree) for tree in want}
        assert got == want, f"{program.__name__}: too many {got - want}, too few {want - got}"
    try:
        replayed("mapped")
        raise AssertionError("writing through shared memory should have been refused")
    except CantModel as error:
        assert "mmap" in str(error)
    print("ok")


if __name__ == "__main__":
    if sys.argv[1:2] == ["run"]:
        if sys.argv[2] == "every_call":
            every_call(ctypes.CDLL(None, use_errno=True))
        else:
            try:
                globals()[sys.argv[2]]()
            except OSError:
                if sys.argv[2] == "failed_sync":
                    sync("t")
                    sync(".")
                else:
                    raise
    else:
        main()
