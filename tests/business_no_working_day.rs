//! A calendar with no working day is refused (the day count is tested in src/business_arith.rs).

use ricemath_datelogic::business::Calendar;
use ricemath_datelogic::business_arith::add_business_in;
use ricemath_datelogic::error::Error;
use ricemath_datelogic::interval::{Interval, ParseOptions, Schedule};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::recurrence::Env;
use ricemath_datelogic::settings::{Context, RepeatRange};
use ricemath_datelogic::value::Instant;
use ricemath_datelogic::week::WeekRules;

fn all_holidays() -> Calendar {
    let env = Env {
        rules: WeekRules::default(),
        now: [2040, 2, 28, 10, 20, 30],
        range: RepeatRange::None,
        zone: None,
        work_week: Env::MONDAY_TO_FRIDAY,
        tomorrow_first: true,
        holidays: None,
        search_limit: 100,
    };
    let list = vec![("1*1-12:0:1-31:0:0:0".to_owned(), "Always".to_owned())];
    Calendar::new(&list, &Context::fixed(), &WordTable::english(), env)
}

#[test]
fn adding_or_subtracting_one_working_day_is_refused() {
    let cal = all_holidays();
    let schedule = Schedule::standard_week();
    let one = Interval::parse("1 business day", &ParseOptions::default(), &schedule).unwrap();
    let start = Instant::from_epoch_seconds(
        ricemath_datelogic::calendar::epoch_seconds(2040, 3, 2, 10, 0, 0).unwrap(),
    )
    .unwrap();
    for subtract in [false, true] {
        assert_eq!(
            add_business_in(&cal, start, &one, subtract, 32_400, &schedule),
            Err(Error::SetInvalidArguments)
        );
    }
}
