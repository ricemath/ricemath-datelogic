//! Adapter between the executable specification and the library.
//!
//! It reads one JSON document from standard input, answers every request in order, and writes
//! one JSON document to standard output. `spec/PROTOCOL.md` describes both documents.

#[path = "adapter/json.rs"]
mod json;

#[path = "adapter/outcome.rs"]
mod outcome;
#[path = "adapter/table.rs"]
mod table;

use json::Json;
use outcome::Outcome;
use std::io::{self, Read, Write};
use std::process::ExitCode;

/// Answers one request of a family: the table gives the handler of the operation.
fn answer(family: &str, operation: &str, request: &Json) -> Outcome {
    match table::lookup(family, operation) {
        Some(handler) => handler(request),
        None => Outcome::NotImplemented,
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
    fn the_table_has_every_family_of_the_specification() {
        let mut count = 0;
        for entry in std::fs::read_dir("spec/features").unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            assert!(table::has_family(&name), "family {name} is missing");
            let input = format!(r#"{{"family": "{name}", "requests": [{{"op": "x"}}]}}"#);
            assert_eq!(
                run(&input).unwrap().to_string(),
                r#"{"results":[{"completed":false,"error":"not-implemented"}]}"#
            );
            count += 1;
        }
        assert_eq!(count, table::FAMILIES.len());
    }

    #[test]
    fn every_error_code_of_the_library_is_answered_with_its_code() {
        for &error in ricemath_datelogic::Error::ALL {
            let json = Outcome::from_error(error).into_json().to_string();
            assert_eq!(
                json,
                format!(r#"{{"completed":false,"error":"{}"}}"#, error.code())
            );
        }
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
