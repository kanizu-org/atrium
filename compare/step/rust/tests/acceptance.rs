// Written by compare/step/cases.py. Change that file, not this one.
use plasma_step::*;

fn plain(text: &str) -> Vec<u8> {
    text.into()
}

fn hex(digits: &str) -> Vec<u8> {
    (0..digits.len()).step_by(2).map(|i| u8::from_str_radix(&digits[i..i + 2], 16).unwrap()).collect()
}

fn repeated(before: &str, piece: &str, close: &str, count: usize, after: &str) -> Vec<u8> {
    [before, &piece.repeat(count), &close.repeat(count), after].concat().into()
}

fn show_value(value: &StepValue) -> String {
    match value {
        StepValue::Null => "$".into(),
        StepValue::Derived => "*".into(),
        StepValue::Ref(id) => format!("#{id}"),
        StepValue::Integer(n) => format!("i{n}"),
        StepValue::Real(x) => format!("r{:016x}", x.to_bits()),
        StepValue::Text(text) => {
            let shown: String = text
                .chars()
                .map(|c| match c {
                    '\'' | '"' => format!("{{{}}}", u32::from(c)),
                    ' '..='~' => c.to_string(),
                    _ => format!("{{{}}}", u32::from(c)),
                })
                .collect();
            format!("'{shown}'")
        }
        StepValue::Enum(name) => format!(".{name}."),
        StepValue::Binary(digits) => format!("b{digits}"),
        StepValue::List(items) => show_values(items),
        StepValue::Typed { name, value } => format!("{name}({})", show_value(value)),
    }
}

fn show_values(values: &[StepValue]) -> String {
    format!("({})", values.iter().map(show_value).collect::<Vec<_>>().join(","))
}

fn show_record(record: &StepRecord) -> String {
    record.name.clone() + &show_values(&record.values)
}

fn show_file(file: &StepFile) -> String {
    let header = file.header.iter().map(show_record);
    let entities = file.entities.iter().map(|entity| {
        format!("#{}={}", entity.id, entity.records.iter().map(show_record).collect::<Vec<_>>().join("&"))
    });
    header.chain(entities).collect::<Vec<_>>().join(";")
}

fn expect_file(bytes: Vec<u8>, wanted: &str) {
    assert_eq!(show_file(&read_step(&bytes).unwrap()), wanted);
}

fn expect_error(bytes: Vec<u8>, kind: StepErrorKind, at: usize) {
    assert_eq!(read_step(&bytes).err(), Some(StepError { kind, at }));
}

fn add_to_digest(digest: &mut u64, number: u64) {
    for b in number.to_le_bytes() {
        *digest = (*digest ^ u64::from(b)).wrapping_mul(0x100000001B3);
    }
}

