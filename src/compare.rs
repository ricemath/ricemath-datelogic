//! Order of dates and of durations.
//!
//! A result is `-1` (first before second), `0` (equal) or `1` (first after second). A
//! comparison that cannot be made gives a typed error, never a panic.

use crate::error::{Error, Result};
use crate::interval::{Interval, Schedule};
use crate::language::WordTable;
use crate::parse_text::{Options, parse_instant};
use crate::settings::Context;
use std::cmp::Ordering;

fn sign(order: Ordering) -> i32 {
    match order {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

/// Compares two date texts as instants. Both texts are read in the local zone of `context`;
/// a text with a zone is converted to that zone first, so the order is the order on the UTC
/// time line when the local zone is UTC.
///
/// # Errors
/// The `parse` error of the first text that cannot be read, left text first.
///
/// # References
///
/// - Method: `docs/methods/compare.md#compare_texts` (definition).
/// - Sources: none needed; see the method section.
pub fn compare_texts(left: &str, right: &str, context: &Context, words: &WordTable) -> Result<i32> {
    let options = Options::default();
    let a = parse_instant(left, context, words, &options)?;
    let b = parse_instant(right, context, words, &options)?;
    Ok(sign(a.fields.cmp(&b.fields)))
}

/// Compares two collections of six fields (year, month, day, hour, minute, second) from the
/// first field to the last. The fields are not checked as a date.
///
/// # Errors
/// [`Error::SetInvalidArguments`] when a collection does not have exactly six fields.
///
/// # References
///
/// - Method: `docs/methods/compare.md#compare_fields` (definition).
/// - Sources: none needed; see the method section.
pub fn compare_fields(left: &[i64], right: &[i64]) -> Result<i32> {
    if left.len() != 6 || right.len() != 6 {
        return Err(Error::SetInvalidArguments);
    }
    Ok(sign(left.cmp(right)))
}

/// Compares the lengths of two durations.
///
/// # Errors
/// [`Error::CalculateUnusableOperand`] when the modes differ (standard and business).
///
/// # References
///
/// - Method: `docs/methods/compare.md#compare_durations` (algorithm).
/// - Sources: none needed; see the method section.
/// - Gap: algorithm set by the scenarios; the length comparison is in interval.rs; no published source
pub fn compare_durations(left: &Interval, right: &Interval, schedule: &Schedule) -> Result<i32> {
    left.compare(right, schedule)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_ordered_from_the_first_field() {
        assert_eq!(
            compare_fields(&[2040, 2, 29, 12, 34, 56], &[2039, 9, 9, 9, 9, 9]),
            Ok(1)
        );
        assert_eq!(
            compare_fields(&[1, 1, 1, 0, 0, 0], &[1, 1, 1, 0, 0, 1]),
            Ok(-1)
        );
        assert_eq!(compare_fields(&[1; 6], &[1; 6]), Ok(0));
    }

    #[test]
    fn a_wrong_number_of_fields_is_a_typed_error() {
        assert_eq!(
            compare_fields(&[1, 2], &[1; 6]),
            Err(Error::SetInvalidArguments)
        );
        assert_eq!(compare_fields(&[], &[]), Err(Error::SetInvalidArguments));
    }

    #[test]
    fn bad_text_is_a_typed_error() {
        let context = Context::fixed();
        let words = WordTable::english();
        assert_eq!(
            compare_texts("", "2040-02-29 12:00:00", &context, &words),
            Err(Error::ParseEmpty)
        );
        assert!(compare_texts("not a date", "x", &context, &words).is_err());
    }
}
