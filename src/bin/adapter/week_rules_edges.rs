//! Operations of the family `week-rules-edges`.

use crate::outcome::{Handler, Operations};

/// The operations of this family.
pub const OPERATIONS: Operations = &[
    (
        "calendar.week-edge",
        super::week_rules::week_edge as Handler,
    ),
    (
        "calendar.week-setting",
        super::week_rules::week_setting as Handler,
    ),
    (
        "calendar.week-number-override",
        super::week_rules::week_number_override as Handler,
    ),
];