#[test]
fn the_example_in_the_spec() {
    expect_file(plain(r#"ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');
FILE_NAME('house.ifc','2026-12-26T09:00:00',(''),(''),'','','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCCARTESIANPOINT((0.,2.5,-1.E-3));
/* a comment */
#7=IFCWALL('2O2Fr$t4X7Zf8NOew3FNr2',#2,'Au\X2\00DF\X0\enwand',$,$,#1,*,.STANDARD.);
#12=IFCPROPERTYSINGLEVALUE('Breite',$,IFCLABEL('5\X\B2 \S\d'),$);
#5=(NAMED_UNIT(*)SI_UNIT($,.METRE.));
ENDSEC;
END-ISO-10303-21;
"#), r##"FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');FILE_NAME('house.ifc','2026-12-26T09:00:00',(''),(''),'','','');FILE_SCHEMA(('IFC4'));#1=IFCCARTESIANPOINT((r0000000000000000,r4004000000000000,rbf50624dd2f1a9fc));#7=IFCWALL('2O2Fr$t4X7Zf8NOew3FNr2',#2,'Au{223}enwand',$,$,#1,*,.STANDARD.);#12=IFCPROPERTYSINGLEVALUE('Breite',$,IFCLABEL('5{178} {228}'),$);#5=NAMED_UNIT(*)&SI_UNIT($,.METRE.)"##);
}

#[test]
fn a_file_with_nothing_in_it() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;ENDSEC;END-ISO-10303-21;"#), r##""##);
}

#[test]
fn blanks_of_every_kind_between_any_two_tokens() {
    expect_file(hex("092f2a2a2f49534f2d31303330332d3231203b202f2a202a202f202a2a202a2f0d0a4845414445520a3b4120282029203b454e44534543203b444154412f2a3b2a2f3b2331203d2041202f2a272a2f20282024202c202a2029203b20454e44534543203b20454e442d49534f2d31303330332d3231203b200a2f2a2a2a2f"), r##"A();#1=A($,*)"##);
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1 = ( A ( ) B ( ( ) , C ( 1 ) ) ) ;ENDSEC;END-ISO-10303-21;"#), r##"#1=A()&B((),C(i1))"##);
    expect_file(hex("2f2afffe002a2f49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d4128293b454e445345433b454e442d49534f2d31303330332d32313b"), r##"#1=A()"##);
}

#[test]
fn several_data_sections() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#3=A();ENDSEC;DATA;ENDSEC;DATA;#2=B(#3);ENDSEC;END-ISO-10303-21;"#), r##"#3=A();#2=B(#3)"##);
}

#[test]
fn header_records_keep_their_order_and_names() {
    expect_file(plain(r#"ISO-10303-21;HEADER;B(1);A((2),'x');B();ENDSECX(3);ENDSE();!OWN(4);ENDSEC;DATA;ENDSEC;END-ISO-10303-21;"#), r##"B(i1);A((i2),'x');B();ENDSECX(i3);ENDSE();!OWN(i4)"##);
}

#[test]
fn integers_up_to_both_limits() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(0,-0,+3,-12,007,9223372036854775807,-9223372036854775808,+9223372036854775807,00000000000000000000000012);ENDSEC;END-ISO-10303-21;"#), r##"#1=A(i0,i0,i3,i-12,i7,i9223372036854775807,i-9223372036854775808,i9223372036854775807,i12)"##);
}

#[test]
fn reals_round_to_the_closest_number() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1.,-0.5,+2.25,1.5E-3,1.E3,1.E+3,0.1,0.30000000000000004,00012.50,-0.);ENDSEC;END-ISO-10303-21;"#), r##"#1=A(r3ff0000000000000,rbfe0000000000000,r4002000000000000,r3f589374bc6a7efa,r408f400000000000,r408f400000000000,r3fb999999999999a,r3fd3333333333334,r4029000000000000,r8000000000000000)"##);
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(3.14159265358979323846264338327950288,9007199254740993.,9007199254740992.99999999,123456789012345678901234567890.);ENDSEC;END-ISO-10303-21;"#), r##"#1=A(r400921fb54442d18,r4340000000000000,r4340000000000000,r45f8ee90ff6c373e)"##);
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1.7976931348623157E308,4.9E-324,2.4703282292062327E-324,2.4703282292062328E-324,1.E-400,2.2250738585072011E-308,-1.E-9999999999,0.E99999999999);ENDSEC;END-ISO-10303-21;"#), r##"#1=A(r7fefffffffffffff,r0000000000000001,r0000000000000000,r0000000000000001,r0000000000000000,r000fffffffffffff,r8000000000000000,r0000000000000000)"##);
}

#[test]
fn reals_with_a_million_digits() {
    expect_file(repeated(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(0."#, r#"0"#, r#""#, 1000000, r#"25E1000001);ENDSEC;END-ISO-10303-21;"#), r##"#1=A(r4004000000000000)"##);
    expect_file(repeated(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(-25"#, r#"0"#, r#""#, 1000000, r#".E-1000001);ENDSEC;END-ISO-10303-21;"#), r##"#1=A(rc004000000000000)"##);
    expect_file(repeated(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(0."#, r#"0"#, r#""#, 100000, r#"1);ENDSEC;END-ISO-10303-21;"#), r##"#1=A(r0000000000000000)"##);
    expect_file(repeated(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(-0."#, r#"0"#, r#""#, 2000, r#"E99999999999999999999999999999999999999999);ENDSEC;END-ISO-10303-21;"#), r##"#1=A(r8000000000000000)"##);
    expect_file(repeated(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(0."#, r#"0"#, r#""#, 2000, r#"1E-99999999999999999999999999999999999999999);ENDSEC;END-ISO-10303-21;"#), r##"#1=A(r0000000000000000)"##);
    expect_file(repeated(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(9007199254740993."#, r#"0"#, r#""#, 5000, r#"1);ENDSEC;END-ISO-10303-21;"#), r##"#1=A(r4340000000000001)"##);
}

#[test]
fn record_numbers_up_to_the_limit() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#18446744073709551615=A(#18446744073709551615,#0,#007);#0=B();#007=C();ENDSEC;END-ISO-10303-21;"#), r##"#18446744073709551615=A(#18446744073709551615,#0,#7);#0=B();#7=C()"##);
}

#[test]
fn enums_and_binaries() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(.T.,.F.,.STANDARD.,._A9_.,.ENDSEC.,"0","3FF","0123456789ABCDEF");ENDSEC;END-ISO-10303-21;"#), r##"#1=A(.T.,.F.,.STANDARD.,._A9_.,.ENDSEC.,b0,b3FF,b0123456789ABCDEF)"##);
}

#[test]
fn typed_values() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(IFCLABEL('x'),!OWN($),A(B(C(1))),A((1,2)),(IFCREAL(1.),IFCREAL(2.)),A(#3));ENDSEC;END-ISO-10303-21;"#), r##"#1=A(IFCLABEL('x'),!OWN($),A(B(C(i1))),A((i1,i2)),(IFCREAL(r3ff0000000000000),IFCREAL(r4000000000000000)),A(#3))"##);
}

#[test]
fn nested_lists_empty_ones_too() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A((),(()),((),()),((1,(2.)),('a')));ENDSEC;END-ISO-10303-21;"#), r##"#1=A((),(()),((),()),((i1,(r4000000000000000)),('a')))"##);
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A();ENDSEC;END-ISO-10303-21;"#), r##"#1=A()"##);
}

#[test]
fn several_records_in_one_entity() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#5=(NAMED_UNIT(*)SI_UNIT($,.METRE.));#6=(A());#7=A();#8=(A()A()A(1));ENDSEC;END-ISO-10303-21;"#), r##"#5=NAMED_UNIT(*)&SI_UNIT($,.METRE.);#6=A();#7=A();#8=A()&A()&A(i1)"##);
}

#[test]
fn names_with_digits_underscores_and_a_leading() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=_();#2=A_1_B2();#3=!OWN_9(!OWN(1));#4=ENDSEC();#5=DATA();ENDSEC;END-ISO-10303-21;"#), r##"#1=_();#2=A_1_B2();#3=!OWN_9(!OWN(i1));#4=ENDSEC();#5=DATA()"##);
}

#[test]
fn text_stands_for_itself() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('','a','a b;c,(d)#1=/*e*/ $ * "',' ~');ENDSEC;END-ISO-10303-21;"#), r##"#1=A('','a','a b;c,(d)#1=/*e*/ $ * {34}',' ~')"##);
    expect_file(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d4128274175c39f656e77616e64272c27e5a381e381a8e5ba8a272c27f09f8fa0272c27617fc280c2a027293b454e445345433b454e442d49534f2d31303330332d32313b"), r##"#1=A('Au{223}enwand','{22721}{12392}{24202}','{127968}','a{127}{128}{160}')"##);
    expect_file(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d4128276f6e650d0a74776f0a74687265650d272c270a27293b454e445345433b454e442d49534f2d31303330332d32313b"), r##"#1=A('onetwothree','')"##);
}

#[test]
fn doubled_quotes_and_backslashes_in_text() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('''','''''','it''s','a''','''a','\\','\\\\','\\X\\E4','\\''','C:\\new');ENDSEC;END-ISO-10303-21;"#), r##"#1=A('{39}','{39}{39}','it{39}s','a{39}','{39}a','\','\\','\X\E4','\{39}','C:\new')"##);
}

#[test]
fn text_with_x_s_and_pa() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X\E4','\X\00\X\7F\X\FF','5\X\B2','\X\27','\X\5C\X\5C');ENDSEC;END-ISO-10303-21;"#), r##"#1=A('{228}','{0}{127}{255}','5{178}','{39}','\\')"##);
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\S\d','\S\ ','\S\~','\S\'','\S\'''','\S\\','\S\\\\','\PA\\S\D\PA\','a\PA\b');ENDSEC;END-ISO-10303-21;"#), r##"#1=A('{228}','{160}','{254}','{167}','{167}{39}','{220}','{220}\','{196}','ab')"##);
}

#[test]
fn text_with_x2_and_x4() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X2\58C1\X0\','Au\X2\00DF\X0\en','\X2\58C15E8A\X0\\X2\0041\X0\');ENDSEC;END-ISO-10303-21;"#), r##"#1=A('{22721}','Au{223}en','{22721}{24202}A')"##);
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X2\D83CDFE0\X0\','\X2\0041D83CDFE00042\X0\','\X2\DBFFDFFF\X0\','\X2\D800DC00\X0\','\X2\0000FFFFD7FFE000\X0\');ENDSEC;END-ISO-10303-21;"#), r##"#1=A('{127968}','A{127968}B','{1114111}','{65536}','{0}{65535}{55295}{57344}')"##);
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X4\0001F3E0\X0\','\X4\0001F3E000000041\X0\','\X4\0010FFFF\X0\','\X4\0000D7FF0000E000\X0\');ENDSEC;END-ISO-10303-21;"#), r##"#1=A('{127968}','{127968}A','{1114111}','{55295}{57344}')"##);
}

#[test]
fn nesting_up_to_the_limit() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((())))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))));ENDSEC;END-ISO-10303-21;"#), r##"#1=A(((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((())))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))"##);
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((A(1))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))));ENDSEC;END-ISO-10303-21;"#), r##"#1=A(((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((A(i1))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))"##);
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A($))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))));ENDSEC;END-ISO-10303-21;"#), r##"#1=A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A($))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))"##);
}

