//! Operations of the family `week-counts`.

use crate::outcome::{Handler, Operations};

/// The operations of this family.
pub const OPERATIONS: Operations = &[
    (
        "calendar.week-counts",
        super::week_rules::week_counts as Handler,
    ),
    (
        "calendar.week-of-date",
        super::week_rules::week_of_date as Handler,
    ),
];
