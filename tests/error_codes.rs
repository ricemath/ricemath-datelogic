//! The error codes of the library are the codes of section 1.6 of the protocol.

use ricemath_datelogic::Error;

/// The codes in the table of section 1.6, as `STAGE/REASON`.
fn protocol_codes() -> Vec<String> {
    let text = std::fs::read_to_string("spec/PROTOCOL.md").expect("protocol file");
    let section = text
        .split("### 1.6 Error codes")
        .nth(1)
        .expect("section 1.6");
    let section = section.split("\n## ").next().unwrap_or("");
    let mut codes = Vec::new();
    for line in section.lines().filter(|l| l.starts_with("| `")) {
        let cells: Vec<&str> = line.split('|').collect();
        let stage = cells[1].trim().split('`').nth(1).unwrap_or("");
        for part in cells[2].split(',') {
            if let Some(reason) = part.split('`').nth(1) {
                codes.push(format!("{stage}/{reason}"));
            }
        }
    }
    codes
}

#[test]
fn the_library_has_exactly_the_codes_of_the_protocol() {
    let protocol = protocol_codes();
    assert!(protocol.len() > 60);
    let library: Vec<&str> = Error::ALL.iter().map(|e| e.code()).collect();
    assert_eq!(library, protocol);
}

#[test]
fn an_unknown_or_malformed_code_is_not_an_error_and_does_not_panic() {
    for text in [
        "",
        "/",
        "parse",
        "parse/",
        "\u{0}",
        "parse/empty/x",
        "PARSE/EMPTY",
    ] {
        assert_eq!(Error::from_code(text), None);
    }
}
