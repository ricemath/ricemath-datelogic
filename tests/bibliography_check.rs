//! Tests of `tools/bibliography.py --check` on a small sample repository, and on this repository.
//! Each failure of the check has a case. The sample is written to a temporary folder.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SAMPLE_SRC: &str = "//! Sample.\n\n/// Adds one.\npub fn plus_one(x: i64) -> i64 {\n    x + 1\n}\n\n/// A sample type.\npub struct Thing;\n\nimpl Thing {\n    /// Size of the thing.\n    pub fn size(&self) -> u32 {\n        1\n    }\n}\n";
const WORKS: &str = "[brent1973]\nkind = \"book\"\nauthors = [\"Brent, R.\"]\ntitle = \"Algorithms\"\nyear = 1973\nchecked = \"no\"\n";
const METHODS: &str =
    "# Methods: sample\n\n## plus_one\n\nAdds one.\n\n## thing-size\n\nReturns 1.\n";
const FUNCTIONS: &str = "[\"sample::plus_one\"]\nkind = \"definition\"\nmethod = \"docs/methods/sample.md#plus_one\"\nrefs = []\n\n[\"sample::Thing::size\"]\nkind = \"definition\"\nmethod = \"docs/methods/sample.md#thing-size\"\nrefs = []\n";
const DEF_PLUS: &str = "kind = \"definition\"\nmethod = \"docs/methods/sample.md#plus_one\"";
const ALGO_PLUS: &str = "kind = \"algorithm\"\nmethod = \"docs/methods/sample.md#plus_one\"";

fn tool() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py")
}

struct Sample(PathBuf);

