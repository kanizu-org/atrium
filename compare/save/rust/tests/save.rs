use platelet_save::{NewFile, SaveError, open_set, replace_set};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::PathBuf;

// These tests need no power cut. `judge.py` does those.

/// A folder of its own for each test, gone at the end.
struct Place(PathBuf);

impl Place {
    fn new(test: &str) -> Self {
        let path = std::env::temp_dir().join(format!("platelet-save-{}-{test}", std::process::id()));
        fs::create_dir_all(&path).unwrap();
        Place(path)
    }

    fn contents(&self) -> BTreeMap<String, String> {
        let read = |entry: fs::DirEntry| {
            let text = if entry.path().is_dir() { "(folder)".into() } else { fs::read_to_string(entry.path()).unwrap() };
            (entry.file_name().into_string().unwrap(), text)
        };
        fs::read_dir(&self.0).unwrap().map(|entry| read(entry.unwrap())).collect()
    }

    fn holds(&self, want: &[(&str, &str)]) -> bool {
        self.contents() == want.iter().map(|(name, text)| (name.to_string(), text.to_string())).collect()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn new_file<'a>(name: &'a str, text: &'a str) -> NewFile<'a> {
    NewFile { name, bytes: text.as_bytes() }
}

#[test]
fn puts_files_in_place_and_takes_others_out() {
    let place = Place::new("replace");
    let set = place.0.join("set");
    replace_set(&set, &[new_file("a", "1"), new_file("b", "2")], &[]).unwrap();
    fs::write(set.join("other"), "x").unwrap();
    replace_set(&set, &[new_file("b", "3"), new_file("c", "")], &["a", "not there"]).unwrap();
    assert!(Place(set.clone()).holds(&[("b", "3"), ("c", ""), ("other", "x")]));
    assert!(!open_set(&place.0.join("nowhere")).unwrap());
    assert!(!place.0.join("nowhere").exists());
}

#[test]
fn refuses_bad_names_repeated_names_and_folders_in_the_way() {
    let place = Place::new("names");
    fs::create_dir(place.0.join("folder")).unwrap();
    for name in ["", ".", "..", "a/b", "a\\b", "a\nb", &"n".repeat(256)] {
        assert!(matches!(replace_set(&place.0, &[new_file(name, "1")], &[]), Err(SaveError::InvalidName(_))));
        assert!(matches!(replace_set(&place.0, &[], &[name]), Err(SaveError::InvalidName(_))));
    }
    let twice = replace_set(&place.0, &[new_file("a", "1"), new_file("A", "2")], &[]);
    assert!(matches!(twice, Err(SaveError::DuplicateName(_))));
    let both = replace_set(&place.0, &[new_file("a", "1")], &["a"]);
    assert!(matches!(both, Err(SaveError::DuplicateName(_))));
    let into = replace_set(&place.0, &[new_file("a", "1"), new_file("folder", "2")], &[]);
    assert!(matches!(into, Err(SaveError::NotAFile(_))));
    let away = replace_set(&place.0, &[new_file("a", "1")], &["folder"]);
    assert!(matches!(away, Err(SaveError::NotAFile(_))));
    assert!(place.holds(&[("folder", "(folder)")]));
}

#[test]
fn leaves_other_peoples_files_alone() {
    let place = Place::new("others");
    fs::write(place.0.join(".save-0"), "mine").unwrap();
    fs::create_dir(place.0.join(".save-1")).unwrap();
    fs::write(place.0.join(".save-1/mark"), "mine too").unwrap();
    replace_set(&place.0, &[new_file("a", "1"), new_file(".save-2", "2")], &[]).unwrap();
    assert!(!open_set(&place.0).unwrap());
    assert!(place.holds(&[(".save-0", "mine"), (".save-1", "(folder)"), (".save-2", "2"), ("a", "1")]));
    assert_eq!(fs::read_to_string(place.0.join(".save-1/mark")).unwrap(), "mine too");
}

#[test]
fn finishes_or_takes_back_what_was_cut_short() {
    let place = Place::new("open");
    let work = place.0.join(".save-0");
    let start = |list: &[u8]| {
        fs::create_dir(&work).unwrap();
        fs::write(work.join("mark"), "atrium save 1\n").unwrap();
        fs::write(work.join("0"), "new").unwrap();
        fs::write(work.join("list"), list).unwrap();
        fs::write(place.0.join("a"), "old").unwrap();
        fs::write(place.0.join("b"), "old").unwrap();
        assert!(open_set(&place.0).unwrap());
        assert!(!open_set(&place.0).unwrap());
    };
    start(b"+a\n-b\n=0000000000000000\n");
    assert!(place.holds(&[("a", "old"), ("b", "old")]));
    start(b"");
    assert!(place.holds(&[("a", "old"), ("b", "old")]));
    start(b"+a\n-b\n=078bad9493ba6f68\n");
    assert!(place.holds(&[("a", "new")]));
}

#[test]
fn refuses_a_second_one_at_the_same_time() {
    let place = Place::new("busy");
    let handle = File::open(&place.0).unwrap();
    handle.try_lock().unwrap();
    assert!(matches!(open_set(&place.0), Err(SaveError::Busy)));
    assert!(matches!(replace_set(&place.0, &[new_file("a", "1")], &[]), Err(SaveError::Busy)));
    drop(handle);
    replace_set(&place.0, &[new_file("a", "1")], &[]).unwrap();
}
