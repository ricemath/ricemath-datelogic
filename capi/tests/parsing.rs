//! Part 4 of the C library: each function gives the result of the Rust call, and a bad input
//! gives a status.
use ricemath_datelogic::{
    encoding,
    error::Error,
    language::WordTable,
    navigation, parse, parse_text,
    parse_text::supplied,
    pattern,
    settings::{Context, ShortYearRule},
};
use ricemath_datelogic_capi::*;
use std::ptr::{null, null_mut};

type D = rm_datelogic_detail;

fn text_out(call: impl Fn(*mut u8, usize, *mut usize, *mut D) -> i32) -> (i32, String) {
    let mut d = D::default();
    let mut buf = [0u8; 512];
    let mut needed = 0usize;
    let status = call(buf.as_mut_ptr(), buf.len(), &mut needed, &mut d);
    (
        status,
        String::from_utf8_lossy(&buf[..needed.min(512)]).into_owned(),
    )
}

#[test]
fn error_from_code_matches_rust_and_rejects_unknown() {
    let mut d = D::default();
    let mut out = -1;
    let code = Error::ParseEmpty.code();
    unsafe {
        assert_eq!(
            rm_datelogic_error_error_from_code(code.as_ptr(), code.len(), &mut out, &mut d),
            0
        );
        assert_eq!(out, Error::from_code(code).unwrap() as i32);
        assert_eq!(
            rm_datelogic_error_error_from_code(b"nope".as_ptr(), 4, &mut out, &mut d),
            RM_DATELOGIC_ERROR
        );
        assert_eq!(
            rm_datelogic_error_error_from_code(null(), 0, &mut out, &mut d),
            RM_DATELOGIC_NULL_POINTER
        );
        assert_eq!(d.argument, 0);
    }
}

#[test]
fn encoding_functions_match_rust() {
    let mut d = D::default();
    let mut known = -1;
    unsafe {
        assert_eq!(
            rm_datelogic_encoding_is_known(b"latin1".as_ptr(), 6, &mut known, &mut d),
            0
        );
        assert_eq!(known, i32::from(encoding::is_known("latin1")));
        assert_eq!(
            rm_datelogic_encoding_is_known(null(), 0, &mut known, &mut d),
            RM_DATELOGIC_NULL_POINTER
        );
    }
    let bytes = [0x63u8, 0x61, 0x66, 0xE9];
    let want = encoding::decode("latin1", &bytes);
    let (status, got) = text_out(|b, c, n, d| unsafe {
        rm_datelogic_encoding_decode(
            b"latin1".as_ptr(),
            6,
            bytes.as_ptr(),
            bytes.len(),
            b,
            c,
            n,
            d,
        )
    });
    match want {
        Some(w) => assert_eq!((status, got), (0, w)),
        None => assert_eq!(status, RM_DATELOGIC_INVALID_UTF8),
    }
    let (status, _) = text_out(|b, c, n, d| unsafe {
        rm_datelogic_encoding_decode(
            b"no-such".as_ptr(),
            7,
            bytes.as_ptr(),
            bytes.len(),
            b,
            c,
            n,
            d,
        )
    });
    assert_eq!(status, RM_DATELOGIC_INVALID_UTF8);
    let (status, got) = text_out(|b, c, n, d| unsafe {
        rm_datelogic_encoding_auto_candidates(b"French".as_ptr(), 6, b, c, n, d)
    });
    assert_eq!(
        (status, got),
        (0, encoding::auto_candidates("French").join("\n"))
    );
    let (status, _) = text_out(|b, c, n, d| unsafe {
        rm_datelogic_encoding_auto_candidates(null(), 0, b, c, n, d)
    });
    assert_eq!(status, RM_DATELOGIC_NULL_POINTER);
}

