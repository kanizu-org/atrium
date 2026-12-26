//! Replaces a group of files that belong together so that a power cut leaves all of the old ones
//! or all of the new ones. This is a second way to do the job, without a work folder and with
//! several threads. It is only here to check that `judge.py` doesn't expect one design:
//! `python3 compare/save/judge.py rust compare/save/flat.rs` must find nothing.

use std::collections::HashSet;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A file of the new set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewFile<'a> {
    /// A plain file name, without a path.
    pub name: &'a str,
    pub bytes: &'a [u8],
}

/// Why a set wasn't replaced or put right.
#[derive(Debug)]
pub enum SaveError {
    /// A name that isn't a plain file name.
    InvalidName(String),
    /// A name given twice, also when only upper and lower case differ.
    DuplicateName(String),
    /// Something other than a file, such as a folder or a link, has this name.
    NotAFile(String),
    /// Another `replace_set` or `open_set` is at work in this folder.
    Busy,
    /// The disk is full or failed, or the folder can't be used.
    Io(io::Error),
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveError::InvalidName(name) => write!(f, "not a plain file name: {name:?}"),
            SaveError::DuplicateName(name) => write!(f, "given twice: {name:?}"),
            SaveError::NotAFile(name) => write!(f, "not a file: {name:?}"),
            SaveError::Busy => write!(f, "the folder is being changed by someone else"),
            SaveError::Io(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for SaveError {}

impl From<io::Error> for SaveError {
    fn from(error: io::Error) -> Self {
        SaveError::Io(error)
    }
}

/// Files are staged as `.save-0.0`, `.save-0.1` and so on. The plan, `.save-0.plan`, is on disk
/// before them and names them all. Renaming it to `.save-0.go` makes the new set count.
const OWN: &str = ".save-";
const FIRST_LINE: &[u8] = b"atrium save plan 1\n";

/// Puts `files` into `folder` and takes the files named in `remove` out of it, all or nothing.
pub fn replace_set(folder: &Path, files: &[NewFile<'_>], remove: &[&str]) -> Result<(), SaveError> {
    check_names(files, remove)?;
    match fs::create_dir(folder) {
        Err(error) if error.kind() != ErrorKind::AlreadyExists => return Err(error.into()),
        _ => {}
    }
    let _lock = lock(folder)?;
    sync_folder(&folder.join(".."))?;
    recover(folder)?;
    let mut moves = (Vec::new(), Vec::new());
    for file in files {
        is_there(folder, file.name)?;
        moves.0.push(file.name.to_string());
    }
    for name in remove {
        if is_there(folder, name)? {
            moves.1.push(name.to_string());
        }
    }
    if files.is_empty() && moves.1.is_empty() {
        return Ok(());
    }
    let own = free_prefix(folder, files)?;
    if let Err(error) = stage(folder, &own, files, &moves) {
        let _ = take_back(folder, &own, files.len());
        return Err(error.into());
    }
    fs::rename(own.with_extension("plan"), own.with_extension("go"))?;
    sync_folder(folder)?;
    finish(folder, &own, &moves)?;
    Ok(())
}

/// Puts `folder` right after a crash, a power cut or an error. Says whether it changed anything.
pub fn open_set(folder: &Path) -> Result<bool, SaveError> {
    if !folder.exists() {
        return Ok(false);
    }
    let _lock = lock(folder)?;
    Ok(recover(folder)?)
}

/// `.save-` and a number that starts no name in the folder or in the new set.
fn free_prefix(folder: &Path, files: &[NewFile<'_>]) -> io::Result<PathBuf> {
    let mut names: HashSet<String> = files.iter().map(|file| file.name.to_ascii_lowercase()).collect();
    for entry in fs::read_dir(folder)? {
        names.insert(entry?.file_name().to_string_lossy().to_ascii_lowercase());
    }
    let free = |number: &u64| !names.iter().any(|name| name.starts_with(&format!("{OWN}{number}")));
    let number = (0..).find(free).expect("fewer names than numbers");
    Ok(folder.join(format!("{OWN}{number}")))
}

type Moves = (Vec<String>, Vec<String>);

fn stage(folder: &Path, own: &Path, files: &[NewFile<'_>], moves: &Moves) -> io::Result<()> {
    write_synced(&own.with_extension("plan"), &plan_text(moves))?;
    sync_folder(folder)?;
    let next = AtomicUsize::new(0);
    let work = || {
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(file) = files.get(index) else { return Ok(()) };
            write_synced(&own.with_extension(index.to_string()), file.bytes)?;
        }
    };
    std::thread::scope(|scope| {
        let threads: Vec<_> = (0..files.len().min(3)).map(|_| scope.spawn(work)).collect();
        threads.into_iter().map(|thread| thread.join().expect("no panic")).collect::<io::Result<()>>()
    })?;
    sync_folder(folder)
}

fn finish(folder: &Path, own: &Path, moves: &Moves) -> io::Result<()> {
    for (index, name) in moves.0.iter().enumerate() {
        ignore_missing(fs::rename(own.with_extension(index.to_string()), folder.join(name)))?;
    }
    for name in &moves.1 {
        ignore_missing(fs::remove_file(folder.join(name)))?;
    }
    sync_folder(folder)?;
    fs::remove_file(own.with_extension("go"))?;
    sync_folder(folder)
}

fn take_back(folder: &Path, own: &Path, count: usize) -> io::Result<()> {
    for index in 0..count {
        ignore_missing(fs::remove_file(own.with_extension(index.to_string())))?;
    }
    sync_folder(folder)?;
    ignore_missing(fs::remove_file(own.with_extension("plan")))?;
    sync_folder(folder)
}

fn recover(folder: &Path) -> io::Result<bool> {
    let mut found = false;
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let path = entry.path();
        let is_plan = path.extension().is_some_and(|end| end == "plan");
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let number = name.strip_prefix(OWN).and_then(|rest| rest.strip_suffix(if is_plan { ".plan" } else { ".go" }));
        if !number.is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit())) || !entry.file_type()?.is_file() {
            continue;
        }
        let text = fs::read(&path)?;
        let own = path.with_extension("");
        match read_plan(&text) {
            Some(moves) if is_plan => take_back(folder, &own, moves.0.len())?,
            Some(moves) => {
                File::open(&path)?.sync_all()?;
                sync_folder(folder)?;
                finish(folder, &own, &moves)?;
            }
            // What a power cut left of a plan. No file was staged yet.
            None if is_plan && (text.contains(&0) || text.starts_with(FIRST_LINE) || FIRST_LINE.starts_with(&text)) => {
                take_back(folder, &own, 0)?;
            }
            None => continue,
        }
        found = true;
    }
    sync_folder(folder)?;
    Ok(found)
}

fn plan_text(moves: &Moves) -> Vec<u8> {
    let mut text = FIRST_LINE.to_vec();
    for (sign, names) in [("+", &moves.0), ("-", &moves.1)] {
        for name in names {
            text.extend(format!("{sign}{name}\n").bytes());
        }
    }
    let sum = checksum(&text);
    text.extend(format!("={sum}\n").bytes());
    text
}

fn read_plan(text: &[u8]) -> Option<Moves> {
    let mut moves = (Vec::new(), Vec::new());
    for line in std::str::from_utf8(text).ok()?.lines() {
        match line.split_at_checked(1)? {
            ("+", name) => moves.0.push(name.to_string()),
            ("-", name) => moves.1.push(name.to_string()),
            _ => {}
        }
    }
    (plan_text(&moves) == text).then_some(moves)
}

fn check_names(files: &[NewFile<'_>], remove: &[&str]) -> Result<(), SaveError> {
    let mut seen = HashSet::new();
    for name in files.iter().map(|file| file.name).chain(remove.iter().copied()) {
        let bad = |b: u8| b < b' ' || b == b'/' || b == b'\\';
        if name.is_empty() || name == "." || name == ".." || name.len() > 255 || name.bytes().any(bad) {
            return Err(SaveError::InvalidName(name.to_string()));
        }
        if !seen.insert(name.to_ascii_lowercase()) {
            return Err(SaveError::DuplicateName(name.to_string()));
        }
    }
    Ok(())
}

/// Holds the folder until the file is closed, which also happens when the program is killed.
fn lock(folder: &Path) -> Result<File, SaveError> {
    let handle = File::open(folder)?;
    match handle.try_lock() {
        Ok(()) => Ok(handle),
        Err(TryLockError::WouldBlock) => Err(SaveError::Busy),
        Err(TryLockError::Error(error)) => Err(error.into()),
    }
}

/// Whether a file has this name. Anything else there is an error.
fn is_there(folder: &Path, name: &str) -> Result<bool, SaveError> {
    match fs::symlink_metadata(folder.join(name)) {
        Ok(meta) if meta.is_file() => Ok(true),
        Ok(_) => Err(SaveError::NotAFile(name.to_string())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error.into()),
    }
}

/// FNV-1a. It only has to notice a list that a power cut left incomplete.
fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |sum, &b| (sum ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
}

fn write_synced(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

/// Makes the names in a folder safe. The files themselves need their own sync.
fn sync_folder(folder: &Path) -> io::Result<()> {
    File::open(folder)?.sync_all()
}

/// Whether it worked. That the file isn't there is no error.
fn ignore_missing(result: io::Result<()>) -> io::Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}
