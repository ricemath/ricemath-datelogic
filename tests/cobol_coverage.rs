//! Coverage of the COBOL package: each C function of docs/language-surface.md has an entry on
//! `cobol/README.md` and a `CALL` in `cobol/tests/t_invalid.cob`. The page has no open reason such
//! as "not written yet". The tests read the files in place.

use std::collections::BTreeSet;
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

/// The C names of the second column of the table rows of the surface page.
fn surface_c_names() -> BTreeSet<String> {
    read("docs/language-surface.md")
        .lines()
        .filter(|l| l.starts_with('|'))
        .filter_map(|l| {
            l.trim_matches('|')
                .split('|')
                .nth(1)
                .map(|c| c.trim().trim_matches('`').to_string())
        })
        .filter(|c| c.starts_with("rm_datelogic_"))
        .collect()
}

#[test]
fn each_function_of_the_surface_page_is_in_cobol() {
    let readme = read("cobol/README.md");
    let invalid = read("cobol/tests/t_invalid.cob");
    let names = surface_c_names();
    assert!(
        names.len() >= 100,
        "the surface page has {} C functions",
        names.len()
    );
    for name in &names {
        let listed = readme.contains(&format!("- `{name}`:"));
        let called = invalid.contains(&format!("\"{name}\""));
        assert!(
            listed && called,
            "cobol/ has no {name} (page: {listed}, call: {called})"
        );
    }
}

#[test]
fn the_page_has_no_open_reason() {
    let readme = read("cobol/README.md").to_lowercase();
    for bad in ["not written yet", "todo", "not yet written"] {
        assert!(!readme.contains(bad), "cobol/README.md says `{bad}`");
    }
}

#[test]
fn the_page_does_not_name_a_registry() {
    let readme = read("cobol/README.md").to_lowercase();
    for bad in ["pypi", "crates.io", "npm install", "registry"] {
        assert!(!readme.contains(bad), "cobol/README.md says `{bad}`");
    }
}

#[test]
fn the_replay_needs_300_scenarios_and_each_header_function_has_a_rejected_input() {
    let header = read("capi/include/ricemath_datelogic.h");
    let invalid = read("cobol/tests/t_invalid.cob");
    let replay = read("cobol/tests/t_replay.cob");
    assert!(replay.contains("WS-COUNT < 300"));
    let in_header = header
        .lines()
        .filter(|l| l.starts_with("int32_t rm_datelogic_"))
        .count();
    let calls = invalid.matches("USING").count();
    assert_eq!(
        in_header, calls,
        "each function of the header has one rejected input"
    );
}
