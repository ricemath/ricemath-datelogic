//! The language table, the check tool and the header.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

fn python(args: &[&str]) -> Output {
    Command::new("python3")
        .args(args)
        .current_dir(root())
        .output()
        .expect("python3")
}

fn temp_copy(name: &str, text: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rm_dl_capi_{}_{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, text).unwrap();
    path
}

fn doc() -> String {
    std::fs::read_to_string(root().join("docs/language-surface.md")).unwrap()
}

#[test]
fn every_public_function_is_a_row() {
    let out = python(&["tools/check_language_surface.py"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn a_removed_row_is_found_by_the_tool() {
    let text: String = doc()
        .lines()
        .filter(|l| !l.starts_with("| `calendar::is_leap_year` |"))
        .map(|l| format!("{l}\n"))
        .collect();
    let copy = temp_copy("language-surface.md", &text);
    let out = python(&[
        "tools/check_language_surface.py",
        "--doc",
        copy.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("calendar::is_leap_year"));
}

#[test]
fn the_header_is_the_output_of_the_generator() {
    assert!(python(&["tools/gen_capi.py", "--check"]).status.success());
    let header = std::fs::read_to_string(root().join("capi/include/ricemath_datelogic.h")).unwrap();
    let changed = header.replacen("RM_DATELOGIC_OK 0", "RM_DATELOGIC_OK 9", 1);
    assert_ne!(changed, header);
    let copy = temp_copy("ricemath_datelogic.h", &changed);
    let out = python(&["tools/gen_capi.py", "--check", copy.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn each_built_c_name_is_in_the_header() {
    let text = doc();
    assert!(!text.contains("C names that are not built yet"));
    let (table, rust_only) = text.split_once("## Rust only").unwrap();
    let header = std::fs::read_to_string(root().join("capi/include/ricemath_datelogic.h")).unwrap();
    let mut built = 0;
    for line in table.lines().filter(|l| l.starts_with("| `")) {
        let name = line.split('|').nth(2).unwrap().trim().trim_matches('`');
        assert!(name.starts_with("rm_datelogic_"), "{name}");
        built += 1;
        assert!(
            header.contains(&format!("int32_t {name}(")),
            "{name} is not in the header"
        );
    }
    assert!(built >= 15);
    assert!(rust_only.contains("| `lifecycle::Kind::name` |"));
}

#[test]
fn a_path_in_two_tables_fails_the_tool() {
    let text = doc().replace(
        "\n## Rust only\n",
        "\n## Rust only\n\n| `calendar::is_leap_year` | a second row |\n",
    );
    let copy = temp_copy("language-surface.md", &text);
    let out = python(&[
        "tools/check_language_surface.py",
        "--doc",
        copy.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("in two table rows"));
}

#[test]
fn a_c_name_that_is_not_in_the_header_fails_the_tool() {
    let dir = std::env::temp_dir().join(format!("rm_surface_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let header = std::fs::read_to_string(root().join("capi/include/ricemath_datelogic.h")).unwrap();
    let cut = header.replace(
        "int32_t rm_datelogic_working_step(",
        "int32_t rm_datelogic_gone(",
    );
    let copy = dir.join("h.h");
    std::fs::write(&copy, cut).unwrap();
    let out = python(&[
        "tools/check_language_surface.py",
        "--header",
        copy.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("rm_datelogic_working_step"));
}
