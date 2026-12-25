//! Tests of the split and join of serialized values: bad input gives an absent value or a typed
//! error and never a panic.

use ricemath_datelogic::Error;
use ricemath_datelogic::serialized::{
    BusinessDay, Field, FieldKind, join_fields, read_date, read_duration, split_fields,
};
use ricemath_datelogic::settings::{Context, SerializedForm};

const DAY: BusinessDay = BusinessDay {
    day_hours: 8,
    week_days: 5,
};

const KINDS: [FieldKind; 6] = [
    FieldKind::Date,
    FieldKind::Time,
    FieldKind::Hms,
    FieldKind::Offset,
    FieldKind::Delta,
    FieldKind::Business,
];

#[test]
fn split_of_odd_text_never_panics() {
    let texts = [
        "",
        ":",
        "::::::::",
        "-",
        "+",
        "9999999999999999999:1",
        "1.",
        ".5",
        "é:1",
        "1:2:3:4:5:6:7:8",
        "-:-",
        "0000000000000000000000",
    ];
    for kind in KINDS {
        for text in texts {
            for flag in [false, true] {
                let _ = split_fields(kind, text, flag, DAY);
            }
        }
    }
}

#[test]
fn join_of_odd_fields_never_panics() {
    let lists = [
        vec![],
        vec![Field::Int(i64::MAX); 7],
        vec![Field::Int(i64::MIN); 3],
        vec![Field::Float(f64::MAX), Field::Missing],
        vec![Field::Text("x".to_owned()); 6],
    ];
    for kind in KINDS {
        for list in &lists {
            let _ = join_fields(kind, list, false, SerializedForm::Compact, DAY);
        }
    }
}

#[test]
fn a_date_join_with_text_is_a_typed_error() {
    let fields = [2040, 2, 29, 16, 5].map(Field::Int);
    let mut list = fields.to_vec();
    list.push(Field::Text("x".to_owned()));
    assert_eq!(
        join_fields(FieldKind::Date, &list, false, SerializedForm::Compact, DAY),
        Err(Error::SetNonNumericField)
    );
}

#[test]
fn a_reading_of_bad_text_is_a_typed_error() {
    let ctx = Context::fixed();
    assert_eq!(
        read_date("not a date", &ctx, None),
        Err(Error::ValueNoValue)
    );
    assert_eq!(read_date("", &ctx, Some("gmt")), Err(Error::ValueNoValue));
    assert_eq!(read_duration("", DAY), Err(Error::ParseEmptyDuration));
    assert_eq!(
        read_duration("4:::7", DAY),
        Err(Error::ParseNonNumericField)
    );
    assert_eq!(read_duration("bad", DAY), Err(Error::ParseInvalidDuration));
}

#[test]
fn split_then_join_of_a_duration_is_stable() {
    let fields = split_fields(FieldKind::Delta, "1:2:3:4:5:6:7", false, DAY).unwrap();
    let list: Vec<Field> = fields.into_iter().map(Field::Int).collect();
    let text = join_fields(FieldKind::Delta, &list, false, SerializedForm::Compact, DAY).unwrap();
    assert_eq!(text.as_deref(), Some("1:2:3:4:5:6:7"));
}
