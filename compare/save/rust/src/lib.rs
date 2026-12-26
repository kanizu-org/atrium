//! Replaces a group of files that belong together so that a power cut leaves all of the old ones
//! or all of the new ones. See SPEC.md for the job and README.md for how this version does it.

use std::collections::HashSet;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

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

/// The work folder is `.save-0`, or a higher number if that name is taken.
const WORK: &str = ".save-";
/// The first file in the work folder. Its contents tell it from someone else's folder.
const MARK: &str = "mark";
const MARK_TEXT: &[u8] = b"atrium save 1\n";
/// The names to put in place and to remove. Once it is safely on disk, the new set counts.
const LIST: &str = "list";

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

    let mut gone = Vec::new();
    for file in files {
        is_there(folder, file.name)?;
    }
    for name in remove {
        if is_there(folder, name)? {
            gone.push(*name);
        }
    }
    if files.is_empty() && gone.is_empty() {
        return Ok(());
    }

    let work = make_work_folder(folder, files)?;
    if let Err(error) = stage(folder, &work, files, &gone) {
        // The error that is worth telling is the first one. `open_set` does what this can't.
        let _ = clear(folder, &work);
        return Err(error.into());
    }
    finish(folder, &work, files.iter().map(|file| file.name), &gone)?;
    Ok(())
}

/// Puts `folder` right after a crash, a power cut or an error. Says whether it changed anything.
pub fn open_set(folder: &Path) -> Result<bool, SaveError> {
    match fs::metadata(folder) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        _ => {}
    }
    let _lock = lock(folder)?;
    Ok(recover(folder)?)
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

/// Makes the work folder, under a name that neither the folder nor the new set uses.
fn make_work_folder(folder: &Path, files: &[NewFile<'_>]) -> io::Result<PathBuf> {
    let mut number = 0u64;
    loop {
        let name = format!("{WORK}{number}");
        number += 1;
        if files.iter().any(|file| file.name.eq_ignore_ascii_case(&name)) {
            continue;
        }
        let work = folder.join(name);
        match fs::create_dir(&work) {
            Ok(()) => return Ok(work),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
}

/// Writes everything to the work folder. When this returns, the new set counts.
fn stage(folder: &Path, work: &Path, files: &[NewFile<'_>], gone: &[&str]) -> io::Result<()> {
    write_synced(&work.join(MARK), MARK_TEXT)?;
    sync_folder(work)?;
    sync_folder(folder)?;
    for (index, file) in files.iter().enumerate() {
        write_synced(&work.join(index.to_string()), file.bytes)?;
    }
    // The list may only be there when all files it speaks of are.
    sync_folder(work)?;
    write_synced(&work.join(LIST), list_text(files, gone).as_bytes())?;
    sync_folder(work)
}

/// Moves the files into place. All of it may have been done before, or part of it.
fn finish<'a>(folder: &Path, work: &Path, put: impl Iterator<Item = &'a str>, gone: &[&str]) -> io::Result<()> {
    for (index, name) in put.enumerate() {
        ignore_missing(fs::rename(work.join(index.to_string()), folder.join(name)))?;
    }
    for name in gone {
        ignore_missing(fs::remove_file(folder.join(name)))?;
    }
    sync_folder(folder)?;
    clear(folder, work)
}

/// Removes the work folder. The list goes first, so that it never speaks of files that are gone,
/// and the mark goes last, so that the folder can be recognized until the end.
fn clear(folder: &Path, work: &Path) -> io::Result<()> {
    ignore_missing(fs::remove_file(work.join(LIST)))?;
    sync_folder(work)?;
    for entry in fs::read_dir(work)? {
        let entry = entry?;
        if entry.file_name() != MARK {
            fs::remove_file(entry.path())?;
        }
    }
    sync_folder(work)?;
    ignore_missing(fs::remove_file(work.join(MARK)))?;
    fs::remove_dir(work)?;
    sync_folder(folder)
}

/// Finishes or takes back what an earlier run left. Whether there was anything.
fn recover(folder: &Path) -> io::Result<bool> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        let ours = entry.file_name().to_str().is_some_and(is_work_name);
        if ours && entry.file_type()?.is_dir() && is_ours(&entry.path())? {
            found.push(entry.path());
        }
    }
    for work in &found {
        // An earlier run may have been killed before it synced what can be seen here.
        sync_folder(folder)?;
        match read_list(work)? {
            Some((put, gone)) => {
                File::open(work.join(LIST))?.sync_all()?;
                sync_folder(work)?;
                let gone: Vec<&str> = gone.iter().map(String::as_str).collect();
                finish(folder, work, put.iter().map(String::as_str), &gone)?;
            }
            None => clear(folder, work)?,
        }
    }
    sync_folder(folder)?;
    Ok(!found.is_empty())
}

fn is_work_name(name: &str) -> bool {
    name.strip_prefix(WORK).is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
}

/// Whether a folder with the right name is this module's: empty, or with the mark in it.
fn is_ours(work: &Path) -> io::Result<bool> {
    let mut others = false;
    let mut mark = false;
    for entry in fs::read_dir(work)? {
        let entry = entry?;
        if entry.file_name() == MARK && entry.file_type()?.is_file() {
            mark = true;
        } else {
            others = true;
        }
    }
    if !mark {
        return Ok(!others);
    }
    if fs::metadata(work.join(MARK))?.len() > MARK_TEXT.len() as u64 {
        return Ok(false);
    }
    let text = fs::read(work.join(MARK))?;
    // A power cut may have lost some of it, but only before anything else was put beside it.
    let torn = text.iter().zip(MARK_TEXT).all(|(&is, &should)| is == 0 || is == should);
    Ok(text == MARK_TEXT || (torn && !others))
}

/// `+name` for each file to put in place, `-name` for each to remove, then a checksum.
fn list_text(files: &[NewFile<'_>], gone: &[&str]) -> String {
    let mut text = String::new();
    for file in files {
        text.push('+');
        text.push_str(file.name);
        text.push('\n');
    }
    for name in gone {
        text.push('-');
        text.push_str(name);
        text.push('\n');
    }
    let sum = checksum(text.as_bytes());
    text.push_str(&format!("={sum:016x}\n"));
    text
}

/// The names to put in place and to remove, if there is a list and it is whole.
fn read_list(work: &Path) -> io::Result<Option<(Vec<String>, Vec<String>)>> {
    let bytes = match fs::read(work.join(LIST)) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let Some(split) = bytes.len().checked_sub(18) else { return Ok(None) };
    let (body, end) = bytes.split_at(split);
    if end != format!("={:016x}\n", checksum(body)).as_bytes() {
        return Ok(None);
    }
    let Ok(body) = std::str::from_utf8(body) else { return Ok(None) };
    let (mut put, mut gone) = (Vec::new(), Vec::new());
    for line in body.lines() {
        if let Some(name) = line.strip_prefix('+') {
            put.push(name.to_string());
        } else if let Some(name) = line.strip_prefix('-') {
            gone.push(name.to_string());
        }
    }
    Ok(Some((put, gone)))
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
