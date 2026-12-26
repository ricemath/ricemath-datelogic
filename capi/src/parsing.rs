//! Part 4 of the C library: parsing helpers, word tables, encodings and navigation text.
//!
//! A word table is chosen by the English name of the language (text in); a name that is not
//! available keeps the English names, as `WordTable::selected` does.

use super::*;
use ricemath_datelogic::encoding;
use ricemath_datelogic::language::WordTable;
use ricemath_datelogic::navigation;
use ricemath_datelogic::parse;
use ricemath_datelogic::parse_text;
use ricemath_datelogic::parse_text::supplied;
use ricemath_datelogic::pattern::{self, Failure};
use ricemath_datelogic::settings::ShortYearRule;

/// The reason written by `rm_datelogic_pattern_parse_with_pattern` for a pattern that is not a
/// valid regular expression.
pub const RM_DATELOGIC_PATTERN_INVALID_REGEX: i32 = -1;
/// The reason written by `rm_datelogic_pattern_parse_with_pattern` for a text that does not match.
pub const RM_DATELOGIC_PATTERN_NO_MATCH: i32 = -2;

fn short_rule(kind: i32, n: i32) -> Result<ShortYearRule, Fail> {
    let bad = || typed(Error::SetUnknownOption);
    Ok(match kind {
        0 => ShortYearRule::Window(u8::try_from(n).map_err(|_| bad())?),
        1 => ShortYearRule::PresentCentury,
        2 => ShortYearRule::Century(u8::try_from(n).map_err(|_| bad())?),
        3 => ShortYearRule::StartYear(u16::try_from(n).map_err(|_| bad())?),
        _ => return Err(bad()),
    })
}

fn table(language: *const u8, length: usize) -> Result<WordTable, Fail> {
    Ok(WordTable::selected(get_text(language, length, 0)?))
}

/// `error::Error::from_code`: writes the number of the error that has this code. An unknown
/// code gives `RM_DATELOGIC_ERROR` with reason 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_error_error_from_code(
    code: *const u8,
    code_length: usize,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let code = get_text(code, code_length, 0)?;
        let out = output(out, 2)?;
        *out = Error::from_code(code).ok_or(Fail(RM_DATELOGIC_ERROR, 0, 0))? as i32;
        Ok(())
    })
}

/// `encoding::is_known`: writes 1 or 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_encoding_is_known(
    name: *const u8,
    name_length: usize,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let name = get_text(name, name_length, 0)?;
        *output(out, 2)? = i32::from(encoding::is_known(name));
        Ok(())
    })
}

/// `encoding::decode`: writes the UTF-8 text of the bytes. A name that is not known, or bytes
/// that the encoding cannot decode, give `RM_DATELOGIC_INVALID_UTF8`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_encoding_decode(
    name: *const u8,
    name_length: usize,
    bytes: *const u8,
    bytes_length: usize,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let name = get_text(name, name_length, 0)?;
        let first = input(bytes, 2)?;
        // SAFETY: the caller gives `bytes_length` readable bytes at `bytes`.
        let raw = unsafe { std::slice::from_raw_parts(std::ptr::from_ref(first), bytes_length) };
        let text = encoding::decode(name, raw).ok_or(Fail(RM_DATELOGIC_INVALID_UTF8, 2, 0))?;
        put_text(&text, buffer, capacity, needed)
    })
}

/// `encoding::auto_candidates`: writes the names of the candidates for a language, one per line.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_encoding_auto_candidates(
    language: *const u8,
    language_length: usize,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let language = get_text(language, language_length, 0)?;
        put_text(
            &encoding::auto_candidates(language).join("\n"),
            buffer,
            capacity,
            needed,
        )
    })
}

/// `language::WordTable::month_of` on the table of a language: writes 1 to 12, or 0 when the
/// word is no month name.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_language_wordtable_month_of(
    language: *const u8,
    language_length: usize,
    word: *const u8,
    word_length: usize,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let words = table(language, language_length)?;
        let word = get_text(word, word_length, 2)?;
        *output(out, 4)? = words.month_of(word).unwrap_or(0);
        Ok(())
    })
}

/// `language::WordTable::weekday_of` on the table of a language: writes 1 (Monday) to 7, or 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_language_wordtable_weekday_of(
    language: *const u8,
    language_length: usize,
    word: *const u8,
    word_length: usize,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let words = table(language, language_length)?;
        let word = get_text(word, word_length, 2)?;
        *output(out, 4)? = words.weekday_of(word).unwrap_or(0);
        Ok(())
    })
}

/// `language::WordTable::ordinal` on the table of a language: writes the day number as the
/// language writes it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_language_wordtable_ordinal(
    language: *const u8,
    language_length: usize,
    number: i64,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let words = table(language, language_length)?;
        put_text(&words.ordinal(number), buffer, capacity, needed)
    })
}

/// `language::WordTable::to_english` on the table of a language: writes the text as English
/// words. `names` is 1 to change the month and weekday names too, 0 for the words only.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_language_wordtable_to_english(
    language: *const u8,
    language_length: usize,
    text: *const u8,
    text_length: usize,
    names: i32,
    buffer: *mut u8,
    capacity: usize,
    needed: *mut usize,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let words = table(language, language_length)?;
        let text = get_text(text, text_length, 2)?;
        let english = words.to_english(text, names != 0).map_err(typed)?;
        put_text(&english, buffer, capacity, needed)
    })
}

/// `navigation::weekday_from_text` on the table of a language: writes 1 to 7, or 0 when the
/// text names no weekday.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_navigation_weekday_from_text(
    language: *const u8,
    language_length: usize,
    text: *const u8,
    text_length: usize,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let words = table(language, language_length)?;
        let text = get_text(text, text_length, 2)?;
        *output(out, 4)? = navigation::weekday_from_text(text, &words).unwrap_or(0);
        Ok(())
    })
}

