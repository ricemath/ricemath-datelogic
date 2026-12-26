//! Reads of one settings handle and one recurrence handle from four threads.
use ricemath_datelogic_capi::*;
use std::ptr::null_mut;

/// A pointer that threads may share: the functions under test only read the handles.
struct Shared<T>(*mut T);
impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Shared<T> {}
// SAFETY: the test calls only read functions while no thread sets or frees the handle.
unsafe impl<T> Send for Shared<T> {}
unsafe impl<T> Sync for Shared<T> {}

fn dt(year: i64, month: i32, day: i32) -> rm_datelogic_datetime {
    rm_datelogic_datetime {
        year,
        month,
        day,
        ..Default::default()
    }
}

fn key(v: &rm_datelogic_datetime) -> [i64; 6] {
    [
        v.year,
        v.month.into(),
        v.day.into(),
        v.hour.into(),
        v.minute.into(),
        v.second.into(),
    ]
}

/// One round of reads: a parse, a business-day step, a format and the recurrence dates.
fn reads(
    s: Shared<rm_datelogic_settings>,
    r: Shared<rm_datelogic_recurrence>,
) -> (Vec<[i64; 6]>, String) {
    let mut d = rm_datelogic_detail::default();
    let (now, low, high) = (dt(2040, 2, 28), dt(2040, 3, 1), dt(2040, 3, 20));
    let mut parsed = rm_datelogic_datetime::default();
    let mut moved = rm_datelogic_datetime::default();
    let mut dates = [rm_datelogic_datetime::default(); 32];
    let (mut n, mut m) = (0usize, 0usize);
    let mut buf = [0u8; 64];
    unsafe {
        let t = "15 mars";
        assert_eq!(
            rm_datelogic_parse_parse_date_text(s.0, t.as_ptr(), t.len(), &now, &mut parsed, &mut d),
            0
        );
        assert_eq!(
            rm_datelogic_working_step(s.0, &now, 3, 0, &mut moved, &mut d),
            0
        );
        let p = "%d %B %Y";
        assert_eq!(
            rm_datelogic_format_render(
                s.0,
                &parsed,
                p.as_ptr(),
                p.len(),
                buf.as_mut_ptr(),
                64,
                &mut m,
                &mut d
            ),
            0
        );
        assert_eq!(
            rm_datelogic_recurrence_recurrence_dates(
                r.0,
                s.0,
                &now,
                &low,
                &high,
                dates.as_mut_ptr(),
                32,
                &mut n,
                &mut d
            ),
            0
        );
    }
    let mut all = vec![key(&parsed), key(&moved)];
    all.extend(dates[..n].iter().map(key));
    (all, String::from_utf8(buf[..m].to_vec()).unwrap())
}

#[test]
fn four_threads_read_the_same_as_one_thread() {
    let mut d = rm_datelogic_detail::default();
    let (mut s, mut r): (*mut rm_datelogic_settings, *mut rm_datelogic_recurrence) =
        (null_mut(), null_mut());
    let (now, anchor) = (dt(2040, 2, 28), dt(2040, 3, 1));
    unsafe {
        assert_eq!(rm_datelogic_settings_context_new(&mut s, &mut d), 0);
        assert_eq!(
            rm_datelogic_settings_set_language(s, "French".as_ptr(), 6, &mut d),
            0
        );
        assert_eq!(rm_datelogic_settings_set_date_order(s, 0, &mut d), 0);
        assert_eq!(rm_datelogic_recurrence_recurrence_new(&mut r, &mut d), 0);
        let t = "every 3 days";
        assert_eq!(
            rm_datelogic_recurrence_recurrence_set_frequency(
                r,
                s,
                &now,
                t.as_ptr(),
                t.len(),
                &mut d
            ),
            0
        );
        assert_eq!(rm_datelogic_recurrence_set_anchor(r, &anchor, &mut d), 0);
    }
    let (s, r) = (Shared(s), Shared(r));
    let alone = reads(s, r);
    assert!(alone.0.len() > 2);
    let results: Vec<_> = (0..4)
        .map(|_| std::thread::spawn(move || (0..50).map(|_| reads(s, r)).collect::<Vec<_>>()))
        .collect::<Vec<_>>()
        .into_iter()
        .map(|t| t.join().unwrap())
        .collect();
    for per_thread in results {
        for one in per_thread {
            assert_eq!(one, alone);
        }
    }
    unsafe {
        assert_eq!(rm_datelogic_recurrence_recurrence_free(r.0, &mut d), 0);
        assert_eq!(rm_datelogic_settings_context_free(s.0, &mut d), 0);
    }
}
