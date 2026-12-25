//! Tests of `pattern::parse_with_pattern`: a wrong input gives a typed error and no panic.

use ricemath_datelogic::Error;
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::pattern::{Failure, parse_with_pattern};
use ricemath_datelogic::settings::Context;

fn read(pattern: &str, text: &str) -> Result<i64, Failure> {
    parse_with_pattern(pattern, text, &Context::fixed(), &WordTable::english()).map(|v| v.utc)
}

#[test]
fn a_correct_pattern_reads_the_text() {
    assert_eq!(
        read("%Y-%m-%d %H:%M:%S", "2040-02-29 16:05:09"),
        Ok(2_214_144_309)
    );
}

#[test]
fn an_invalid_regular_expression_is_a_typed_error() {
    for pattern in ["(%Y", "%Y)", "[%Y", "*%Y", "%Y\\", "a{2,1}"] {
        assert_eq!(
            read(pattern, "2040"),
            Err(Failure::InvalidRegex),
            "{pattern}"
        );
    }
}

#[test]
fn values_out_of_range_are_typed_errors() {
    let invalid = Err(Failure::Error(Error::PatternInvalidDate));
    assert_eq!(read("%Y-%m-%d", "2040-13-01"), invalid);
    assert_eq!(read("%Y-%m-%d %H:%M", "2040-02-29 25:00"), invalid);
    assert_eq!(read("%Y-%j", "2039-366"), invalid);
    assert_eq!(read("%s", "99999999999999"), invalid);
}

#[test]
fn odd_input_does_not_panic() {
    for text in ["", "0", "\u{0}", "é€𝄞", &"9".repeat(5000)] {
        for pattern in [
            "%Y-%m-%d", "%s", "%o", "%Z", "%z", "%b %E", "%", "%%", "", "(a|b)*",
        ] {
            let _ = read(pattern, text);
        }
    }
}
