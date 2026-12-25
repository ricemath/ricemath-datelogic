//! Operations of the family `partial-parsing-edges`: the session of `partial-parsing`.

use super::partial_parsing::session;
use crate::outcome::{Handler, Operations};

/// The operations of this family.
pub const OPERATIONS: Operations = &[("session", session as Handler)];
