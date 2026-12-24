//! Operations of the family `week-count-edges`.

use crate::outcome::{Handler, Operations};

/// The operations of this family.
pub const OPERATIONS: Operations = &[(
    "calendar.week-count-sequence",
    super::week_rules::sequence as Handler,
)];