#[test]
fn a_comment_ends_at_the_first_star_slash() {
    expect_file(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;/* /* */#1=A();/***//**/#2=B(/*)*/);/*/*/ENDSEC;END-ISO-10303-21;"#), r##"#1=A();#2=B()"##);
}

#[test]
fn the_fixed_words_must_be_there() {
    expect_error(plain(r#""#), StepErrorKind::UnexpectedEnd, 0);
    expect_error(plain(r#"  "#), StepErrorKind::UnexpectedEnd, 2);
    expect_error(plain(r#"ISO-10303-22;HEADER;ENDSEC;DATA;ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 11);
    expect_error(plain(r#"iso-10303-21;"#), StepErrorKind::UnexpectedCharacter, 0);
    expect_error(plain(r#"ISO -10303-21;"#), StepErrorKind::UnexpectedCharacter, 3);
    expect_error(plain(r#"ISO-10303-21 HEADER;"#), StepErrorKind::UnexpectedCharacter, 13);
    expect_error(plain(r#"ISO-10303-21;DATA;ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 13);
    expect_error(plain(r#"ISO-10303-21;HEADER;DATA;ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 24);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 27);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 27);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC();ENDSEC;DATA;ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 26);
    expect_error(plain(r#"ISO-10303-21;HEADER;#1=A();ENDSEC;DATA;ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 20);
    expect_error(hex("efbbbf49534f2d31303330332d32313b4845414445523b454e445345433b444154413b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::UnexpectedCharacter, 0);
}

#[test]
fn data_sections_and_the_end() {
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 32);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A();EMDSEC;ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 40);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;ENDSEC;DATX;ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 42);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;ENDSEC;#1=A();"#), StepErrorKind::UnexpectedCharacter, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;ENDSEC;ENDSEC;"#), StepErrorKind::UnexpectedCharacter, 42);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;ENDSEC;END-ISO-10303-21; x"#), StepErrorKind::UnexpectedCharacter, 57);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;ENDSEC;END-ISO-10303-21;ISO-10303-21;HEADER;ENDSEC;DATA;ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 56);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b454e445345433b454e442d49534f2d31303330332d32313b00"), StepErrorKind::UnexpectedCharacter, 56);
}

#[test]
fn a_comment_that_never_ends_or_a_lone_slash() {
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;/* #1=A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedEnd, 66);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;ENDSEC;END-ISO-10303-21;/*/"#), StepErrorKind::UnexpectedEnd, 59);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;ENDSEC;END-ISO-10303-21;/*"#), StepErrorKind::UnexpectedEnd, 58);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;ENDSEC;END-ISO-10303-21;/"#), StepErrorKind::UnexpectedEnd, 57);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;/ #1=A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 32);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;//ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 32);
}

#[test]
fn records_with_something_missing() {
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1;ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 34);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=;ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 35);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A;ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 36);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A()ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#=A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 33);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;# 1=A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 33);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 36);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=(A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=(A(),B());ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=((A()));ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 36);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=(A()B);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 40);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=a();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 35);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A b();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=1A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 35);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=! A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 36);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=!!A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 36);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#-1=A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 33);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1x=A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 34);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313dc38428293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::UnexpectedCharacter, 35);
}

#[test]
fn lists_and_typed_values_with_something_missing() {
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(,);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1,);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(,1);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1 2);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A((1);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 40);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1));ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(A);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(A());ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(A(1,2));ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 40);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(A 1);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(a);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(-);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(&);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('''''''a);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedEnd, 71);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('a' 'b');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 41);
}

#[test]
fn numbers_written_wrong() {
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(+);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(- 1);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(--1);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(.5);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(-.5);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1.5E);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 41);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1.5E+);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 42);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1.5X);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 40);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1.5e3);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 40);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1E5);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1.5.2);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 40);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1.5E3.0);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 42);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1.5E 3);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 41);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(0x10);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1_000);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(#);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(#A);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(#+1);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(# 1);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
}

