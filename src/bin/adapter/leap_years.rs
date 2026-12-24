//! Operations of the family `leap-years`.

use crate::outcome::{Handler, Operations};

/// The operations of this family.
pub const OPERATIONS: Operations = &[
    (
        "calendar.is-leap-year",
        super::calendar::is_leap_year as Handler,
    ),
    ("calendar.call", super::calendar::call as Handler),
];
