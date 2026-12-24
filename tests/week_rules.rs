//! Tests of the week rules through the public API: typed errors, no panic, and the week lengths.

use ricemath_datelogic::Error;
use ricemath_datelogic::week::{WeekOneRule, WeekRules};

#[test]
fn bad_rule_names_and_weekdays_give_typed_errors() {
    for text in ["", "jan0", "jan8", "dow8", "weekone", "jan44"] {
        assert_eq!(WeekOneRule::parse(text), Err(Error::SetUnknownOption));
    }
    for first in [i64::MIN, -1, 0, 8, i64::MAX] {
        assert_eq!(
            WeekRules::new(first, WeekOneRule::FirstWeekday),
            Err(Error::SetUnknownOption)
        );
    }
}

#[test]
fn out_of_range_years_and_weeks_give_typed_errors() {
    let rules = WeekRules::default();
    for year in [i64::MIN, i64::MAX, 1_000_000_001] {
        assert!(rules.week_year_start(year).is_err());
        assert!(rules.weeks_in_year(year).is_err());
        assert!(rules.week_start(year, 1).is_err());
    }
    assert_eq!(rules.week_pair(2040, 2, 30), Err(Error::SetInvalidDate));
    assert_eq!(rules.week_start(2040, 0), Err(Error::SetInvalidArguments));
    assert_eq!(rules.week_start(2040, 54), Err(Error::SetInvalidArguments));
}

#[test]
fn every_rule_gives_a_week_year_of_52_or_53_weeks() {
    for first in 1..=7 {
        let rules = [
            WeekOneRule::FirstWeekday,
            WeekOneRule::January(1),
            WeekOneRule::January(7),
            WeekOneRule::Weekday(1),
            WeekOneRule::Weekday(7),
        ];
        for rule in rules {
            let week_rules = WeekRules::new(first, rule).unwrap();
            for year in 1900..2100 {
                let weeks = week_rules.weeks_in_year(year).unwrap();
                assert!((52..=53).contains(&weeks), "{first} {rule:?} {year}");
            }
        }
    }
}