#[test]
fn word_table_functions_match_rust() {
    let t = WordTable::selected("French");
    let mut d = D::default();
    let mut out = -1i64;
    unsafe {
        assert_eq!(
            rm_datelogic_language_wordtable_month_of(
                b"French".as_ptr(),
                6,
                b"mars".as_ptr(),
                4,
                &mut out,
                &mut d
            ),
            0
        );
        assert_eq!(out, t.month_of("mars").unwrap_or(0));
        assert_eq!(
            rm_datelogic_language_wordtable_month_of(
                b"French".as_ptr(),
                6,
                b"zzz".as_ptr(),
                3,
                &mut out,
                &mut d
            ),
            0
        );
        assert_eq!(out, 0);
        assert_eq!(
            rm_datelogic_language_wordtable_weekday_of(
                b"French".as_ptr(),
                6,
                b"lundi".as_ptr(),
                5,
                &mut out,
                &mut d
            ),
            0
        );
        assert_eq!(out, t.weekday_of("lundi").unwrap_or(0));
        assert_eq!(
            rm_datelogic_language_wordtable_weekday_of(
                b"French".as_ptr(),
                6,
                b"\xff".as_ptr(),
                1,
                &mut out,
                &mut d
            ),
            RM_DATELOGIC_INVALID_UTF8
        );
        assert_eq!(
            rm_datelogic_navigation_weekday_from_text(
                b"French".as_ptr(),
                6,
                b"lundi".as_ptr(),
                5,
                &mut out,
                &mut d
            ),
            0
        );
        assert_eq!(out, navigation::weekday_from_text("lundi", &t).unwrap_or(0));
        assert_eq!(
            rm_datelogic_navigation_weekday_from_text(
                null(),
                0,
                b"x".as_ptr(),
                1,
                &mut out,
                &mut d
            ),
            RM_DATELOGIC_NULL_POINTER
        );
    }
    let (status, got) = text_out(|b, c, n, d| unsafe {
        rm_datelogic_language_wordtable_ordinal(b"French".as_ptr(), 6, 1, b, c, n, d)
    });
    assert_eq!((status, got), (0, t.ordinal(1)));
    let (status, _) = text_out(|b, _c, n, d| unsafe {
        rm_datelogic_language_wordtable_ordinal(b"French".as_ptr(), 6, 1, b, 0, n, d)
    });
    assert_eq!(status, RM_DATELOGIC_BUFFER_TOO_SMALL);
    let (status, got) = text_out(|b, c, n, d| unsafe {
        rm_datelogic_language_wordtable_to_english(
            b"French".as_ptr(),
            6,
            b"1 mars".as_ptr(),
            6,
            1,
            b,
            c,
            n,
            d,
        )
    });
    assert_eq!((status, got), (0, t.to_english("1 mars", true).unwrap()));
    let (status, _) = text_out(|b, c, n, d| unsafe {
        rm_datelogic_language_wordtable_to_english(b"French".as_ptr(), 6, null(), 0, 1, b, c, n, d)
    });
    assert_eq!(status, RM_DATELOGIC_NULL_POINTER);
}

#[test]
fn zone_seconds_match_rust() {
    let local = rm_datelogic_datetime {
        year: 2024,
        month: 7,
        day: 1,
        hour: 12,
        ..Default::default()
    };
    let mut d = D::default();
    let mut out = 0i64;
    unsafe {
        let z = b"Europe/Paris";
        assert_eq!(
            rm_datelogic_navigation_utc_seconds(z.as_ptr(), z.len(), &local, &mut out, &mut d),
            0
        );
        assert_eq!(
            out,
            navigation::utc_seconds("Europe/Paris", [2024, 7, 1, 12, 0, 0]).unwrap()
        );
        let bad = b"No/Such_Zone";
        assert_ne!(
            rm_datelogic_navigation_utc_seconds(bad.as_ptr(), bad.len(), &local, &mut out, &mut d),
            0
        );
        assert_eq!(
            rm_datelogic_navigation_utc_seconds(z.as_ptr(), z.len(), null(), &mut out, &mut d),
            RM_DATELOGIC_NULL_POINTER
        );
    }
}

#[test]
fn supplied_flags_match_rust() {
    let mut d = D::default();
    let mut two = [-1i32; 2];
    let mut three = [-1i32; 3];
    unsafe {
        assert_eq!(
            rm_datelogic_supplied_date_text_flags(
                b"2024-01-02".as_ptr(),
                10,
                two.as_mut_ptr(),
                &mut d
            ),
            0
        );
        assert_eq!(two, supplied::date_text_flags("2024-01-02").map(i32::from));
        assert_eq!(
            rm_datelogic_supplied_time_text_flags(
                b"10:20:30".as_ptr(),
                8,
                three.as_mut_ptr(),
                &mut d
            ),
            0
        );
        assert_eq!(three, supplied::time_text_flags("10:20:30").map(i32::from));
        assert_eq!(
            rm_datelogic_supplied_date_text_flags(b"x".as_ptr(), 1, null_mut(), &mut d),
            RM_DATELOGIC_NULL_POINTER
        );
        assert_eq!(
            rm_datelogic_supplied_time_text_flags(b"\xff".as_ptr(), 1, three.as_mut_ptr(), &mut d),
            RM_DATELOGIC_INVALID_UTF8
        );
    }
}