#[test]
fn numbers_that_are_too_large() {
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(9223372036854775808);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1,-9223372036854775809);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(+9223372036854775808);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(99999999999999999999999999);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(18446744073709551616);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(99999999999999999999X);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1.8E308);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1,-1.E309);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1.7976931348623159E308);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1.E99999999999999999999);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(9999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999999.);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 37);
    expect_error(repeated(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1"#, r#"0"#, r#""#, 2000, r#".E1000000);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 37);
    expect_error(repeated(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(1"#, r#"0"#, r#""#, 2000, r#".E99999999999999999999999999999999999999999);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(#18446744073709551616);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(#99999999999999999999999);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 37);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#18446744073709551616=A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidNumber, 32);
}

#[test]
fn enums_and_binaries_written_wrong() {
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(..);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(.T);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(. T.);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(.T .);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(.t.);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(.1.);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(.!T.);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(.A-B.);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A("");ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A("4");ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A("0a");ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A("0G");ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A("0);ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(" 0");ENDSEC;END-ISO-10303-21;"#), StepErrorKind::UnexpectedCharacter, 38);
}

#[test]
fn text_with_a_wrong_form() {
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('a\b');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\n');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('ab\X\4');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 40);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X\e4');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X\4G');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\x\E4');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X3\0041\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\S');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d4128275c535cc3a427293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\S\
');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d4128275c535c7f27293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\PB\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\PA');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\P\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
}

