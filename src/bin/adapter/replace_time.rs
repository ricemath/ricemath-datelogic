//! Operations of the family `replace-time`: `date.replace-time` of the text profile.

use super::parsing::context;
use crate::json::Json;
use crate::outcome::{Handler, Operations, Outcome};
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::parse_text::{read_time_text, replace_time};

/// The operations of this family.
pub const OPERATIONS: Operations = &[("date.replace-time", replace as Handler)];

/// The time of a request: a list of hour, minute and second fields, or time text. `Ok(None)` is
/// a request that has no result; `Err` is a rejected request.
fn time_of(request: &Json) -> Result<Option<[i64; 3]>, String> {
    if let Some(fields) = request.get("fields").and_then(Json::as_list) {
        let mut numbers = [0_i64; 3];
        if fields.is_empty() {
            return Err("replace/invalid-time-argument".to_owned());
        }
        for (slot, field) in numbers.iter_mut().zip(fields) {
            match field {
                Json::Int(n) => *slot = *n,
                _ => return Ok(None),
            }
        }
        return Ok(Some(numbers));
    }
    let text = request
        .get("text")
        .and_then(Json::as_text)
        .ok_or("replace/invalid-time-argument")?;
    read_time_text(text)
        .map(Some)
        .map_err(|e| e.code().to_owned())
}

fn replace(request: &Json) -> Outcome {
    if request.get("profile").and_then(Json::as_text) != Some("text") {
        return Outcome::NotImplemented;
    }
    let Some(date) = request.get("date").and_then(Json::as_text) else {
        return Outcome::Rejected("replace/invalid-date-argument".to_owned());
    };
    let time = match time_of(request) {
        Ok(time) => time,
        Err(code) => return Outcome::Rejected(code),
    };
    let Some(context) = context(None) else {
        return Outcome::NotImplemented;
    };
    let result = time.and_then(|t| replace_time(date, t, &context, &WordTable::english()));
    Outcome::Value(Json::Text(result.unwrap_or_default()))
}
