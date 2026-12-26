//! Part 5: recurrence, settings, zone_events and text_session functions of the C library.
use ricemath_datelogic_capi::*;
use std::ptr::{null, null_mut};

fn dt(y: i64, m: i32, d: i32, h: i32) -> rm_datelogic_datetime {
    rm_datelogic_datetime {
        year: y,
        month: m,
        day: d,
        hour: h,
        ..Default::default()
    }
}

fn settings() -> *mut rm_datelogic_settings {
    let (mut h, mut d) = (null_mut(), rm_datelogic_detail::default());
    assert_eq!(
        unsafe { rm_datelogic_settings_context_new(&mut h, &mut d) },
        0
    );
    h
}

fn text(mut f: impl FnMut(*mut u8, usize, *mut usize) -> i32) -> (i32, String) {
    let mut buf = [0u8; 256];
    let mut need = 0usize;
    let status = f(buf.as_mut_ptr(), buf.len(), &mut need);
    (
        status,
        String::from_utf8_lossy(&buf[..need.min(256)]).into_owned(),
    )
}

#[test]
fn shown_texts_match_rust() {
    let v = dt(2040, 3, 1, 7);
    let mut d = rm_datelogic_detail::default();
    let (s, t) = text(|b, c, n| unsafe { rm_datelogic_recurrence_shown(&v, b, c, n, &mut d) });
    assert_eq!((s, t.as_str()), (0, "2040-03-01 07:00:00"));
    let (s, t) = text(|b, c, n| unsafe { rm_datelogic_text_session_shown(&v, b, c, n, &mut d) });
    assert_eq!((s, t.as_str()), (0, "2040-03-01 07:00:00"));
    let (s, _) = text(|b, c, n| unsafe { rm_datelogic_recurrence_shown(null(), b, c, n, &mut d) });
    assert_eq!(s, RM_DATELOGIC_NULL_POINTER);
}

#[test]
fn frequency_functions() {
    let mut d = rm_datelogic_detail::default();
    let f = "0:0:0:1:0:0:0";
    let expect = ricemath_datelogic::recurrence::Frequency::parse(f).unwrap();
    let (s, t) = text(|b, c, n| unsafe {
        rm_datelogic_recurrence_frequency_text(f.as_ptr(), f.len(), b, c, n, &mut d)
    });
    assert_eq!((s, t), (0, expect.text()));
    let mut fixed = -1;
    let s = unsafe {
        rm_datelogic_recurrence_frequency_is_fixed_date(f.as_ptr(), f.len(), &mut fixed, &mut d)
    };
    assert_eq!((s, fixed), (0, i32::from(expect.is_fixed_date())));
    let bad = "no such frequency at all";
    assert_eq!(
        unsafe { rm_datelogic_recurrence_frequency_parse(f.as_ptr(), f.len(), &mut d) },
        0
    );
    assert_ne!(
        unsafe { rm_datelogic_recurrence_frequency_parse(bad.as_ptr(), bad.len(), &mut d) },
        0
    );
    assert_eq!(
        unsafe { rm_datelogic_recurrence_frequency_parse(null(), 0, &mut d) },
        RM_DATELOGIC_NULL_POINTER
    );
}

#[test]
fn recurrence_nth_describe_and_texts() {
    let mut d = rm_datelogic_detail::default();
    let s = settings();
    let mut r = null_mut();
    assert_eq!(
        unsafe { rm_datelogic_recurrence_recurrence_new(&mut r, &mut d) },
        0
    );
    let now = dt(2040, 1, 1, 0);
    let f = "0:0:0:1:0:0:0";
    assert_eq!(
        unsafe {
            rm_datelogic_recurrence_recurrence_set_frequency(
                r,
                s,
                &now,
                f.as_ptr(),
                f.len(),
                &mut d,
            )
        },
        0
    );
    assert_eq!(
        unsafe { rm_datelogic_recurrence_set_anchor(r, &now, &mut d) },
        0
    );
    let (st, ft) = text(|b, c, n| unsafe {
        rm_datelogic_recurrence_recurrence_frequency_text(r, b, c, n, &mut d)
    });
    assert_eq!(st, 0);
    assert!(!ft.is_empty());
    let (st, desc) =
        text(|b, c, n| unsafe { rm_datelogic_recurrence_recurrence_describe(r, b, c, n, &mut d) });
    assert_eq!(st, 0);
    assert!(!desc.is_empty());
    let (st, mods) = text(|b, c, n| unsafe {
        rm_datelogic_recurrence_recurrence_modifier_text(r, b, c, n, &mut d)
    });
    assert_eq!((st, mods.as_str()), (0, ""));
    let (mut out, mut found) = (rm_datelogic_datetime::default(), -1);
    let st = unsafe {
        rm_datelogic_recurrence_recurrence_nth(r, s, &now, 2, &mut out, &mut found, &mut d)
    };
    assert_eq!((st, found), (0, 1));
    assert_eq!((out.year, out.month, out.day), (2040, 1, 3));
    // a null handle gives a status
    let st = unsafe {
        rm_datelogic_recurrence_recurrence_nth(null(), s, &now, 0, &mut out, &mut found, &mut d)
    };
    assert_eq!(st, RM_DATELOGIC_NULL_POINTER);
    let (st, _) = text(|b, c, n| unsafe {
        rm_datelogic_recurrence_recurrence_describe(null(), b, c, n, &mut d)
    });
    assert_eq!(st, RM_DATELOGIC_NULL_POINTER);
}