#[test]
fn text_with_a_wrong_x2_or_x4() {
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X2\\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X2\004\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X2\00e4\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X2\0041');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X2\0041\X2\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X2\0041\X0');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X2\0041
0042\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('xy\X2\D83C\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 40);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X2\D83C0041\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X2\D83CD83C\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X2\D83CE000\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X2\0041DFE0\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X2\D83C\X0\\X2\DFE0\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X4\\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X4\1F3E0\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X4\00110000\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X4\0000D83C0000DFE0\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A('\X4\FFFFFFFF\X0\');ENDSEC;END-ISO-10303-21;"#), StepErrorKind::InvalidText, 38);
}

#[test]
fn text_with_bytes_that_can_t_be_there() {
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d41282761096227293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::InvalidText, 39);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d4128270027293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::InvalidText, 38);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d41282761621f27293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::InvalidText, 40);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d4128276162ff27293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::InvalidText, 40);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d412827e427293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::InvalidText, 38);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d41282761c327293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::InvalidText, 39);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d412827c3a48027293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::InvalidText, 40);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d412827c0af27293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::InvalidText, 38);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d412827e080af27293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::InvalidText, 38);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d412827eda0bc27293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::InvalidText, 38);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d412827f490808027293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::InvalidText, 38);
    expect_error(hex("49534f2d31303330332d32313b4845414445523b454e445345433b444154413b23313d412827f09f8f27293b454e445345433b454e442d49534f2d31303330332d32313b"), StepErrorKind::InvalidText, 38);
}

