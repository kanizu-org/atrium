use plasma_step::*;

const DOORS_AND_WALLS: &[u8] = br#"ISO-10303-21;HEADER;SCHEMA('X');NAME('n');ENDSEC;DATA;#9=DOOR(#1,#2,#50);#1=POINT(1.,#60);#4=(LINK(1)DOOR(#3));#2=!DOOR(#61);#7=WALL(LINK((#1,#62)));ENDSEC;DATA;#3=DOOR();ENDSEC;END-ISO-10303-21;"#;

fn ids(file: &StepFile) -> Vec<u64> {
    file.entities.iter().map(|entity| entity.id).collect()
}

fn only(names: &[&str]) -> StepFile {
    read_step_only(DOORS_AND_WALLS, names).unwrap()
}

#[test]
fn only_keeps_the_named_types_in_order() {
    let file = only(&["DOOR"]);
    assert_eq!(ids(&file), [9, 4, 3]);
    assert_eq!(file.skipped(), 3);
    assert_eq!(file.header.len(), 2);
    assert_eq!(file.header[1].name, "NAME");
    assert_eq!(ids(&only(&["WALL", "POINT", "WALL"])), [1, 7]);
}

#[test]
fn only_keeps_every_record_of_an_entity() {
    assert_eq!(only(&["DOOR"]).find(4).unwrap().records.len(), 2);
    let links = only(&["LINK"]);
    assert_eq!(ids(&links), [4]);
    assert_eq!(links.ids_of_type("DOOR"), [4]);
}

#[test]
fn only_matches_whole_names() {
    assert_eq!(ids(&only(&["!DOOR"])), [2]);
    assert!(ids(&only(&["door", "DOO", "DOORS", ""])).is_empty());
}

#[test]
fn only_with_no_names_keeps_nothing() {
    let file = only(&[]);
    assert!(file.entities.is_empty());
    assert_eq!(file.skipped(), 6);
    assert_eq!(file.header.len(), 2);
    assert!(file.missing_refs().is_empty());
}

#[test]
fn only_leaves_read_step_as_it_was() {
    let whole = read_step(DOORS_AND_WALLS).unwrap();
    assert_eq!(whole.skipped(), 0);
    assert_eq!(ids(&whole), [9, 1, 4, 2, 7, 3]);
    assert_eq!(whole.missing_refs(), [50, 60, 61, 62]);
    let all = only(&["DOOR", "POINT", "!DOOR", "WALL"]);
    assert_eq!(all.skipped(), 0);
    assert_eq!(ids(&all), ids(&whole));
}

#[test]
fn only_does_not_find_what_was_left_out() {
    let file = only(&["DOOR"]);
    assert_eq!(file.find(9).unwrap().id, 9);
    assert_eq!(file.find(3).unwrap().id, 3);
    for id in [1, 2, 7, 50] {
        assert!(file.find(id).is_none());
    }
    assert!(file.ids_of_type("WALL").is_empty());
}

#[test]
fn only_does_not_call_left_out_entities_missing() {
    assert_eq!(only(&["DOOR"]).missing_refs(), [50]);
    assert_eq!(only(&["WALL"]).missing_refs(), [62]);
}

#[test]
fn only_refuses_what_read_step_refuses() {
    let error = |text: &str| read_step_only(text.as_bytes(), &["DOOR"]).err();
    assert_eq!(error(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=DOOR();#2=WALL('a\b');ENDSEC;END-ISO-10303-21;"#), Some(StepError { kind: StepErrorKind::InvalidText, at: 52 }));
    assert_eq!(error(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=WALL(1.E999);#2=DOOR();ENDSEC;END-ISO-10303-21;"#), Some(StepError { kind: StepErrorKind::InvalidNumber, at: 40 }));
    assert_eq!(error(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=WALL();#1=DOOR();ENDSEC;END-ISO-10303-21;"#), Some(StepError { kind: StepErrorKind::DuplicateId, at: 42 }));
    assert_eq!(error(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=DOOR();#1=WALL();ENDSEC;END-ISO-10303-21;"#), Some(StepError { kind: StepErrorKind::DuplicateId, at: 42 }));
    assert_eq!(error(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=WALL();#1=WALL();ENDSEC;END-ISO-10303-21;"#), Some(StepError { kind: StepErrorKind::DuplicateId, at: 42 }));
    assert_eq!(error(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=WALL();#2=DOOR();#1=POINT();#3=DOOR(&);ENDSEC;END-ISO-10303-21;"#), Some(StepError { kind: StepErrorKind::DuplicateId, at: 52 }));
    assert_eq!(error(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=WALL(&);#1=WALL();ENDSEC;END-ISO-10303-21;"#), Some(StepError { kind: StepErrorKind::UnexpectedCharacter, at: 40 }));
}
