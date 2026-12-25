//! Operations of the family `day-ordinal`: `calendar.call` with the function `ordinal-suffix`.

use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::Error;
use ricemath_datelogic::language::day_ordinal;

/// The operations of this family.
pub const OPERATIONS: Operations = &[("calendar.call", call as Handler)];

/// Answers one `ordinal-suffix` request.
fn call(request: &Json) -> Outcome {
    if request.get("function").and_then(Json::as_text) != Some("ordinal-suffix") {
        return Outcome::NotImplemented;
    }
    let language = request
        .get("language")
        .and_then(Json::as_text)
        .unwrap_or("English");
    let args = request.get("args").and_then(Json::as_list).unwrap_or(&[]);
    let result = match args {
        [Json::Int(day)] => day_ordinal(language, *day),
        _ => Err(Error::SetInvalidArguments),
    };
    match result {
        Ok(text) => Outcome::Value(Json::Text(text)),
        Err(error) => Outcome::from_error(error),
    }
}
