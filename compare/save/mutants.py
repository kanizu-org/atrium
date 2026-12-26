"""Known-bad versions: the same mistake in the Blood and the plain Rust version.

Each entry is (what is wrong, Blood changes, Rust changes), and the changes are pairs of text
before and after. `judge.py variants` checks that the judge finds a fault in each of them.
"""

BLOOD = "packages/platelet/save.blood"
RUST = "compare/save/rust/src/lib.rs"

MUTANTS = [
    (
        "the new files aren't synced",
        [('        write_synced(std.path.join(work, "$i"), files[i].bytes)?\n', '        std.sys.Fs.write_atomic(std.path.join(work, "$i"), files[i].bytes)?\n')],
        [("        write_synced(&work.join(index.to_string()), file.bytes)?;\n", "        fs::write(work.join(index.to_string()), file.bytes)?;\n")],
    ),
    (
        "the names of the new files aren't synced before the list is written",
        [("    // The list may only be there when all files it speaks of are.\n    sync_folder(work)?\n", "")],
        [("    // The list may only be there when all files it speaks of are.\n    sync_folder(work)?;\n", "")],
    ),
    (
        "the folder isn't synced after the work folder was made in it",
        [("    sync_folder(work)?\n    sync_folder(folder)?\n    for i", "    sync_folder(work)?\n    for i")],
        [("    sync_folder(work)?;\n    sync_folder(folder)?;\n    for (index", "    sync_folder(work)?;\n    for (index")],
    ),
    (
        "the list isn't synced",
        [("    write_synced(std.path.join(work, DRAFT), list_text(moves))?\n", "    std.sys.Fs.write_atomic(std.path.join(work, DRAFT), list_text(moves))?\n")],
        [("    write_synced(&work.join(DRAFT), list_text(files, gone).as_bytes())?;\n", "    fs::write(work.join(DRAFT), list_text(files, gone))?;\n")],
    ),
    (
        "files are moved before the name of the list is synced",
        [("std.path.join(work, LIST))?\n    sync_folder(work)?\n}", "std.path.join(work, LIST))?\n}")],
        [("work.join(LIST))?;\n    sync_folder(work)\n}", "work.join(LIST))\n}")],
    ),
    (
        "the list is removed before the moves are synced",
        [("    sync_folder(folder)?\n    clear(folder, work)?\n}", "    clear(folder, work)?\n}")],
        [("    sync_folder(folder)?;\n    clear(folder, work)\n}", "    clear(folder, work)\n}")],
    ),
    (
        "the folder isn't synced after the work folder was removed",
        [("    std.sys.Fs.remove(work)?\n    sync_folder(folder)?\n", "    std.sys.Fs.remove(work)?\n"), ("    sync_folder(folder)?\n    found\n", "    found\n")],
        [("    fs::remove_dir(work)?;\n    sync_folder(folder)\n", "    fs::remove_dir(work)\n"), ("    sync_folder(folder)?;\n    Ok(!found.is_empty())", "    Ok(!found.is_empty())")],
    ),
    (
        "the parent isn't synced after the folder was made in it",
        [('sync_folder(std.path.join(folder, ".."))?; ', "")],
        [('    sync_folder(&folder.join(".."))?;\n', "")],
    ),
    (
        "the list has its name before it is synced",
        [("    write_synced(std.path.join(work, DRAFT), list_text(moves))?\n    std.sys.Fs.rename(std.path.join(work, DRAFT), std.path.join(work, LIST))?\n", "    write_synced(std.path.join(work, LIST), list_text(moves))?\n")],
        [("    write_synced(&work.join(DRAFT), list_text(files, gone).as_bytes())?;\n    fs::rename(work.join(DRAFT), work.join(LIST))?;\n", "    write_synced(&work.join(LIST), list_text(files, gone).as_bytes())?;\n")],
    ),
    (
        "putting right can't be repeated",
        [('let _ = unless_missing(try std.sys.Fs.rename(std.path.join(work, "$i"), std.path.join(folder, moves.put[i])))?', 'std.sys.Fs.rename(std.path.join(work, "$i"), std.path.join(folder, moves.put[i]))?')],
        [("        ignore_missing(fs::rename(work.join(index.to_string()), folder.join(name)))?;\n", "        fs::rename(work.join(index.to_string()), folder.join(name))?;\n")],
    ),
    (
        "old files are removed first",
        [("    // The list may only be there", "    for name in moves.gone {\n        std.sys.Fs.remove(std.path.join(folder, name))?\n    }\n    // The list may only be there")],
        [("    // The list may only be there", "    for name in gone {\n        fs::remove_file(folder.join(name))?;\n    }\n    // The list may only be there")],
    ),
    (
        "someone else's folder is taken for its own by its name",
        [(" || !is_ours(work)? {", " {")],
        [(" && is_ours(&entry.path())? {", " {")],
    ),
    (
        "a name that someone else uses is used anyway",
        [("        if !taken && make_folder(work)? {", "        let _ = make_folder(work)?\n        if !taken {")],
        [("            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}\n            Err(error) => return Err(error),", "            Err(error) if error.kind() == ErrorKind::AlreadyExists => return Ok(work),\n            Err(error) => return Err(error),")],
    ),
    (
        "an error of a sync is hidden",
        [("    std.sys.Fs.write_all(file, bytes)?\n    std.sys.Fs.sync(file, .Stable)?\n", "    std.sys.Fs.write_all(file, bytes)?\n    std.sys.Fs.sync(file, .Stable) ?? ()\n")],
        [("    file.write_all(bytes)?;\n    file.sync_all()\n", "    file.write_all(bytes)?;\n    let _ = file.sync_all();\n    Ok(())\n")],
    ),
    (
        "a sync that failed is tried again",
        [("    std.sys.Fs.write_all(file, bytes)?\n    std.sys.Fs.sync(file, .Stable)?\n", "    std.sys.Fs.write_all(file, bytes)?\n    try { std.sys.Fs.sync(file, .Stable)? } catch { std.sys.IoError { .. } => std.sys.Fs.sync(file, .Stable)? }\n")],
        [("    file.write_all(bytes)?;\n    file.sync_all()\n", "    file.write_all(bytes)?;\n    file.sync_all().or_else(|_| file.sync_all())\n")],
    ),
    (
        "an error leaves the work folder",
        [("                clear(folder, work) ?? ()\n", "")],
        [("        let _ = clear(folder, &work);\n", "")],
    ),
    (
        "the list goes together with the files it speaks of",
        [("    let _ = unless_missing(try std.sys.Fs.remove(std.path.join(work, LIST)))?\n    sync_folder(work)?\n    for", "    for")],
        [("    ignore_missing(fs::remove_file(work.join(LIST)))?;\n    sync_folder(work)?;\n    for", "    for")],
    ),
    (
        "what a killed run left is trusted to be on disk",
        [("                sync_folder(work)?\n                finish(", "                finish(")],
        [("                sync_folder(work)?;\n                let gone", "                let gone")],
    ),
    (
        "the mark that tells its own folder isn't synced",
        [("    write_synced(std.path.join(work, MARK), MARK_TEXT)?\n", "    std.sys.Fs.write_atomic(std.path.join(work, MARK), MARK_TEXT)?\n")],
        [("    write_synced(&work.join(MARK), MARK_TEXT)?;\n", "    fs::write(work.join(MARK), MARK_TEXT)?;\n")],
    ),
    (
        "files are copied into place without a sync",
        [('let _ = unless_missing(try std.sys.Fs.rename(std.path.join(work, "$i"), std.path.join(folder, moves.put[i])))?', 'let _ = try { std.sys.Fs.copy_file_with(std.path.join(work, "$i"), std.path.join(folder, moves.put[i]), .{})? } catch { std.sys.IoError { kind: .NotFound, .. } => 0u64, e => fail e }')],
        [("fs::rename(work.join(index.to_string()), folder.join(name))", "fs::copy(work.join(index.to_string()), folder.join(name)).map(|_| ())")],
    ),
    (
        "two can work at once",
        [("        std.sys.Fs.lock(handle, .ExclusiveNonBlocking)?\n", "")],
        [("handle.try_lock()", "handle.try_lock_shared()")],
    ),
    (
        "the lock is a file that is deleted at the end",
        [
            ("    let handle = hold(folder, true)?\n    defer std.sys.Fs.close_quiet(move handle)\n", '    let handle = hold(folder, true)?\n    defer std.sys.Fs.close_quiet(move handle)\n    defer std.sys.Fs.remove(std.path.join(folder, ".save-lock")) ?? ()\n'),
            ("    let handle = hold(folder, false)?\n    defer std.sys.Fs.close_quiet(move handle)\n", '    let handle = hold(folder, false)?\n    defer std.sys.Fs.close_quiet(move handle)\n    defer std.sys.Fs.remove(std.path.join(folder, ".save-lock")) ?? ()\n'),
            ("        let handle = std.sys.Fs.open(folder, .Read)?\n", '        let handle = std.sys.Fs.open(std.path.join(folder, ".save-lock"), .ReadWriteCreate)?\n'),
        ],
        [
            ("    let handle = File::open(folder)?;\n    match", '    let handle = OpenOptions::new().write(true).create(true).truncate(false).open(folder.join(".save-lock"))?;\n    match'),
            ("    let _lock = lock(folder)?;\n    sync_folder", '    let _lock = lock(folder)?;\n    let _gone = Gone(folder.join(".save-lock"));\n    sync_folder'),
            ("    let _lock = lock(folder)?;\n    Ok(recover", '    let _lock = lock(folder)?;\n    let _gone = Gone(folder.join(".save-lock"));\n    Ok(recover'),
            ("/// The work folder is", "struct Gone(PathBuf);\nimpl Drop for Gone {\n    fn drop(&mut self) {\n        let _ = fs::remove_file(&self.0);\n    }\n}\n\n/// The work folder is"),
        ],
    ),
    (
        "a folder in the way is only noticed when it is too late",
        [("    if !(kind is .File) {\n        fail .NotAFile(name.clone())\n    }\n", "")],
        [("        Ok(_) => Err(SaveError::NotAFile(name.to_string())),\n", "        Ok(_) => Ok(true),\n")],
    ),
]


def plant(source, language, index):
    """`source` with mistake `index` in it."""
    entry = MUTANTS[index]
    for before, after in entry[1] if language == "blood" else entry[2]:
        assert source.count(before) == 1, (entry[0], language, source.count(before), before)
        source = source.replace(before, after)
    return source
