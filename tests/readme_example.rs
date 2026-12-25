//! The example in the README Status section gives the stated result.

use ricemath_datelogic::parse::parse_iso_date;
use ricemath_datelogic::settings::ShortYearRule;

#[test]
fn readme_example_week_date_is_leap_day() {
    let date = parse_iso_date("2040-W09-3", [2040, 2, 28], ShortYearRule::Window(89));
    assert_eq!(date, Ok([2040, 2, 29]));
}