#[test]
fn settings_getters_match_rust() {
    let mut d = rm_datelogic_detail::default();
    let s = settings();
    let ctx = ricemath_datelogic::settings::Context::fixed();
    let (mut a, mut b, mut c, mut e) = (-1, -1, -1, -1);
    unsafe {
        assert_eq!(
            rm_datelogic_settings_context_first_weekday(s, &mut a, &mut d),
            0
        );
        assert_eq!(rm_datelogic_settings_context_us_order(s, &mut b, &mut d), 0);
        assert_eq!(
            rm_datelogic_settings_context_all_hours(s, &mut c, &mut d),
            0
        );
        assert_eq!(
            rm_datelogic_settings_context_nearest_prefers_later(s, &mut e, &mut d),
            0
        );
    }
    assert_eq!(a, i32::from(ctx.first_weekday()));
    assert_eq!(b, i32::from(ctx.us_order()));
    assert_eq!(c, i32::from(ctx.all_hours()));
    assert_eq!(e, i32::from(ctx.nearest_prefers_later()));
    let name = "language";
    let (st, t) = text(|bf, cp, n| unsafe {
        rm_datelogic_settings_context_get(s, name.as_ptr(), name.len(), bf, cp, n, &mut d)
    });
    assert_eq!((st, t), (0, ctx.get(name).unwrap()));
    let bad = "no-such-setting";
    let (st, _) = text(|bf, cp, n| unsafe {
        rm_datelogic_settings_context_get(s, bad.as_ptr(), bad.len(), bf, cp, n, &mut d)
    });
    assert_ne!(st, 0);
    assert_eq!(
        unsafe { rm_datelogic_settings_context_first_weekday(null(), &mut a, &mut d) },
        RM_DATELOGIC_NULL_POINTER
    );
    // too small a buffer gives a status and the needed length
    let mut need = 0;
    let mut one = [0u8; 1];
    let st = unsafe {
        rm_datelogic_settings_context_get(
            s,
            name.as_ptr(),
            name.len(),
            one.as_mut_ptr(),
            1,
            &mut need,
            &mut d,
        )
    };
    assert_eq!(st, RM_DATELOGIC_BUFFER_TOO_SMALL);
    assert!(need > 1);
}

#[test]
fn zone_events_conversions() {
    let mut d = rm_datelogic_detail::default();
    let v = dt(2040, 3, 1, 7);
    let mut sec = 0;
    assert_eq!(
        unsafe { rm_datelogic_zone_events_seconds_of(&v, &mut sec, &mut d) },
        0
    );
    assert_eq!(
        Some(sec),
        ricemath_datelogic::zone_events::seconds_of([2040, 3, 1, 7, 0, 0])
    );
    let mut back = rm_datelogic_datetime::default();
    assert_eq!(
        unsafe { rm_datelogic_zone_events_fields_from(sec, &mut back, &mut d) },
        0
    );
    assert_eq!(
        (back.year, back.month, back.day, back.hour),
        (2040, 3, 1, 7)
    );
    let bad = dt(2040, 13, 1, 0);
    assert_ne!(
        unsafe { rm_datelogic_zone_events_seconds_of(&bad, &mut sec, &mut d) },
        0
    );
    assert_eq!(
        unsafe { rm_datelogic_zone_events_seconds_of(null(), &mut sec, &mut d) },
        RM_DATELOGIC_NULL_POINTER
    );
}
