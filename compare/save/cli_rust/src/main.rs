//! The program that `judge.py` runs. Its twin is in `../cli_blood`.
//!
//!     save replace FOLDER [STAGED | --as NAME STAGED]... [--remove NAME]...
//!     save open FOLDER
//!
//! STAGED is a file with the new contents. Its name is the name in the set, unless `--as` gives
//! another. Prints one line: `ok`, `changed`, `unchanged`, or `error`, its kind and what it says. The
//! exit status says the same, because a full disk may take the line along: 0, 10 for `changed`, and
//! 11 to 15 for the errors in the order of `SaveError`.
use platelet_save::{NewFile, SaveError, open_set, replace_set};
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let outcome = match args.first().map(String::as_str) {
        Some("replace") if args.len() > 1 => replace(&args[1], &args[2..]),
        Some("open") if args.len() == 2 => {
            open_set(Path::new(&args[1])).map(|changed| if changed { "changed" } else { "unchanged" })
        }
        _ => {
            let _ = writeln!(std::io::stdout(), "usage");
            return ExitCode::from(2);
        }
    };
    let (line, status) = match outcome {
        Ok("changed") => ("changed".to_string(), 10),
        Ok(word) => (word.to_string(), 0),
        Err(error) => {
            let (kind, status) = match error {
                SaveError::InvalidName(_) => ("InvalidName", 11),
                SaveError::DuplicateName(_) => ("DuplicateName", 12),
                SaveError::NotAFile(_) => ("NotAFile", 13),
                SaveError::Busy => ("Busy", 14),
                SaveError::Io(_) => ("Io", 15),
            };
            (format!("error {kind} {error}"), status)
        }
    };
    let _ = writeln!(std::io::stdout(), "{line}");
    ExitCode::from(status)
}

fn replace(folder: &str, args: &[String]) -> Result<&'static str, SaveError> {
    let (mut names, mut contents, mut remove) = (Vec::new(), Vec::new(), Vec::new());
    let mut at = 0;
    while at < args.len() {
        if args[at] == "--remove" {
            remove.push(args[at + 1].as_str());
            at += 2;
            continue;
        }
        let path = if args[at] == "--as" { &args[at + 2] } else { &args[at] };
        let name = if args[at] == "--as" { args[at + 1].as_str() } else { path.rsplit('/').next().unwrap_or(path) };
        names.push(name);
        contents.push(std::fs::read(path).expect("a staged file can't be read"));
        at += if args[at] == "--as" { 3 } else { 1 };
    }
    let files: Vec<NewFile> = names.iter().zip(&contents).map(|(name, bytes)| NewFile { name, bytes }).collect();
    replace_set(Path::new(folder), &files, &remove).map(|()| "ok")
}
