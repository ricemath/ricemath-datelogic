//! The answer to one request, and the handler type.

use crate::json::Json;

/// The answer to one request.
#[allow(dead_code)] // `Value` and `Rejected` are used as soon as the first operation exists.
pub enum Outcome {
    /// The request gave a value.
    Value(Json),
    /// The request is rejected. The text is a short error code.
    Rejected(String),
    /// This version does not have the operation.
    NotImplemented,
    /// A rejection that also carries an empty `value` member, for a step that reads the member
    /// before it checks `completed`.
    RejectedWithEmptyValue(String),
}

impl Outcome {
    /// The rejection that has the code of a library error.
    #[allow(dead_code)] // The first operation uses it.
    pub fn from_error(error: ricemath_datelogic::Error) -> Self {
        Self::Rejected(error.code().to_owned())
    }

    /// The JSON form of the answer.
    pub fn into_json(self) -> Json {
        let empty_value = matches!(self, Self::RejectedWithEmptyValue(_));
        let (completed, name, member) = match self {
            Self::RejectedWithEmptyValue(code) => (false, "error", Json::Text(code)),
            Self::Value(value) => (true, "value", value),
            Self::Rejected(code) => (false, "error", Json::Text(code)),
            Self::NotImplemented => (false, "error", Json::Text("not-implemented".to_owned())),
        };
        let mut members = vec![
            ("completed".to_owned(), Json::Bool(completed)),
            (name.to_owned(), member),
        ];
        if empty_value {
            members.push(("value".to_owned(), Json::Null));
        }
        Json::Object(members)
    }
}

/// A handler answers one operation of one family.
pub type Handler = fn(&Json) -> Outcome;

/// The operations of one family: operation name and handler.
pub type Operations = &'static [(&'static str, Handler)];
