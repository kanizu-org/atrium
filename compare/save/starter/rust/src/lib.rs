//! Replaces a group of files that belong together so that a power cut leaves all of the old ones
//! or all of the new ones. See SPEC.md.

use std::io;
use std::path::Path;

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

/// Puts `files` into `folder` and takes the files named in `remove` out of it, all or nothing.
pub fn replace_set(_folder: &Path, _files: &[NewFile<'_>], _remove: &[&str]) -> Result<(), SaveError> {
    // Not written yet.
    Err(SaveError::Busy)
}

/// Puts `folder` right after a crash, a power cut or an error. Says whether it changed anything.
pub fn open_set(_folder: &Path) -> Result<bool, SaveError> {
    // Not written yet.
    Err(SaveError::Busy)
}
