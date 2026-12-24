//! Adapter between the executable specification and the library.
//!
//! It reads one JSON document from standard input, answers every request in order, and writes
//! one JSON document to standard output. `spec/PROTOCOL.md` describes both documents.

#[path = "adapter/json.rs"]
mod json;

use json::Json;
use std::io::{self, Read, Write};
use std::process::ExitCode;

/// The answer to one request.
#[allow(dead_code)] // `Value` and `Rejected` are used as soon as the first operation exists.
enum Outcome {
    /// The request gave a value.
    Value(Json),
    /// The request is rejected. The text is a short error code.
    Rejected(String),
    /// This version does not have the operation.
    NotImplemented,
}

impl Outcome {
    fn into_json(self) -> Json {
        let (completed, name, member) = match self {
            Self::Value(value) => (true, "value", value),
            Self::Rejected(code) => (false, "error", Json::Text(code)),
            Self::NotImplemented => (false, "error", Json::Text("not-implemented".to_owned())),
        };
        Json::Object(vec![
            ("completed".to_owned(), Json::Bool(completed)),
            (name.to_owned(), member),
        ])
    }
}

/// Answers one request of a family. Each operation gets one arm here.
fn answer(_family: &str, operation: &str, _request: &Json) -> Outcome {
    #[allow(clippy::match_single_binding)] // The first operation adds the second arm.
    match operation {
        _ => Outcome::NotImplemented,
    }
}

/// Answers a complete batch.
fn run(input: &str) -> Result<Json, String> {
    let batch = Json::parse(input)?;
    let family = batch
        .get("family")
        .and_then(Json::as_text)
        .ok_or("the batch has no family")?;
    let requests = batch
        .get("requests")
        .and_then(Json::as_list)
        .ok_or("the batch has no request list")?;
    let mut results = Vec::with_capacity(requests.len());
    for request in requests {
        let operation = request
            .get("op")
            .and_then(Json::as_text)
            .ok_or("a request has no operation name")?;
        results.push(answer(family, operation, request).into_json());
    }
    Ok(Json::Object(vec![(
        "results".to_owned(),
        Json::List(results),
    )]))
}

fn main() -> ExitCode {
    let mut input = String::new();
    let output = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| error.to_string())
        .and_then(|_| run(&input))
        .and_then(|results| {
            writeln!(io::stdout().lock(), "{results}").map_err(|error| error.to_string())
        });
    match output {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("datelogic-adapter: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unknown_operation_is_not_implemented() {
        let input = r#"{"family": "calendar", "requests": [{"op": "no-such-operation"}]}"#;
        assert_eq!(
            run(input).unwrap().to_string(),
            r#"{"results":[{"completed":false,"error":"not-implemented"}]}"#
        );
    }

    #[test]
    fn values_and_rejections_have_their_own_forms() {
        assert_eq!(
            Outcome::Value(Json::Int(29)).into_json().to_string(),
            r#"{"completed":true,"value":29}"#
        );
        assert_eq!(
            Outcome::Rejected("parse/empty".to_owned())
                .into_json()
                .to_string(),
            r#"{"completed":false,"error":"parse/empty"}"#
        );
    }

    #[test]
    fn a_batch_without_requests_is_an_error() {
        assert!(run(r#"{"family": "calendar"}"#).is_err());
    }
}