#[test]
fn record_numbers_that_were_already_used() {
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A();#2=A();#1=A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::DuplicateId, 46);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A();#01=A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::DuplicateId, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A();#1ENDSEC;END-ISO-10303-21;"#), StepErrorKind::DuplicateId, 39);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(); #1 xENDSEC;END-ISO-10303-21;"#), StepErrorKind::DuplicateId, 40);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A();ENDSEC;DATA;#1=A();ENDSEC;END-ISO-10303-21;"#), StepErrorKind::DuplicateId, 51);
}

#[test]
fn nesting_past_the_limit() {
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((()))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))));ENDSEC;END-ISO-10303-21;"#), StepErrorKind::TooDeep, 100);
    expect_error(repeated(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A"#, r#"("#, r#")"#, 5001, r#";ENDSEC;END-ISO-10303-21;"#), StepErrorKind::TooDeep, 100);
    expect_error(repeated(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A"#, r#"("#, r#""#, 100001, r#");ENDSEC;END-ISO-10303-21;"#), StepErrorKind::TooDeep, 100);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A(A($)))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))));ENDSEC;END-ISO-10303-21;"#), StepErrorKind::TooDeep, 164);
    expect_error(repeated(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1="#, r#"A("#, r#""#, 50001, r#");ENDSEC;END-ISO-10303-21;"#), StepErrorKind::TooDeep, 164);
    expect_error(plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=(A((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((((())))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))))));ENDSEC;END-ISO-10303-21;"#), StepErrorKind::TooDeep, 101);
}

#[test]
fn a_file_cut_off_anywhere_has_ended_too_soon() {
    let whole = plain(r#"ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');
FILE_NAME('house.ifc','2026-12-26T09:00:00',(''),(''),'','','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCCARTESIANPOINT((0.,2.5,-1.E-3));
/* a comment */
#7=IFCWALL('2O2Fr$t4X7Zf8NOew3FNr2',#2,'Au\X2\00DF\X0\enwand',$,$,#1,*,.STANDARD.);
#12=IFCPROPERTYSINGLEVALUE('Breite',$,IFCLABEL('5\X\B2 \S\d'),$);
#5=(NAMED_UNIT(*)SI_UNIT($,.METRE.));
ENDSEC;
END-ISO-10303-21;
"#);
    let skip = [285, 286, 287, 288, 289, 290, 291, 292, 293, 294, 295, 376, 377, 378, 379, 382, 383, 384];
    for cut in (0..whole.len() - 1).filter(|cut| !skip.contains(cut)) {
        expect_error(whole[..cut].to_vec(), StepErrorKind::UnexpectedEnd, cut);
    }
}

#[test]
fn any_one_byte_changed_gives_the_right_error() {
    let whole = plain(r#"ISO-10303-21;
HEADER;
FILE_DESCRIPTION(('ViewDefinition [CoordinationView]'),'2;1');
FILE_NAME('house.ifc','2026-12-26T09:00:00',(''),(''),'','','');
FILE_SCHEMA(('IFC4'));
ENDSEC;
DATA;
#1=IFCCARTESIANPOINT((0.,2.5,-1.E-3));
/* a comment */
#7=IFCWALL('2O2Fr$t4X7Zf8NOew3FNr2',#2,'Au\X2\00DF\X0\enwand',$,$,#1,*,.STANDARD.);
#12=IFCPROPERTYSINGLEVALUE('Breite',$,IFCLABEL('5\X\B2 \S\d'),$);
#5=(NAMED_UNIT(*)SI_UNIT($,.METRE.));
ENDSEC;
END-ISO-10303-21;
"#);
    let skip: [usize; 2] = [98652, 98755];
    let mut digest = 0xCBF29CE484222325u64;
    let mut count = 0;
    for at in 0..whole.len() {
        let mut bytes = whole.clone();
        for b in hex("273b28292c2341312e2f2a5c202224c3") {
            if skip.contains(&(at * 256 + usize::from(b))) {
                continue;
            }
            bytes[at] = b;
            count += 1;
            let (kind, place) = match read_step(&bytes) {
                Ok(_) => (9, 0),
                Err(error) => (error.kind as u64, error.at as u64),
            };
            add_to_digest(&mut digest, kind);
            add_to_digest(&mut digest, place);
        }
    }
    assert_eq!(count, 7294);
    assert_eq!(digest, 0x9c3a89da3ab0d135);
}

#[test]
fn find_an_entity_by_its_number() {
    let file = read_step(&plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#40=WALL(#3,(#99,(#7,#98)));#3=POINT(1.);#50=(WALL(#40)DOOR(LINK(#97)));#7=DOOR(#99,#5,#7);#2=WALLS();#8=(DOOR()DOOR());#0=!WALL(#1);ENDSEC;END-ISO-10303-21;"#)).unwrap();
    assert_eq!(file.find(3).map(|e| (e.id, e.records[0].name.as_str())), Some((3, "POINT")));
    assert_eq!(file.find(0).map(|e| e.records[0].name.as_str()), Some("!WALL"));
    assert_eq!(file.find(50).map(|e| e.records.len()), Some(2));
    assert_eq!(file.find(1), None);
    assert_eq!(file.find(99), None);
    assert_eq!(file.find(u64::MAX), None);
}

#[test]
fn numbers_of_all_entities_of_a_type() {
    let file = read_step(&plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#40=WALL(#3,(#99,(#7,#98)));#3=POINT(1.);#50=(WALL(#40)DOOR(LINK(#97)));#7=DOOR(#99,#5,#7);#2=WALLS();#8=(DOOR()DOOR());#0=!WALL(#1);ENDSEC;END-ISO-10303-21;"#)).unwrap();
    assert_eq!(file.ids_of_type("WALL"), [40, 50]);
    assert_eq!(file.ids_of_type("DOOR"), [50, 7, 8]);
    assert!(file.ids_of_type("wall").is_empty());
    assert!(file.ids_of_type("LINK").is_empty());
    assert!(file.ids_of_type("").is_empty());
}

#[test]
fn references_to_nothing() {
    let file = read_step(&plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#40=WALL(#3,(#99,(#7,#98)));#3=POINT(1.);#50=(WALL(#40)DOOR(LINK(#97)));#7=DOOR(#99,#5,#7);#2=WALLS();#8=(DOOR()DOOR());#0=!WALL(#1);ENDSEC;END-ISO-10303-21;"#)).unwrap();
    assert_eq!(file.missing_refs(), [1, 5, 97, 98, 99]);
    let whole = read_step(&plain(r#"ISO-10303-21;HEADER;ENDSEC;DATA;#1=A(#2);#2=A(#1);ENDSEC;END-ISO-10303-21;"#)).unwrap();
    assert!(whole.missing_refs().is_empty());
}
