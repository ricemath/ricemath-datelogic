//! Checks of `.github/workflows/release-ci.yml`: no call of another repository,
//! every action pinned to a full commit id, and all 12 platforms present.
//! When the file is missing (the crates.io package), the tests return.

use std::path::PathBuf;

fn workflow_text() -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/release-ci.yml");
    if !path.exists() {
        println!("SKIP: .github/workflows/release-ci.yml not in this package");
        return None;
    }
    Some(std::fs::read_to_string(path).expect("release-ci.yml is readable"))
}

#[test]
fn workflow_calls_no_other_repository() {
    let Some(text) = workflow_text() else { return };
    for line in text.lines() {
        assert!(
            !line.contains("uses: ricemath/"),
            "workflow calls another repository: {line}"
        );
    }
    assert!(
        !text.contains("ricemath-datelogic-wasm") && !text.contains("c-library-package"),
        "workflow names a package this repository does not have"
    );
}

#[test]
fn every_action_is_pinned_to_a_full_commit_id() {
    let Some(text) = workflow_text() else { return };
    let mut count = 0;
    for line in text.lines() {
        let trimmed = line.trim().trim_start_matches("- ").trim();
        let Some(rest) = trimmed.strip_prefix("uses:") else {
            continue;
        };
        count += 1;
        let reference = rest.split_whitespace().next().unwrap_or("");
        let (_, commit) = reference
            .rsplit_once('@')
            .unwrap_or_else(|| panic!("action without @ ref: {reference}"));
        assert!(
            commit.len() == 40 && commit.chars().all(|c| c.is_ascii_hexdigit()),
            "action not pinned to a 40-digit commit id: {reference}"
        );
    }
    assert!(count > 0, "workflow has no actions to check");
}

#[test]
fn all_twelve_platforms_are_present() {
    let Some(text) = workflow_text() else { return };
    let entries: Vec<&str> = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("- "))
        .map(str::trim)
        .collect();
    let required = [
        // native job
        "ubuntu-24.04-arm",
        "macos-15",
        "macos-15-intel",
        "windows-2025",
        "windows-11-arm",
        // musl job
        "ubuntu-24.04",
        // emulated job targets
        "i686-unknown-linux-gnu",
        "armv7-unknown-linux-gnueabihf",
        "s390x-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "powerpc64le-unknown-linux-gnu",
    ];
    let missing: Vec<&str> = required
        .iter()
        .copied()
        .filter(|platform| !entries.contains(platform))
        .collect();
    assert!(
        missing.is_empty(),
        "platforms missing from workflow: {missing:?}"
    );
    // 5 native + 2 musl (ubuntu-24.04 and ubuntu-24.04-arm) + 5 emulated targets = 12 entries.
    let listed = entries.iter().filter(|e| required.contains(e)).count();
    assert_eq!(
        listed, 12,
        "each platform entry of the native, musl and emulated jobs"
    );
}
