//! Tests of the parse arguments and the one-call text function of recurrences.

use ricemath_datelogic::Error;
use ricemath_datelogic::recurrence::{Arg, Civil, Env, Field, Recurrence};
use ricemath_datelogic::settings::RepeatRange;
use ricemath_datelogic::week::WeekRules;

fn env() -> Env {
    Env {
        rules: WeekRules::default(),
        now: [2040, 2, 28, 10, 20, 30],
        range: RepeatRange::None,
        zone: None,
        work_week: Env::MONDAY_TO_FRIDAY,
        tomorrow_first: true,
        holidays: None,
        tomorrow_first: true,
        holidays: None,
    }
}

fn read(text: &str) -> Result<Civil, Error> {
    let (d, t) = text.split_once(' ').ok_or(Error::ParseUnrecognized)?;
    let n: Vec<i64> = d
        .split('-')
        .chain(t.split(':'))
        .map(|p| p.parse().map_err(|_| Error::ParseUnrecognized))
        .collect::<Result<_, _>>()?;
    n.try_into().map_err(|_| Error::ParseUnrecognized)
}

#[test]
fn serialized_text_with_too_many_parts_is_refused_without_panic() {
    let mut r = Recurrence::new();
    let status = r.parse_serialized("0:0:0:1:0:0:0*a*b*c*d*0*extra", &env(), &read);
    assert!(status.is_err());
    assert!(r.error().is_some());
}

#[test]
fn serialized_text_reads_all_parts() {
    let mut r = Recurrence::new();
    r.parse_serialized(
        "0:0:0:1:0:0:0*FD1*2040-04-13 12:34:56*2040-04-13 00:00:00*2040-04-15 23:59:59",
        &env(),
        &read,
    )
    .unwrap();
    assert_eq!(r.modifier_text(), "fd1");
    assert_eq!(r.field(Field::Anchor), Some([2040, 4, 13, 12, 34, 56]));
    assert_eq!(
        r.describe(),
        "0:0:0:1:0:0:0*fd1*2040041312:34:56*2040041300:00:00*2040041523:59:59"
    );
}

#[test]
fn garbage_arguments_give_typed_errors() {
    for text in [
        "",
        "*",
        "**",
        "junk",
        "*junk",
        "1*13:0:1:0:0:0*fd1",
        "\u{0}*\u{0}",
    ] {
        let mut r = Recurrence::new();
        assert!(r.parse_serialized(text, &env(), &read).is_err(), "{text}");
    }
}

#[test]
fn too_many_separate_arguments_are_refused() {
    let args: Vec<Arg> = ["fd1", "a", "b", "c", "1", "x"]
        .iter()
        .map(|t| Arg::Text((*t).to_owned()))
        .collect();
    let mut r = Recurrence::new();
    assert!(
        r.parse_arguments("0:0:0:1:0:0:0", &args, &env(), &read)
            .is_err()
    );
}

#[test]
fn skipped_first_argument_shifts_the_others() {
    let args = vec![
        Arg::Skipped,
        Arg::Text("2040-04-13 12:34:56".into()),
        Arg::Text("2040-04-13 00:00:00".into()),
    ];
    let mut r = Recurrence::new();
    r.parse_arguments("0:0:0:1:0:0:0", &args, &env(), &read)
        .unwrap();
    assert_eq!(r.field(Field::Anchor), None);
    assert_eq!(r.field(Field::Lower), Some([2040, 4, 13, 12, 34, 56]));
}

#[test]
fn function_arguments_without_frequency_are_refused() {
    assert!(Recurrence::from_function_arguments(&[], &env(), &read).is_err());
    assert!(Recurrence::from_function_arguments(&["junk"], &env(), &read).is_err());
    assert!(
        Recurrence::from_function_arguments(&["0:0:0:1:0:0:0", "junk"], &env(), &read).is_err()
    );
}

#[test]
fn a_new_frequency_clears_the_stored_fields() {
    let mut r = Recurrence::new();
    r.set_frequency("0:0:0:1:0:0:0", &env()).unwrap();
    r.set_field(Field::Anchor, Ok([2040, 4, 13, 0, 0, 0]))
        .unwrap();
    r.set_frequency("0:0:0:2:0:0:0", &env()).unwrap();
    assert_eq!(r.field(Field::Anchor), None);
}