/// `navigation::utc_seconds`: writes the seconds from 1970-01-01 00:00:00 UTC of a local
/// date-time (the fields of `local`) in the named zone.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_navigation_utc_seconds(
    zone: *const u8,
    zone_length: usize,
    local: *const rm_datelogic_datetime,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let zone = get_text(zone, zone_length, 0)?;
        let v = input(local, 2)?;
        let fields = [
            v.year,
            v.month.into(),
            v.day.into(),
            v.hour.into(),
            v.minute.into(),
            v.second.into(),
        ];
        *output(out, 3)? = navigation::utc_seconds(zone, fields).map_err(typed)?;
        Ok(())
    })
}

/// `supplied::date_text_flags`: writes 2 flags (1 or 0) to `out`, an array of 2 `int32_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_supplied_date_text_flags(
    text: *const u8,
    text_length: usize,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let flags = supplied::date_text_flags(get_text(text, text_length, 0)?);
        if out.is_null() {
            return Err(Fail(RM_DATELOGIC_NULL_POINTER, 2, 0));
        }
        for (i, flag) in flags.iter().enumerate() {
            // SAFETY: the caller gives an array of 2 `int32_t` (see the header).
            unsafe { *out.add(i) = i32::from(*flag) };
        }
        Ok(())
    })
}

/// `supplied::time_text_flags`: writes 3 flags (1 or 0) to `out`, an array of 3 `int32_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_supplied_time_text_flags(
    text: *const u8,
    text_length: usize,
    out: *mut i32,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let flags = supplied::time_text_flags(get_text(text, text_length, 0)?);
        if out.is_null() {
            return Err(Fail(RM_DATELOGIC_NULL_POINTER, 2, 0));
        }
        for (i, flag) in flags.iter().enumerate() {
            // SAFETY: the caller gives an array of 3 `int32_t` (see the header).
            unsafe { *out.add(i) = i32::from(*flag) };
        }
        Ok(())
    })
}

/// `parse::short_year`: `rule_kind` 0 window of `rule_n` years, 1 present century, 2 century
/// `rule_n`, 3 hundred years from year `rule_n`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_parse_short_year(
    two_digits: i64,
    rule_kind: i32,
    rule_n: i32,
    current_year: i64,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let rule = short_rule(rule_kind, rule_n)?;
        *output(out, 4)? = parse::short_year(two_digits, rule, current_year);
        Ok(())
    })
}

/// `parse::parse_iso_date`: writes the date at 00:00:00. `today` is the present date.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_parse_parse_iso_date(
    text: *const u8,
    text_length: usize,
    today: *const rm_datelogic_datetime,
    rule_kind: i32,
    rule_n: i32,
    out: *mut rm_datelogic_datetime,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let text = get_text(text, text_length, 0)?;
        let t = input(today, 2)?;
        to_instant(t)?;
        let rule = short_rule(rule_kind, rule_n)?;
        let out = output(out, 5)?;
        let [y, m, d] = parse::parse_iso_date(text, [t.year, t.month.into(), t.day.into()], rule)
            .map_err(typed)?;
        *out = from_fields([y, m, d, 0, 0, 0]);
        Ok(())
    })
}

/// `parse_text::read_time_text`: writes hour, minute and second to `out`, an array of 3 `int64_t`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_parse_text_read_time_text(
    text: *const u8,
    text_length: usize,
    out: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let text = get_text(text, text_length, 0)?;
        let t = parse_text::read_time_text(text).map_err(typed)?;
        if out.is_null() {
            return Err(Fail(RM_DATELOGIC_NULL_POINTER, 2, 0));
        }
        // SAFETY: the caller gives an array of 3 `int64_t` (see the header).
        unsafe { std::ptr::copy_nonoverlapping(t.as_ptr(), out, 3) };
        Ok(())
    })
}

/// `pattern::parse_with_pattern`: writes the UTC seconds and the offset in seconds of the zone of
/// the text. A pattern that is no regular expression gives `RM_DATELOGIC_ERROR` with reason
/// `RM_DATELOGIC_PATTERN_INVALID_REGEX`; a text that does not match gives reason
/// `RM_DATELOGIC_PATTERN_NO_MATCH`; any other error gives the number of the error.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_datelogic_pattern_parse_with_pattern(
    handle: *const rm_datelogic_settings,
    pattern: *const u8,
    pattern_length: usize,
    text: *const u8,
    text_length: usize,
    out_utc: *mut i64,
    out_offset: *mut i64,
    detail: *mut rm_datelogic_detail,
) -> i32 {
    run(detail, || {
        let ctx = &input(handle, 0)?.ctx;
        let pattern = get_text(pattern, pattern_length, 1)?;
        let text = get_text(text, text_length, 3)?;
        let utc = output(out_utc, 5)?;
        let offset = output(out_offset, 6)?;
        let words = WordTable::selected(&ctx.get("language").unwrap_or_default());
        let value =
            pattern::parse_with_pattern(pattern, text, ctx, &words).map_err(|f| match f {
                Failure::InvalidRegex => {
                    Fail(RM_DATELOGIC_ERROR, 1, RM_DATELOGIC_PATTERN_INVALID_REGEX)
                }
                Failure::NoMatch => Fail(RM_DATELOGIC_ERROR, 3, RM_DATELOGIC_PATTERN_NO_MATCH),
                Failure::Error(e) => typed(e),
            })?;
        *utc = value.utc;
        *offset = value.offset;
        Ok(())
    })
}
