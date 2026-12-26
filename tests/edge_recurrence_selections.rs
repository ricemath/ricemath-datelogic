//! Recurrence rules: zero intervals before a star, and typed errors for bad input.
use ricemath_datelogic::recurrence::Frequency;

#[test]
fn zero_interval_before_the_star_means_one_step_of_that_unit() {
    assert!(Frequency::parse("0:0:0:0*12:0:0").is_ok());
    assert!(Frequency::parse("0:0:0:0:0*30:0").is_ok());
}

#[test]
fn bad_rules_give_a_typed_error_and_no_panic() {
    for text in [
        "",
        "*",
        "**",
        "0:0:0:0*12:0",
        "*10000:1:0:1:0:0:0",
        "1*13:0:1:0:0:0",
        "a*b:c",
    ] {
        assert!(Frequency::parse(text).is_err(), "{text}");
    }
}
