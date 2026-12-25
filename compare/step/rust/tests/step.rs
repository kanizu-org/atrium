use plasma_step::*;

const HOUSE: &str = r#"ISO-10303-21;
HEADER;
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCCARTESIANPOINT((0.,2.5,-1.E-3));
#7=IFCWALL('2O2Fr$t4X7Zf8NOew3FNr2',#2,'Au\X2\00DF\X0\enwand',$,*,.STANDARD.,IFCINTEGER(-3));
#5=(NAMED_UNIT(*)SI_UNIT($,.METRE.));
ENDSEC;
END-ISO-10303-21;
"#;

#[test]
fn reads_a_small_house() {
    use StepValue::*;
    let file = read_step(HOUSE.as_bytes()).unwrap();
    let schema = StepRecord { name: "FILE_SCHEMA".into(), values: vec![List(vec![Text("IFC4".into())])] };
    assert_eq!(file.header, [schema]);
    assert_eq!(file.entities.len(), 3);
    let point = &file.find(1).unwrap().records[0];
    assert_eq!(point.values, [List(vec![Real(0.0), Real(2.5), Real(-0.001)])]);
    let wall = &file.find(7).unwrap().records[0];
    assert_eq!(
        wall.values,
        [
            Text("2O2Fr$t4X7Zf8NOew3FNr2".into()),
            Ref(2),
            Text("Außenwand".into()),
            Null,
            Derived,
            Enum("STANDARD".into()),
            Typed { name: "IFCINTEGER".into(), value: Box::new(Integer(-3)) },
        ]
    );
    assert_eq!(file.ids_of_type("SI_UNIT"), [5]);
    assert_eq!(file.missing_refs(), [2]);
}

#[test]
fn errors_say_where() {
    let error = read_step(b"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1,,2);").unwrap_err();
    assert_eq!(error, StepError { kind: StepErrorKind::UnexpectedCharacter, at: 39 });
    assert_eq!(error.to_string(), "UnexpectedCharacter at byte 39");
}

/// Whatever is changed in a good file, the answer is a file or an error inside the input.
#[test]
fn never_panics_on_damaged_input() {
    let good = HOUSE.as_bytes();
    let mut state = 1u64;
    let mut below = |n: usize| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (state >> 33) as usize % n
    };
    for _ in 0..2000 {
        let mut bytes = good.to_vec();
        for _ in 0..1 + below(4) {
            let b = if below(4) == 0 { below(256) as u8 } else { good[below(good.len())] };
            bytes[below(good.len())] = b;
        }
        if let Err(error) = read_step(&bytes) {
            assert!(error.at <= bytes.len());
        }
    }
}
