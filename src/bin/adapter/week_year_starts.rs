//! Operations of the family `week-year-starts`.

use crate::outcome::{Handler, Operations};

/// The operations of this family.
pub const OPERATIONS: Operations = &[(
    "calendar.week-start-sequence",
    super::week_rules::sequence as Handler,
)];
