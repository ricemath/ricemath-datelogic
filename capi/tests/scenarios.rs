//! The scenarios of `spec/features/` through C and through Rust.
//!
//! The test reads the feature files when it runs. Each plain scenario and each row of an examples
//! table is one scenario. The first date `YYYY-MM-DD` of the scenario, with its clock when it
//! has one, goes to the C calendar functions and to the Rust calendar functions. The two results
//! must be equal, an error included. A scenario with no date is skipped, and the reason is printed.
use ricemath_datelogic::calendar;
use ricemath_datelogic_capi::*;
use std::fs;
use std::path::{Path, PathBuf};

const MINIMUM: usize = 300;
const STATUS_ERROR: i32 = 4;

fn feature_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", dir.display()))
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for p in entries {
        if p.is_dir() {
            feature_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "feature") {
            out.push(p);
        }
    }
}

/// The text of each scenario: one string for a plain scenario, one for each examples row.
fn scenarios(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut plain: Option<String> = None;
    let mut in_examples = false;
    let mut header_seen = false;
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("Scenario Outline") || t.starts_with("Scenario Template") {
            out.extend(plain.take());
            in_examples = false;
        } else if t.starts_with("Scenario") {
            out.extend(plain.take());
            plain = Some(String::new());
            in_examples = false;
        } else if t.starts_with("Examples") {
            out.extend(plain.take());
            in_examples = true;
            header_seen = false;
        } else if t.starts_with("Background") || t.starts_with("Feature") {
            out.extend(plain.take());
            in_examples = false;
        } else if in_examples && t.starts_with('|') {
            if header_seen {
                out.push(t.to_string());
            }
            header_seen = true;
        } else if let Some(p) = plain.as_mut() {
            p.push_str(t);
            p.push('\n');
        }
    }
    out.extend(plain);
    out
}

/// The first `YYYY-MM-DD` of the text and the clock `HH:MM:SS` after it, if any.
fn first_date(text: &str) -> Option<[i64; 6]> {
    let b = text.as_bytes();
    let digits = |from: usize, n: usize| -> Option<i64> {
        let s = b.get(from..from + n)?;
        if s.iter().all(u8::is_ascii_digit) {
            std::str::from_utf8(s).ok()?.parse().ok()
        } else {
            None
        }
    };
    for i in 0..b.len() {
        if i > 0 && b[i - 1].is_ascii_digit() {
            continue;
        }
        let (Some(y), Some(m), Some(d)) = (digits(i, 4), digits(i + 5, 2), digits(i + 8, 2)) else {
            continue;
        };
        if b.get(i + 4) != Some(&b'-') || b.get(i + 7) != Some(&b'-') {
            continue;
        }
        let mut clock = [0i64; 3];
        if b.get(i + 10) == Some(&b' ') {
            if let (Some(h), Some(mi), Some(s)) =
                (digits(i + 11, 2), digits(i + 14, 2), digits(i + 17, 2))
            {
                if b.get(i + 13) == Some(&b':') && b.get(i + 16) == Some(&b':') {
                    clock = [h, mi, s];
                }
            }
        }
        return Some([y, m, d, clock[0], clock[1], clock[2]]);
    }
    None
}

fn rust_status<T>(r: &ricemath_datelogic::Result<T>) -> i32 {
    if r.is_ok() { 0 } else { STATUS_ERROR }
}

