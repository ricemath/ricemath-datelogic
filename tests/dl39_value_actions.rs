//! Tests of the value actions that the mixed scripts use: wrong input gives a typed error.

use ricemath_datelogic::Error;
use ricemath_datelogic::lifecycle::{Item, ItemKind, Kind, PatternReply, Via};
use ricemath_datelogic::recurrence::Field;

fn value(kind: Kind) -> Item {
    Item::create(
        Via::Constructor,
        Some(ItemKind::Value(kind)),
        None,
        None,
        &[],
    )
    .unwrap()
}

#[test]
fn a_pattern_that_does_not_compile_is_refused_not_a_panic() {
    let mut item = value(Kind::Date);
    let v = item.as_value_mut().unwrap();
    assert_eq!(v.parse_pattern("(", "x"), PatternReply::Rejected);
    assert_eq!(v.parse_pattern("%Y", ""), PatternReply::Failed);
}

#[test]
fn a_pattern_on_a_duration_is_refused() {
    let mut item = value(Kind::Duration);
    let v = item.as_value_mut().unwrap();
    assert_eq!(v.parse_pattern("%Y", "2041"), PatternReply::Rejected);
}

#[test]
fn recurrence_actions_on_a_date_give_a_typed_error() {
    let mut item = value(Kind::Date);
    let v = item.as_value_mut().unwrap();
    assert_eq!(
        v.occurrences(None, None, false),
        Err(Error::SetInvalidArguments)
    );
    assert_eq!(v.occurrence(0), Err(Error::SetInvalidArguments));
    assert_eq!(v.occurrence_step(true), Err(Error::SetInvalidArguments));
    assert_eq!(
        v.set_date_value(Field::Anchor, Ok([2041, 1, 1, 0, 0, 0])),
        Err(Error::SetInvalidArguments)
    );
}

#[test]
fn a_recurrence_without_limits_reports_out_of_range() {
    let mut item = value(Kind::Recurrence);
    let v = item.as_value_mut().unwrap();
    v.set_frequency("0:0:0:1:0:0:0").unwrap();
    assert_eq!(
        v.occurrences(None, None, false),
        Err(Error::DatesOutOfRange)
    );
}

#[test]
fn a_date_without_a_value_has_no_civil_fields() {
    let mut item = value(Kind::Date);
    assert_eq!(
        item.as_value_mut().unwrap().civil(),
        Err(Error::ValueNoValue)
    );
}

#[test]
fn an_unknown_error_code_is_not_stored() {
    let mut item = value(Kind::Duration);
    let v = item.as_value_mut().unwrap();
    v.store_error_code("no/such-code");
    assert_eq!(v.error(), None);
    v.store_error_code("set/unknown-mode");
    assert_eq!(v.error(), Some(Error::SetUnknownMode));
}