#[test]
fn short_year_and_iso_date_match_rust() {
    let mut d = D::default();
    let mut out = 0i64;
    unsafe {
        assert_eq!(
            rm_datelogic_parse_short_year(24, 0, 80, 2026, &mut out, &mut d),
            0
        );
        assert_eq!(out, parse::short_year(24, ShortYearRule::Window(80), 2026));
        assert_eq!(
            rm_datelogic_parse_short_year(24, 3, 1950, 2026, &mut out, &mut d),
            0
        );
        assert_eq!(
            out,
            parse::short_year(24, ShortYearRule::StartYear(1950), 2026)
        );
        assert_eq!(
            rm_datelogic_parse_short_year(24, 9, 0, 2026, &mut out, &mut d),
            RM_DATELOGIC_ERROR
        );
        let today = rm_datelogic_datetime {
            year: 2026,
            month: 12,
            day: 26,
            ..Default::default()
        };
        let mut v = rm_datelogic_datetime::default();
        assert_eq!(
            rm_datelogic_parse_parse_iso_date(
                b"2024-02-29".as_ptr(),
                10,
                &today,
                0,
                80,
                &mut v,
                &mut d
            ),
            0
        );
        let want =
            parse::parse_iso_date("2024-02-29", [2026, 12, 26], ShortYearRule::Window(80)).unwrap();
        assert_eq!([v.year, v.month.into(), v.day.into()], want);
        assert_eq!(
            rm_datelogic_parse_parse_iso_date(
                b"2024-13-40".as_ptr(),
                10,
                &today,
                0,
                80,
                &mut v,
                &mut d
            ),
            RM_DATELOGIC_ERROR
        );
        assert_eq!(
            rm_datelogic_parse_parse_iso_date(b"x".as_ptr(), 1, null(), 0, 80, &mut v, &mut d),
            RM_DATELOGIC_NULL_POINTER
        );
    }
}

#[test]
fn read_time_text_matches_rust() {
    let mut d = D::default();
    let mut out = [0i64; 3];
    unsafe {
        assert_eq!(
            rm_datelogic_parse_text_read_time_text(b"093015".as_ptr(), 6, out.as_mut_ptr(), &mut d),
            0
        );
        assert_eq!(out, parse_text::read_time_text("093015").unwrap());
        assert_eq!(
            rm_datelogic_parse_text_read_time_text(b"abc".as_ptr(), 3, out.as_mut_ptr(), &mut d),
            RM_DATELOGIC_ERROR
        );
        assert_eq!(
            rm_datelogic_parse_text_read_time_text(b"09".as_ptr(), 2, null_mut(), &mut d),
            RM_DATELOGIC_NULL_POINTER
        );
    }
}

#[test]
fn pattern_parse_matches_rust() {
    let mut d = D::default();
    let mut h: *mut rm_datelogic_settings = null_mut();
    let (mut utc, mut off) = (0i64, 0i64);
    let ctx = Context::fixed();
    let words = WordTable::selected(&ctx.get("language").unwrap_or_default());
    let (p, t) = ("(\\d{4})-(\\d{2})-(\\d{2})", "2024-03-05");
    unsafe {
        assert_eq!(rm_datelogic_settings_context_new(&mut h, &mut d), 0);
        let s = rm_datelogic_pattern_parse_with_pattern(
            h,
            p.as_ptr(),
            p.len(),
            t.as_ptr(),
            t.len(),
            &mut utc,
            &mut off,
            &mut d,
        );
        match pattern::parse_with_pattern(p, t, &ctx, &words) {
            Ok(v) => assert_eq!((s, utc, off), (0, v.utc, v.offset)),
            Err(_) => assert_eq!(s, RM_DATELOGIC_ERROR),
        }
        let bad = "*";
        let s = rm_datelogic_pattern_parse_with_pattern(
            h,
            bad.as_ptr(),
            1,
            t.as_ptr(),
            t.len(),
            &mut utc,
            &mut off,
            &mut d,
        );
        assert_eq!(
            (s, d.reason),
            (RM_DATELOGIC_ERROR, RM_DATELOGIC_PATTERN_INVALID_REGEX)
        );
        let s = rm_datelogic_pattern_parse_with_pattern(
            null(),
            p.as_ptr(),
            p.len(),
            t.as_ptr(),
            t.len(),
            &mut utc,
            &mut off,
            &mut d,
        );
        assert_eq!(s, RM_DATELOGIC_NULL_POINTER);
        assert_eq!(rm_datelogic_settings_context_free(h, &mut d), 0);
    }
}