impl Sample {
    fn new(name: &str, functions: &str, gaps: &str, first: &str) -> Sample {
        let root = std::env::temp_dir().join(format!("bibliography-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        for dir in ["src", "docs/bibliography", "docs/methods"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        let put = |path: &str, text: &str| fs::write(root.join(path), text).unwrap();
        put("src/sample.rs", SAMPLE_SRC);
        put("docs/bibliography/works.toml", WORKS);
        put("docs/bibliography/functions.toml", functions);
        put("docs/methods/sample.md", METHODS);
        put("docs/missing-citations.txt", gaps);
        put("docs/bibliography/first-gaps.txt", first);
        put("README.md", "# Sample\n");
        Sample(root)
    }

    fn run(&self, flag: &str) -> (bool, String) {
        let out = Command::new("python3")
            .arg("-I")
            .arg(tool())
            .arg(flag)
            .arg("--root")
            .arg(&self.0)
            .output()
            .expect("python3 runs");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.success(), text)
    }

    /// Writes the generated files, and checks that the sample is then clean.
    fn written(&self) {
        let (ok, text) = self.run("--write");
        assert!(ok, "write failed: {text}");
        let (ok, text) = self.run("--check");
        assert!(ok, "check failed: {text}");
    }
}

impl Drop for Sample {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn failure(sample: &Sample) -> String {
    let (ok, text) = sample.run("--check");
    assert!(!ok, "the check must fail: {text}");
    text
}

#[test]
fn clean_sample_passes() {
    Sample::new("clean", FUNCTIONS, "", "").written();
}

#[test]
fn function_without_entry_fails_and_is_named() {
    let only_first = FUNCTIONS.split("\n[\"sample::Thing").next().unwrap();
    let sample = Sample::new("noentry", only_first, "", "");
    let text = failure(&sample);
    assert!(text.contains("sample::Thing::size: no entry"), "{text}");
}

#[test]
fn incomplete_function_must_be_in_gap_list() {
    let algo = FUNCTIONS.replace(DEF_PLUS, ALGO_PLUS);
    let sample = Sample::new("incomplete", &algo, "", "");
    assert!(failure(&sample).contains("sample::plus_one: is not complete"));
}

#[test]
fn gap_name_not_in_first_gaps_fails() {
    let algo = FUNCTIONS.replace(DEF_PLUS, ALGO_PLUS);
    let sample = Sample::new("firstgaps", &algo, "sample::plus_one\tno source\n", "");
    assert!(failure(&sample).contains("sample::plus_one: is a gap but not in"));
}

#[test]
fn complete_function_in_gap_list_fails() {
    let sample = Sample::new(
        "complete",
        FUNCTIONS,
        "sample::plus_one\treason\n",
        "sample::plus_one\n",
    );
    assert!(failure(&sample).contains("sample::plus_one: is complete"));
}

#[test]
fn gap_name_missing_in_src_fails() {
    let sample = Sample::new(
        "nosrc",
        FUNCTIONS,
        "sample::gone\treason\n",
        "sample::gone\n",
    );
    assert!(failure(&sample).contains("sample::gone: gap name does not exist in src/"));
}

#[test]
fn entry_name_missing_in_src_fails() {
    let more = format!("{FUNCTIONS}\n[\"sample::gone\"]\n{DEF_PLUS}\nrefs = []\n");
    let sample = Sample::new("entrygone", &more, "", "");
    assert!(failure(&sample).contains("sample::gone: not found in src/"));
}

fn with_ref(reference: &str) -> String {
    FUNCTIONS.replacen("refs = []", &format!("refs = [{reference}]"), 1)
}

#[test]
fn ref_to_unknown_work_fails() {
    let bad = with_ref(
        "{ work = \"nobody\", locator = \"p. 1\", read = \"direct\", role = \"formula\" }",
    );
    let sample = Sample::new("nowork", &bad, "", "");
    assert!(failure(&sample).contains("names work `nobody`"));
}

#[test]
fn via_without_via_key_fails() {
    let bad = with_ref(
        "{ work = \"brent1973\", locator = \"p. 1\", read = \"via\", role = \"formula\" }",
    );
    let sample = Sample::new("novia", &bad, "", "");
    assert!(failure(&sample).contains("write `via`"));
}

#[test]
fn direct_ref_without_locator_fails() {
    let bad = with_ref(
        "{ work = \"brent1973\", locator = \"missing\", read = \"direct\", role = \"formula\" }",
    );
    let sample = Sample::new("nolocator", &bad, "", "");
    assert!(failure(&sample).contains("needs a locator"));
}

#[test]
fn missing_heading_fails() {
    let bad = FUNCTIONS.replace("#plus_one", "#nothing_here");
    let sample = Sample::new("noheading", &bad, "", "");
    assert!(failure(&sample).contains("heading #nothing_here is missing"));
}

#[test]
fn edited_generated_file_fails() {
    let sample = Sample::new("drift", FUNCTIONS, "", "");
    sample.written();
    fs::write(sample.0.join("docs/pages/bibliography.md"), "changed\n").unwrap();
    assert!(failure(&sample).contains("docs/pages/bibliography.md: differs"));
}

#[test]
fn rustdoc_gets_references_and_is_stable() {
    let sample = Sample::new("rustdoc", FUNCTIONS, "", "");
    sample.written();
    let src = fs::read_to_string(sample.0.join("src/sample.rs")).unwrap();
    assert_eq!(src.matches("/// # References").count(), 2, "{src}");
    sample.written();
    let again = fs::read_to_string(sample.0.join("src/sample.rs")).unwrap();
    assert_eq!(src, again);
}

#[test]
fn this_repository_register_is_clean() {
    let out = Command::new("python3")
        .arg("-I")
        .arg(tool())
        .arg("--check")
        .output()
        .expect("python3 runs");
    let text = String::from_utf8_lossy(&out.stderr).to_string();
    assert!(out.status.success(), "{text}");
}

#[test]
fn functions_of_this_part_have_entries_and_sections() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let functions = fs::read_to_string(root.join("docs/bibliography/functions.toml")).unwrap();
    for module in [
        "arithmetic",
        "business",
        "business_arith",
        "calendar",
        "compare",
        "config",
    ] {
        assert!(
            functions.contains(&format!("[\"{module}::")),
            "{module}: no entry"
        );
        assert!(
            root.join(format!("docs/methods/{module}.md")).exists(),
            "{module}: no method file"
        );
    }
}