/// Compares C and Rust for one date. Returns a message when they differ.
fn compare(f: [i64; 6]) -> Result<(), String> {
    let mut x = rm_datelogic_detail::default();
    let d = &mut x as *mut _;
    let [y, m, day, h, mi, s] = f;
    let mut out = 0i64;
    let r = calendar::day_number(y, m, day);
    let st = unsafe { rm_datelogic_calendar_day_number(y, m, day, &mut out, d) };
    if st != rust_status(&r) || r.as_ref().is_ok_and(|v| *v != out) {
        return Err(format!("day_number {f:?}: C {st} {out}, Rust {r:?}"));
    }
    let r = calendar::weekday(y, m, day).map(i64::from);
    let st = unsafe { rm_datelogic_calendar_weekday(y, m, day, &mut out, d) };
    if st != rust_status(&r) || r.as_ref().is_ok_and(|v| *v != out) {
        return Err(format!("weekday {f:?}: C {st} {out}, Rust {r:?}"));
    }
    let r = calendar::day_of_year(y, m, day).map(i64::from);
    let st = unsafe { rm_datelogic_calendar_day_of_year(y, m, day, &mut out, d) };
    if st != rust_status(&r) || r.as_ref().is_ok_and(|v| *v != out) {
        return Err(format!("day_of_year {f:?}: C {st} {out}, Rust {r:?}"));
    }
    let v = rm_datelogic_datetime {
        year: y,
        month: m as i32,
        day: day as i32,
        hour: h as i32,
        minute: mi as i32,
        second: s as i32,
        ..Default::default()
    };
    let r = calendar::epoch_seconds(y, m, day, h, mi, s);
    let st = unsafe { rm_datelogic_calendar_epoch_seconds(&v, &mut out, d) };
    if st != rust_status(&r) || r.as_ref().is_ok_and(|v| *v != out) {
        return Err(format!("epoch_seconds {f:?}: C {st} {out}, Rust {r:?}"));
    }
    if let Ok(secs) = r {
        let mut back = rm_datelogic_datetime::default();
        let st = unsafe { rm_datelogic_calendar_civil_from_epoch(secs, &mut back, d) };
        let rust = calendar::civil_from_epoch(secs).map_err(|e| format!("{e:?}"))?;
        let c = [
            back.year,
            back.month.into(),
            back.day.into(),
            back.hour.into(),
            back.minute.into(),
            back.second.into(),
        ];
        if st != 0 || c != rust {
            return Err(format!(
                "civil_from_epoch {secs}: C {st} {c:?}, Rust {rust:?}"
            ));
        }
    }
    Ok(())
}

/// The count rule: at least `MINIMUM` compared scenarios.
fn check_count(compared: usize, skipped: usize) -> Result<(), String> {
    if compared < MINIMUM {
        Err(format!(
            "only {compared} scenarios compared, {skipped} skipped; at least {MINIMUM} are necessary"
        ))
    } else {
        Ok(())
    }
}

#[test]
fn scenarios_through_c_equal_rust() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../spec/features");
    let mut files = Vec::new();
    feature_files(&root, &mut files);
    assert!(!files.is_empty(), "no feature files in {}", root.display());
    let (mut compared, mut skipped) = (0usize, 0usize);
    let mut failures = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).unwrap();
        for sc in scenarios(&text) {
            match first_date(&sc) {
                Some(f) => {
                    compared += 1;
                    if let Err(e) = compare(f) {
                        failures.push(format!("{}: {e}", file.display()));
                    }
                }
                None => skipped += 1,
            }
        }
    }
    println!(
        "scenarios compared: {compared}; skipped: {skipped} (reason: no date YYYY-MM-DD in the scenario)"
    );
    assert!(
        failures.is_empty(),
        "C differs from Rust:\n{}",
        failures.join("\n")
    );
    if let Err(e) = check_count(compared, skipped) {
        panic!("{e}");
    }
}

#[test]
fn count_check_fails_below_the_minimum_and_gives_both_numbers() {
    let e = check_count(299, 7).unwrap_err();
    assert!(e.contains("299") && e.contains('7'), "{e}");
    assert!(check_count(300, 0).is_ok());
}

#[test]
fn reader_finds_dates_and_rows() {
    assert_eq!(
        first_date("at 2040-02-29 16:05:09 x"),
        Some([2040, 2, 29, 16, 5, 9])
    );
    assert_eq!(first_date("on 2023-02-30"), Some([2023, 2, 30, 0, 0, 0]));
    assert_eq!(first_date("no date 12345-01-01"), None);
    let rows = scenarios(
        "Feature: x\n  Scenario Outline: o\n    Then <a>\n    Examples:\n      | a |\n      | 1 |\n      | 2 |\n  Scenario: p\n    Given 2040-01-01\n",
    );
    assert_eq!(rows.len(), 3);
}
