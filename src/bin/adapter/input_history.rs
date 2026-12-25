//! Operations of the family `input-history`: sessions on a stored date value. The handler is
//! the one of the family `partial-parsing`.

use crate::outcome::Operations;

/// The operations of this family.
pub const OPERATIONS: Operations = super::partial_parsing::OPERATIONS;
