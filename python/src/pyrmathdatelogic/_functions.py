"""The functions of the C library, one Python function for each. Written by tools/gen_python.py; do not edit."""

from __future__ import annotations

import datetime
from collections.abc import Sequence
from typing import cast

from ._core import DateTime, DateTimeLike, Difference, DifferenceLike, call as _call, clock as _clock
from ._handles import BusinessCalendar, DateValue, Recurrence, Settings

# The calls of the C library: (kind, name, number of C arguments) and the C argument names.
SPECS: dict[str, tuple[tuple[tuple[str, str, int], ...], tuple[str, ...]]] = {
    "calendar_is_leap_year": (
        (
            ("num_in:int64_t", "year", 1),
            ("bool_out", "out", 1),
        ),
        ("year", "out", "detail"),
    ),
    "calendar_days_in_year": (
        (
            ("num_in:int64_t", "year", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("year", "out", "detail"),
    ),
    "calendar_days_in_month": (
        (
            ("num_in:int64_t", "year", 1),
            ("num_in:int64_t", "month", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("year", "month", "out", "detail"),
    ),
    "calendar_day_number": (
        (
            ("num_in:int64_t", "year", 1),
            ("num_in:int64_t", "month", 1),
            ("num_in:int64_t", "day", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("year", "month", "day", "out", "detail"),
    ),
    "calendar_date_of_day_number": (
        (
            ("num_in:int64_t", "number", 1),
            ("dt_out", "out", 1),
        ),
        ("number", "out", "detail"),
    ),
    "calendar_days_in_all_months": (
        (
            ("num_in:int64_t", "year", 1),
            ("num_out:uint32_t", "out", 1),
        ),
        ("year", "out", "detail"),
    ),
    "calendar_expand_short_year": (
        (
            ("num_in:int64_t", "two_digits", 1),
            ("num_in:int64_t", "current_year", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("two_digits", "current_year", "out", "detail"),
    ),
    "calendar_date_of_ordinal": (
        (
            ("num_in:int64_t", "year", 1),
            ("num_in:int64_t", "ordinal", 1),
            ("num_out:int64_t", "out_month", 1),
            ("num_out:int64_t", "out_day", 1),
        ),
        ("year", "ordinal", "out_month", "out_day", "detail"),
    ),
    "calendar_nth_weekday": (
        (
            ("num_in:int64_t", "year", 1),
            ("num_in:int64_t", "n", 1),
            ("num_in:int64_t", "weekday_number", 1),
            ("num_in:int64_t", "month", 1),
            ("bool_out", "out_found", 1),
            ("dt_out", "out", 1),
        ),
        ("year", "n", "weekday_number", "month", "out_found", "out", "detail"),
    ),
    "calendar_weekday": (
        (
            ("num_in:int64_t", "year", 1),
            ("num_in:int64_t", "month", 1),
            ("num_in:int64_t", "day", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("year", "month", "day", "out", "detail"),
    ),
    "calendar_epoch_seconds": (
        (
            ("dt_in", "value", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("value", "out", "detail"),
    ),
    "calendar_civil_from_epoch": (
        (
            ("num_in:int64_t", "seconds", 1),
            ("dt_out", "out", 1),
        ),
        ("seconds", "out", "detail"),
    ),
    "calendar_is_valid_date_time": (
        (
            ("dt_in", "value", 1),
            ("bool_out", "out", 1),
        ),
        ("value", "out", "detail"),
    ),
    "calendar_is_valid_clock": (
        (
            ("num_in:int64_t", "hour", 1),
            ("num_in:int64_t", "minute", 1),
            ("num_in:int64_t", "second", 1),
            ("bool_out", "out", 1),
        ),
        ("hour", "minute", "second", "out", "detail"),
    ),
    "calendar_day_of_year": (
        (
            ("num_in:int64_t", "year", 1),
            ("num_in:int64_t", "month", 1),
            ("num_in:int64_t", "day", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("year", "month", "day", "out", "detail"),
    ),
    "compare_compare_fields": (
        (
            ("ints_in", "left", 2),
            ("ints_in", "right", 2),
            ("num_out:int32_t", "out", 1),
        ),
        ("left", "left_length", "right", "right_length", "out", "detail"),
    ),
    "week_weeks_in_year": (
        (
            ("num_in:int32_t", "first_weekday", 1),
            ("num_in:int32_t", "rule_kind", 1),
            ("num_in:int32_t", "rule_n", 1),
            ("num_in:int64_t", "year", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("first_weekday", "rule_kind", "rule_n", "year", "out", "detail"),
    ),
    "week_week_pair": (
        (
            ("num_in:int32_t", "first_weekday", 1),
            ("num_in:int32_t", "rule_kind", 1),
            ("num_in:int32_t", "rule_n", 1),
            ("num_in:int64_t", "year", 1),
            ("num_in:int64_t", "month", 1),
            ("num_in:int64_t", "day", 1),
            ("num_out:int64_t", "out_week_year", 1),
            ("num_out:int64_t", "out_week", 1),
        ),
        (
            "first_weekday",
            "rule_kind",
            "rule_n",
            "year",
            "month",
            "day",
            "out_week_year",
            "out_week",
            "detail",
        ),
    ),
    "week_week_start": (
        (
            ("num_in:int32_t", "first_weekday", 1),
            ("num_in:int32_t", "rule_kind", 1),
            ("num_in:int32_t", "rule_n", 1),
            ("num_in:int64_t", "week_year", 1),
            ("num_in:int64_t", "week", 1),
            ("dt_out", "out", 1),
        ),
        ("first_weekday", "rule_kind", "rule_n", "week_year", "week", "out", "detail"),
    ),
    "arithmetic_add_fields": (
        (
            ("dt_in", "value", 1),
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "subtract", 1),
            ("dt_out", "out", 1),
        ),
        ("value", "difference", "subtract", "out", "detail"),
    ),
    "instant_parse_shown_utc": (
        (
            ("text_in", "text", 2),
            ("dt_out", "out", 1),
        ),
        ("text", "text_length", "out", "detail"),
    ),
    "instant_format_shown_utc": (
        (
            ("dt_in", "value", 1),
            ("text_out", "text", 3),
        ),
        ("value", "buffer", "capacity", "needed", "detail"),
    ),
    "settings_context_new": ((("handle_out", "settings", 1),), ("out", "detail")),
    "settings_context_free": ((("handle_in", "handle", 1),), ("handle", "detail")),
    "settings_set_language": (
        (
            ("handle_in", "handle", 1),
            ("text_in", "text", 2),
        ),
        ("handle", "text", "text_length", "detail"),
    ),
    "settings_set_date_order": (
        (
            ("handle_in", "handle", 1),
            ("num_in:int32_t", "us_order", 1),
        ),
        ("handle", "us_order", "detail"),
    ),
    "settings_context_add_holiday": (
        (
            ("handle_in", "handle", 1),
            ("text_in", "date", 2),
            ("text_in", "name", 2),
        ),
        ("handle", "date", "date_length", "name", "name_length", "detail"),
    ),
    "settings_set_working_day": (
        (
            ("handle_in", "handle", 1),
            ("num_in:int32_t", "start_seconds", 1),
            ("num_in:int32_t", "end_seconds", 1),
        ),
        ("handle", "start_seconds", "end_seconds", "detail"),
    ),
    "parse_parse_date_text": (
        (
            ("handle_in", "handle", 1),
            ("text_in", "text", 2),
            ("dt_in", "today", 1),
            ("dt_out", "out", 1),
        ),
        ("handle", "text", "text_length", "today", "out", "detail"),
    ),
    "format_render": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
            ("text_in", "pattern", 2),
            ("text_out", "text", 3),
        ),
        ("handle", "value", "pattern", "pattern_length", "buffer", "capacity", "needed", "detail"),
    ),
    "working_step": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
            ("num_in:int64_t", "days", 1),
            ("num_in:int32_t", "backward", 1),
            ("dt_out", "out", 1),
        ),
        ("handle", "value", "days", "backward", "out", "detail"),
    ),
    "recurrence_recurrence_new": ((("handle_out", "recurrence", 1),), ("out", "detail")),
    "recurrence_recurrence_free": ((("handle_in", "handle", 1),), ("handle", "detail")),
    "recurrence_recurrence_set_frequency": (
        (
            ("handle_in", "handle", 1),
            ("handle_in", "settings", 1),
            ("dt_in", "now", 1),
            ("text_in", "text", 2),
        ),
        ("handle", "settings", "now", "text", "text_length", "detail"),
    ),
    "recurrence_set_anchor": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
        ),
        ("handle", "value", "detail"),
    ),
    "recurrence_set_lower": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
        ),
        ("handle", "value", "detail"),
    ),
    "recurrence_set_upper": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
        ),
        ("handle", "value", "detail"),
    ),
    "recurrence_recurrence_dates": (
        (
            ("handle_in", "handle", 1),
            ("handle_in", "settings", 1),
            ("dt_in", "now", 1),
            ("dt_in", "low", 1),
            ("dt_in", "high", 1),
            ("dt_list_out", "dates", 3),
        ),
        ("handle", "settings", "now", "low", "high", "out", "capacity", "needed", "detail"),
    ),
    "working_is_working_time": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
            ("bool_out", "out", 1),
        ),
        ("handle", "value", "out", "detail"),
    ),
    "working_nearest": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
            ("num_in:int32_t", "later", 1),
            ("dt_out", "out", 1),
        ),
        ("handle", "value", "later", "out", "detail"),
    ),
    "business_arith_add_business_in": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "kind", 1),
            ("num_in:int32_t", "subtract", 1),
            ("num_in:int64_t", "day_start", 1),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("dt_out", "out", 1),
        ),
        (
            "handle",
            "value",
            "difference",
            "kind",
            "subtract",
            "day_start",
            "day_seconds",
            "week_days",
            "out",
            "detail",
        ),
    ),
    "business_arith_invert_business_in": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "kind", 1),
            ("num_in:int64_t", "day_start", 1),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("dt_out", "out", 1),
        ),
        ("handle", "value", "difference", "kind", "day_start", "day_seconds", "week_days", "out", "detail"),
    ),
    "edge_calendar_civil_fields": (
        (
            ("text_in", "text", 2),
            ("dt_out", "out", 1),
        ),
        ("text", "text_length", "out", "detail"),
    ),
    "edge_calendar_weekday_name": (
        (
            ("num_in:int64_t", "number", 1),
            ("text_out", "text", 3),
        ),
        ("number", "buffer", "capacity", "needed", "detail"),
    ),
    "edge_calendar_weekday_number": (
        (
            ("text_in", "name", 2),
            ("num_out:int64_t", "out", 1),
        ),
        ("name", "name_length", "out", "detail"),
    ),
    "edge_calendar_shown": (
        (
            ("dt_in", "value", 1),
            ("num_in:int32_t", "with_clock", 1),
            ("text_out", "text", 3),
        ),
        ("value", "with_clock", "buffer", "capacity", "needed", "detail"),
    ),
    "edge_calendar_ordinal_date": (
        (
            ("num_in:int64_t", "year", 1),
            ("num_in:double", "day", 1),
            ("dt_out", "out", 1),
            ("bool_out", "found", 1),
            ("bool_out", "has_fraction", 1),
        ),
        ("year", "day", "out", "found", "has_fraction", "detail"),
    ),
    "edge_calendar_numbered_day": (
        (
            ("num_in:int64_t", "number", 1),
            ("dt_out", "out", 1),
            ("bool_out", "found", 1),
        ),
        ("number", "out", "found", "detail"),
    ),
    "edge_calendar_numbered_weekday": (
        (
            ("num_in:int64_t", "year", 1),
            ("num_in:int64_t", "month", 1),
            ("num_in:int64_t", "weekday", 1),
            ("num_in:int64_t", "occurrence", 1),
            ("dt_out", "out", 1),
            ("bool_out", "found", 1),
        ),
        ("year", "month", "weekday", "occurrence", "out", "found", "detail"),
    ),
    "edge_calendar_week_text": (
        (
            ("num_in:int32_t", "first_weekday", 1),
            ("num_in:int32_t", "rule_kind", 1),
            ("num_in:int32_t", "rule_n", 1),
            ("dt_in", "value", 1),
            ("text_out", "text", 3),
        ),
        ("first_weekday", "rule_kind", "rule_n", "value", "buffer", "capacity", "needed", "detail"),
    ),
    "edge_calendar_week_start_fields": (
        (
            ("num_in:int32_t", "first_weekday", 1),
            ("num_in:int32_t", "rule_kind", 1),
            ("num_in:int32_t", "rule_n", 1),
            ("num_in:int64_t", "year", 1),
            ("num_in:int64_t", "week", 1),
            ("dt_out", "out", 1),
        ),
        ("first_weekday", "rule_kind", "rule_n", "year", "week", "out", "detail"),
    ),
    "week_weekonerule_parse": (
        (
            ("text_in", "text", 2),
            ("num_out:int32_t", "out_kind", 1),
            ("num_out:int32_t", "out_n", 1),
        ),
        ("text", "text_length", "out_kind", "out_n", "detail"),
    ),
    "week_weekrules_week_year_start_number": (
        (
            ("num_in:int32_t", "first_weekday", 1),
            ("num_in:int32_t", "rule_kind", 1),
            ("num_in:int32_t", "rule_n", 1),
            ("num_in:int64_t", "year", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("first_weekday", "rule_kind", "rule_n", "year", "out", "detail"),
    ),
    "week_weekrules_week_year_start": (
        (
            ("num_in:int32_t", "first_weekday", 1),
            ("num_in:int32_t", "rule_kind", 1),
            ("num_in:int32_t", "rule_n", 1),
            ("num_in:int64_t", "year", 1),
            ("dt_out", "out", 1),
        ),
        ("first_weekday", "rule_kind", "rule_n", "year", "out", "detail"),
    ),
    "week_weekrules_week_in_calendar_year": (
        (
            ("num_in:int32_t", "first_weekday", 1),
            ("num_in:int32_t", "rule_kind", 1),
            ("num_in:int32_t", "rule_n", 1),
            ("num_in:int64_t", "year", 1),
            ("num_in:int64_t", "month", 1),
            ("num_in:int64_t", "day", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("first_weekday", "rule_kind", "rule_n", "year", "month", "day", "out", "detail"),
    ),
    "arithmetic_add_interval": (
        (
            ("dt_in", "value", 1),
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "kind", 1),
            ("num_in:int32_t", "subtract", 1),
            ("dt_out", "out", 1),
        ),
        ("value", "difference", "kind", "subtract", "out", "detail"),
    ),
    "arithmetic_invert_interval": (
        (
            ("dt_in", "value", 1),
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "kind", 1),
            ("dt_out", "out", 1),
        ),
        ("value", "difference", "kind", "out", "detail"),
    ),
    "arithmetic_add_business": (
        (
            ("dt_in", "value", 1),
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "kind", 1),
            ("num_in:int32_t", "subtract", 1),
            ("num_in:int64_t", "day_start", 1),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("dt_out", "out", 1),
        ),
        ("value", "difference", "kind", "subtract", "day_start", "day_seconds", "week_days", "out", "detail"),
    ),
    "arithmetic_invert_business": (
        (
            ("dt_in", "value", 1),
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "kind", 1),
            ("num_in:int64_t", "day_start", 1),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("dt_out", "out", 1),
        ),
        ("value", "difference", "kind", "day_start", "day_seconds", "week_days", "out", "detail"),
    ),
    "arithmetic_calcmode_from_name": (
        (
            ("text_in", "name", 2),
            ("num_out:int32_t", "out", 1),
        ),
        ("name", "name_length", "out", "detail"),
    ),
    "arithmetic_difference": (
        (
            ("dt_in", "from", 1),
            ("dt_in", "to", 1),
            ("num_in:int32_t", "calc_mode", 1),
            ("num_in:int64_t", "day_start", 1),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("diff_out", "out", 1),
            ("num_out:int32_t", "out_mode", 1),
        ),
        ("from", "to", "calc_mode", "day_start", "day_seconds", "week_days", "out", "out_mode", "detail"),
    ),
    "arithmetic_check_size": (
        (
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "kind", 1),
        ),
        ("difference", "kind", "detail"),
    ),
    "arithmetic_range_interrupts": (
        (
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "kind", 1),
            ("num_in:int32_t", "subtract", 1),
            ("bool_out", "out", 1),
        ),
        ("difference", "kind", "subtract", "out", "detail"),
    ),
    "arithmetic_civil": (
        (
            ("text_in", "function", 2),
            ("text_in", "left", 2),
            ("text_in", "right", 2),
            ("num_in:int32_t", "subtract", 1),
            ("text_out", "text", 3),
        ),
        (
            "function",
            "function_length",
            "left",
            "left_length",
            "right",
            "right_length",
            "subtract",
            "buffer",
            "capacity",
            "needed",
            "detail",
        ),
    ),
    "compare_compare_durations": (
        (
            ("diff_in", "left", 1),
            ("diff_in", "right", 1),
            ("num_in:int32_t", "mode", 1),
            ("num_in:int32_t", "kind", 1),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("num_out:int32_t", "out", 1),
        ),
        ("left", "right", "mode", "kind", "day_seconds", "week_days", "out", "detail"),
    ),
    "compare_compare_texts": (
        (
            ("text_in", "left", 2),
            ("text_in", "right", 2),
            ("handle_in", "settings", 1),
            ("num_out:int32_t", "out", 1),
        ),
        ("left", "left_length", "right", "right_length", "settings", "out", "detail"),
    ),
    "interval_calc_from_name": (
        (
            ("text_in", "name", 2),
            ("num_out:int32_t", "out", 1),
        ),
        ("name", "name_length", "out", "detail"),
    ),
    "interval_mode_name": (
        (
            ("num_in:int32_t", "mode", 1),
            ("text_out", "text", 3),
        ),
        ("mode", "buffer", "capacity", "needed", "detail"),
    ),
    "interval_kind_name": (
        (
            ("num_in:int32_t", "kind", 1),
            ("text_out", "text", 3),
        ),
        ("kind", "buffer", "capacity", "needed", "detail"),
    ),
    "interval_kind_from_name": (
        (
            ("text_in", "name", 2),
            ("num_out:int32_t", "out", 1),
        ),
        ("name", "name_length", "out", "detail"),
    ),
    "interval_interval_field_text": (
        (
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "mode", 1),
            ("num_in:int32_t", "kind", 1),
            ("text_out", "text", 3),
        ),
        ("difference", "mode", "kind", "buffer", "capacity", "needed", "detail"),
    ),
    "interval_interval_text": (
        (
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "mode", 1),
            ("num_in:int32_t", "kind", 1),
            ("text_out", "text", 3),
        ),
        ("difference", "mode", "kind", "buffer", "capacity", "needed", "detail"),
    ),
    "interval_interval_text_carry": (
        (
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "mode", 1),
            ("num_in:int32_t", "kind", 1),
            ("text_out", "text", 3),
        ),
        ("difference", "mode", "kind", "buffer", "capacity", "needed", "detail"),
    ),
    "interval_interval_normalized": (
        (
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "mode", 1),
            ("num_in:int32_t", "kind", 1),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("diff_out", "out", 1),
        ),
        ("difference", "mode", "kind", "day_seconds", "week_days", "out", "detail"),
    ),
    "interval_interval_length_seconds": (
        (
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "mode", 1),
            ("num_in:int32_t", "kind", 1),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("difference", "mode", "kind", "day_seconds", "week_days", "out", "detail"),
    ),
    "interval_interval_convert": (
        (
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "mode", 1),
            ("num_in:int32_t", "kind", 1),
            ("num_in:int32_t", "to_kind", 1),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("diff_out", "out", 1),
            ("num_out:int32_t", "out_kind", 1),
        ),
        ("difference", "mode", "kind", "to_kind", "day_seconds", "week_days", "out", "out_kind", "detail"),
    ),
    "interval_interval_combine": (
        (
            ("diff_in", "left", 1),
            ("diff_in", "right", 1),
            ("num_in:int32_t", "mode", 1),
            ("num_in:int32_t", "kind", 1),
            ("num_in:int32_t", "subtract", 1),
            ("num_in:int32_t", "normalize", 1),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("diff_out", "out", 1),
        ),
        (
            "left",
            "right",
            "mode",
            "kind",
            "subtract",
            "normalize",
            "day_seconds",
            "week_days",
            "out",
            "detail",
        ),
    ),
    "interval_interval_compare": (
        (
            ("diff_in", "left", 1),
            ("diff_in", "right", 1),
            ("num_in:int32_t", "mode", 1),
            ("num_in:int32_t", "kind", 1),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("num_out:int32_t", "out", 1),
        ),
        ("left", "right", "mode", "kind", "day_seconds", "week_days", "out", "detail"),
    ),
    "interval_interval_render": (
        (
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "mode", 1),
            ("num_in:int32_t", "kind", 1),
            ("text_in", "pattern", 2),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("text_out", "text", 3),
        ),
        (
            "difference",
            "mode",
            "kind",
            "pattern",
            "pattern_length",
            "day_seconds",
            "week_days",
            "buffer",
            "capacity",
            "needed",
            "detail",
        ),
    ),
    "interval_interval_render_with": (
        (
            ("diff_in", "difference", 1),
            ("num_in:int32_t", "mode", 1),
            ("num_in:int32_t", "kind", 1),
            ("text_in", "pattern", 2),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("num_in:int32_t", "calc", 1),
            ("num_in:size_t", "decimals", 1),
            ("text_out", "text", 3),
        ),
        (
            "difference",
            "mode",
            "kind",
            "pattern",
            "pattern_length",
            "day_seconds",
            "week_days",
            "calc",
            "decimals",
            "buffer",
            "capacity",
            "needed",
            "detail",
        ),
    ),
    "interval_interval_parse": (
        (
            ("text_in", "text", 2),
            ("text_in", "mode_word", 2),
            ("num_in:int32_t", "no_normalize", 1),
            ("num_in:int32_t", "kind", 1),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("diff_out", "out", 1),
            ("num_out:int32_t", "out_mode", 1),
            ("num_out:int32_t", "out_kind", 1),
        ),
        (
            "text",
            "text_length",
            "mode_word",
            "mode_word_length",
            "no_normalize",
            "kind",
            "day_seconds",
            "week_days",
            "out",
            "out_mode",
            "out_kind",
            "detail",
        ),
    ),
    "interval_interval_parse_words": (
        (
            ("text_in", "text", 2),
            ("text_in", "mode_word", 2),
            ("num_in:int32_t", "no_normalize", 1),
            ("num_in:int32_t", "kind", 1),
            ("num_in:int64_t", "day_seconds", 1),
            ("num_in:int64_t", "week_days", 1),
            ("handle_in", "settings", 1),
            ("diff_out", "out", 1),
            ("num_out:int32_t", "out_mode", 1),
            ("num_out:int32_t", "out_kind", 1),
        ),
        (
            "text",
            "text_length",
            "mode_word",
            "mode_word_length",
            "no_normalize",
            "kind",
            "day_seconds",
            "week_days",
            "settings",
            "out",
            "out_mode",
            "out_kind",
            "detail",
        ),
    ),
    "date_set_datevalue_from_civil": (
        (
            ("text_in", "zone", 2),
            ("dt_in", "fields", 1),
            ("num_in:int32_t", "prefer_dst", 1),
            ("handle_out", "datevalue", 1),
        ),
        ("zone", "zone_length", "fields", "prefer_dst", "out", "detail"),
    ),
    "date_set_datevalue_from_utc": (
        (
            ("text_in", "zone", 2),
            ("num_in:int64_t", "utc", 1),
            ("handle_out", "datevalue", 1),
        ),
        ("zone", "zone_length", "utc", "out", "detail"),
    ),
    "date_set_datevalue_in_zone": (
        (
            ("handle_in", "handle", 1),
            ("text_in", "zone", 2),
            ("handle_out", "datevalue", 1),
        ),
        ("handle", "zone", "zone_length", "out", "detail"),
    ),
    "date_set_datevalue_with_field": (
        (
            ("handle_in", "handle", 1),
            ("text_in", "field", 2),
            ("num_in:int64_t", "value", 1),
            ("num_in:int32_t", "has_flag", 1),
            ("num_in:int64_t", "flag", 1),
            ("handle_out", "datevalue", 1),
        ),
        ("handle", "field", "field_length", "value", "has_flag", "flag", "out", "detail"),
    ),
    "date_set_datevalue_with_field_text": (
        (
            ("handle_in", "handle", 1),
            ("text_in", "field", 2),
            ("num_in:int64_t", "value", 1),
            ("num_in:int32_t", "has_flag", 1),
            ("num_in:int64_t", "flag", 1),
            ("handle_out", "datevalue", 1),
        ),
        ("handle", "field", "field_length", "value", "has_flag", "flag", "out", "detail"),
    ),
    "date_set_datevalue_free": ((("handle_in", "handle", 1),), ("handle", "detail")),
    "date_set_datevalue_zone": (
        (
            ("handle_in", "handle", 1),
            ("text_out", "text", 3),
        ),
        ("handle", "buffer", "capacity", "needed", "detail"),
    ),
    "date_set_datevalue_compact": (
        (
            ("handle_in", "handle", 1),
            ("text_out", "text", 3),
        ),
        ("handle", "buffer", "capacity", "needed", "detail"),
    ),
    "date_set_datevalue_fields": (
        (
            ("handle_in", "handle", 1),
            ("dt_out", "out", 1),
        ),
        ("handle", "out", "detail"),
    ),
    "date_set_datevalue_utc_fields": (
        (
            ("handle_in", "handle", 1),
            ("dt_out", "out", 1),
        ),
        ("handle", "out", "detail"),
    ),
    "date_set_datevalue_epoch_seconds": (
        (
            ("handle_in", "handle", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("handle", "out", "detail"),
    ),
    "date_set_datevalue_fields_in": (
        (
            ("handle_in", "handle", 1),
            ("text_in", "zone", 2),
            ("dt_out", "out", 1),
        ),
        ("handle", "zone", "zone_length", "out", "detail"),
    ),
    "business_calendar_new": (
        (
            ("handle_in", "settings", 1),
            ("dt_in", "now", 1),
            ("handle_out", "business_calendar", 1),
        ),
        ("settings", "now", "out", "detail"),
    ),
    "business_calendar_free": ((("handle_in", "handle", 1),), ("handle", "detail")),
    "business_calendar_hours": (
        (
            ("handle_in", "handle", 1),
            ("num_out:int64_t", "start", 1),
            ("num_out:int64_t", "end", 1),
        ),
        ("handle", "start", "end", "detail"),
    ),
    "business_calendar_len": (
        (
            ("handle_in", "handle", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("handle", "out", "detail"),
    ),
    "business_calendar_is_empty": (
        (
            ("handle_in", "handle", 1),
            ("bool_out", "out", 1),
        ),
        ("handle", "out", "detail"),
    ),
    "business_calendar_list": (
        (
            ("handle_in", "handle", 1),
            ("num_in:int64_t", "year", 1),
            ("text_out", "text", 3),
        ),
        ("handle", "year", "buffer", "capacity", "needed", "detail"),
    ),
    "business_calendar_labels_on": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
            ("text_out", "text", 3),
        ),
        ("handle", "value", "buffer", "capacity", "needed", "detail"),
    ),
    "business_calendar_is_working_day": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
            ("bool_out", "out", 1),
        ),
        ("handle", "value", "out", "detail"),
    ),
    "business_calendar_is_working_moment": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
            ("num_in:int32_t", "check_time", 1),
            ("bool_out", "out", 1),
        ),
        ("handle", "value", "check_time", "out", "detail"),
    ),
    "business_calendar_next": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
            ("num_in:uint32_t", "offset", 1),
            ("num_in:int32_t", "check_time", 1),
            ("dt_out", "out", 1),
        ),
        ("handle", "value", "offset", "check_time", "out", "detail"),
    ),
    "business_calendar_previous": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
            ("num_in:uint32_t", "offset", 1),
            ("num_in:int32_t", "check_time", 1),
            ("dt_out", "out", 1),
        ),
        ("handle", "value", "offset", "check_time", "out", "detail"),
    ),
    "business_calendar_nearest": (
        (
            ("handle_in", "handle", 1),
            ("dt_in", "value", 1),
            ("num_in:int32_t", "later", 1),
            ("dt_out", "out", 1),
        ),
        ("handle", "value", "later", "out", "detail"),
    ),
    "error_error_from_code": (
        (
            ("text_in", "code", 2),
            ("num_out:int32_t", "out", 1),
        ),
        ("code", "code_length", "out", "detail"),
    ),
    "encoding_is_known": (
        (
            ("text_in", "name", 2),
            ("bool_out", "out", 1),
        ),
        ("name", "name_length", "out", "detail"),
    ),
    "encoding_decode": (
        (
            ("text_in", "name", 2),
            ("text_in", "bytes", 2),
            ("text_out", "text", 3),
        ),
        ("name", "name_length", "bytes", "bytes_length", "buffer", "capacity", "needed", "detail"),
    ),
    "encoding_auto_candidates": (
        (
            ("text_in", "language", 2),
            ("text_out", "text", 3),
        ),
        ("language", "language_length", "buffer", "capacity", "needed", "detail"),
    ),
    "language_wordtable_month_of": (
        (
            ("text_in", "language", 2),
            ("text_in", "word", 2),
            ("num_out:int64_t", "out", 1),
        ),
        ("language", "language_length", "word", "word_length", "out", "detail"),
    ),
    "language_wordtable_weekday_of": (
        (
            ("text_in", "language", 2),
            ("text_in", "word", 2),
            ("num_out:int64_t", "out", 1),
        ),
        ("language", "language_length", "word", "word_length", "out", "detail"),
    ),
    "language_wordtable_ordinal": (
        (
            ("text_in", "language", 2),
            ("num_in:int64_t", "number", 1),
            ("text_out", "text", 3),
        ),
        ("language", "language_length", "number", "buffer", "capacity", "needed", "detail"),
    ),
    "language_wordtable_to_english": (
        (
            ("text_in", "language", 2),
            ("text_in", "text", 2),
            ("num_in:int32_t", "names", 1),
            ("text_out", "text", 3),
        ),
        (
            "language",
            "language_length",
            "text",
            "text_length",
            "names",
            "buffer",
            "capacity",
            "needed",
            "detail",
        ),
    ),
    "navigation_weekday_from_text": (
        (
            ("text_in", "language", 2),
            ("text_in", "text", 2),
            ("num_out:int64_t", "out", 1),
        ),
        ("language", "language_length", "text", "text_length", "out", "detail"),
    ),
    "navigation_utc_seconds": (
        (
            ("text_in", "zone", 2),
            ("dt_in", "local", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("zone", "zone_length", "local", "out", "detail"),
    ),
    "supplied_date_text_flags": (
        (
            ("text_in", "text", 2),
            ("num_out:int32_t", "out", 1),
        ),
        ("text", "text_length", "out", "detail"),
    ),
    "supplied_time_text_flags": (
        (
            ("text_in", "text", 2),
            ("num_out:int32_t", "out", 1),
        ),
        ("text", "text_length", "out", "detail"),
    ),
    "parse_short_year": (
        (
            ("num_in:int64_t", "two_digits", 1),
            ("num_in:int32_t", "rule_kind", 1),
            ("num_in:int32_t", "rule_n", 1),
            ("num_in:int64_t", "current_year", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("two_digits", "rule_kind", "rule_n", "current_year", "out", "detail"),
    ),
    "parse_parse_iso_date": (
        (
            ("text_in", "text", 2),
            ("dt_in", "today", 1),
            ("num_in:int32_t", "rule_kind", 1),
            ("num_in:int32_t", "rule_n", 1),
            ("dt_out", "out", 1),
        ),
        ("text", "text_length", "today", "rule_kind", "rule_n", "out", "detail"),
    ),
    "parse_text_read_time_text": (
        (
            ("text_in", "text", 2),
            ("num_out:int64_t", "out", 1),
        ),
        ("text", "text_length", "out", "detail"),
    ),
    "pattern_parse_with_pattern": (
        (
            ("handle_in", "handle", 1),
            ("text_in", "pattern", 2),
            ("text_in", "text", 2),
            ("num_out:int64_t", "out_utc", 1),
            ("num_out:int64_t", "out_offset", 1),
        ),
        ("handle", "pattern", "pattern_length", "text", "text_length", "out_utc", "out_offset", "detail"),
    ),
    "recurrence_recurrence_frequency_text": (
        (
            ("handle_in", "handle", 1),
            ("text_out", "text", 3),
        ),
        ("handle", "buffer", "capacity", "needed", "detail"),
    ),
    "recurrence_recurrence_describe": (
        (
            ("handle_in", "handle", 1),
            ("text_out", "text", 3),
        ),
        ("handle", "buffer", "capacity", "needed", "detail"),
    ),
    "recurrence_recurrence_modifier_text": (
        (
            ("handle_in", "handle", 1),
            ("text_out", "text", 3),
        ),
        ("handle", "buffer", "capacity", "needed", "detail"),
    ),
    "recurrence_recurrence_nth": (
        (
            ("handle_in", "handle", 1),
            ("handle_in", "settings", 1),
            ("dt_in", "now", 1),
            ("num_in:int64_t", "n", 1),
            ("dt_out", "out", 1),
            ("bool_out", "found", 1),
        ),
        ("handle", "settings", "now", "n", "out", "found", "detail"),
    ),
    "recurrence_frequency_parse": ((("text_in", "text", 2),), ("text", "text_length", "detail")),
    "recurrence_frequency_text": (
        (
            ("text_in", "text", 2),
            ("text_out", "text", 3),
        ),
        ("text", "text_length", "buffer", "capacity", "needed", "detail"),
    ),
    "recurrence_frequency_is_fixed_date": (
        (
            ("text_in", "text", 2),
            ("bool_out", "out", 1),
        ),
        ("text", "text_length", "out", "detail"),
    ),
    "recurrence_shown": (
        (
            ("dt_in", "value", 1),
            ("text_out", "text", 3),
        ),
        ("value", "buffer", "capacity", "needed", "detail"),
    ),
    "settings_context_get": (
        (
            ("handle_in", "handle", 1),
            ("text_in", "name", 2),
            ("text_out", "text", 3),
        ),
        ("handle", "name", "name_length", "buffer", "capacity", "needed", "detail"),
    ),
    "settings_context_first_weekday": (
        (
            ("handle_in", "handle", 1),
            ("num_out:int32_t", "out", 1),
        ),
        ("handle", "out", "detail"),
    ),
    "settings_context_us_order": (
        (
            ("handle_in", "handle", 1),
            ("bool_out", "out", 1),
        ),
        ("handle", "out", "detail"),
    ),
    "settings_context_all_hours": (
        (
            ("handle_in", "handle", 1),
            ("bool_out", "out", 1),
        ),
        ("handle", "out", "detail"),
    ),
    "settings_context_nearest_prefers_later": (
        (
            ("handle_in", "handle", 1),
            ("bool_out", "out", 1),
        ),
        ("handle", "out", "detail"),
    ),
    "zone_events_seconds_of": (
        (
            ("dt_in", "value", 1),
            ("num_out:int64_t", "out", 1),
        ),
        ("value", "out", "detail"),
    ),
    "zone_events_fields_from": (
        (
            ("num_in:int64_t", "seconds", 1),
            ("dt_out", "out", 1),
        ),
        ("seconds", "out", "detail"),
    ),
    "text_session_shown": (
        (
            ("dt_in", "value", 1),
            ("text_out", "text", 3),
        ),
        ("value", "buffer", "capacity", "needed", "detail"),
    ),
}

REASONS: tuple[str, ...] = (
    "parse/empty",
    "parse/unrecognized",
    "parse/invalid-date",
    "parse/invalid-in-zone",
    "parse/unknown-zone",
    "parse/wrong-weekday",
    "parse/weekday-not-allowed",
    "parse/two-times",
    "parse/offset-too-large",
    "parse/empty-duration",
    "parse/invalid-duration",
    "parse/non-numeric-field",
    "parse/invalid-frequency",
    "date-only/empty",
    "date-only/unrecognized",
    "date-only/invalid-date",
    "date-only/invalid-in-zone",
    "time-only/empty",
    "time-only/unrecognized",
    "time-only/invalid-date",
    "time-only/invalid-in-zone",
    "pattern/empty",
    "pattern/unrecognized",
    "pattern/invalid-date",
    "pattern/invalid-in-zone",
    "pattern/wrong-weekday",
    "pattern-error/year-twice",
    "pattern-error/month-twice",
    "pattern-error/day-twice",
    "pattern-error/hour-twice",
    "pattern-error/minute-twice",
    "pattern-error/second-twice",
    "pattern-error/weekday-twice",
    "pattern-error/meridiem-twice",
    "pattern-error/zone-twice",
    "pattern-error/iso-year-twice",
    "pattern-error/iso-week-twice",
    "pattern-error/sunday-year-twice",
    "pattern-error/sunday-week-twice",
    "pattern-error/date-incomplete",
    "pattern-error/time-incomplete",
    "pattern-error/iso-week-incomplete",
    "pattern-error/sunday-week-incomplete",
    "pattern-error/unknown-zone",
    "value/no-value",
    "convert/unknown-zone",
    "convert/invalid-in-zone",
    "set/invalid-arguments",
    "set/invalid-date",
    "set/invalid-date-argument",
    "set/invalid-time-argument",
    "set/unknown-field",
    "set/unknown-option",
    "set/unknown-mode",
    "set/non-numeric-option",
    "set/non-numeric-field",
    "calculate/unusable-operand",
    "modifiers/unknown-modifier",
    "dates/reversed-range",
    "dates/out-of-range",
    "dates/search-limit",
    "occurrence/invalid-start",
    "occurrence/invalid-end",
    "occurrence/invalid-base",
)


def calendar_is_leap_year(year: int) -> bool:
    """Call `rm_datelogic_calendar_is_leap_year`."""
    return cast("bool", _call("calendar_is_leap_year", (year,)))


def calendar_days_in_year(year: int) -> int:
    """Call `rm_datelogic_calendar_days_in_year`."""
    return cast("int", _call("calendar_days_in_year", (year,)))


def calendar_days_in_month(year: int, month: int) -> int:
    """Call `rm_datelogic_calendar_days_in_month`."""
    return cast("int", _call("calendar_days_in_month", (year, month)))


def calendar_day_number(year: int, month: int, day: int) -> int:
    """Call `rm_datelogic_calendar_day_number`."""
    return cast("int", _call("calendar_day_number", (year, month, day)))


def calendar_date_of_day_number(number: int) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_calendar_date_of_day_number`."""
    return cast("datetime.datetime | DateTime", _call("calendar_date_of_day_number", (number,)))


def calendar_days_in_all_months(year: int) -> int:
    """Call `rm_datelogic_calendar_days_in_all_months`."""
    return cast("int", _call("calendar_days_in_all_months", (year,)))


def calendar_expand_short_year(two_digits: int, current_year: int) -> int:
    """Call `rm_datelogic_calendar_expand_short_year`."""
    return cast("int", _call("calendar_expand_short_year", (two_digits, current_year)))


def calendar_date_of_ordinal(year: int, ordinal: int) -> tuple[int, int]:
    """Call `rm_datelogic_calendar_date_of_ordinal`."""
    return cast("tuple[int, int]", _call("calendar_date_of_ordinal", (year, ordinal)))


def calendar_nth_weekday(
    year: int, n: int, weekday_number: int, month: int
) -> tuple[bool, datetime.datetime | DateTime]:
    """Call `rm_datelogic_calendar_nth_weekday`."""
    return cast(
        "tuple[bool, datetime.datetime | DateTime]",
        _call("calendar_nth_weekday", (year, n, weekday_number, month)),
    )


def calendar_weekday(year: int, month: int, day: int) -> int:
    """Call `rm_datelogic_calendar_weekday`."""
    return cast("int", _call("calendar_weekday", (year, month, day)))


def calendar_epoch_seconds(value: DateTimeLike) -> int:
    """Call `rm_datelogic_calendar_epoch_seconds`."""
    return cast("int", _call("calendar_epoch_seconds", (value,)))


def calendar_civil_from_epoch(seconds: int) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_calendar_civil_from_epoch`."""
    return cast("datetime.datetime | DateTime", _call("calendar_civil_from_epoch", (seconds,)))


def calendar_is_valid_date_time(value: DateTimeLike) -> bool:
    """Call `rm_datelogic_calendar_is_valid_date_time`."""
    return cast("bool", _call("calendar_is_valid_date_time", (value,)))


def calendar_is_valid_clock(hour: int, minute: int, second: int) -> bool:
    """Call `rm_datelogic_calendar_is_valid_clock`."""
    return cast("bool", _call("calendar_is_valid_clock", (hour, minute, second)))


def calendar_day_of_year(year: int, month: int, day: int) -> int:
    """Call `rm_datelogic_calendar_day_of_year`."""
    return cast("int", _call("calendar_day_of_year", (year, month, day)))


def compare_compare_fields(left: Sequence[int], right: Sequence[int]) -> int:
    """Call `rm_datelogic_compare_compare_fields`."""
    return cast("int", _call("compare_compare_fields", (left, right)))


def week_weeks_in_year(first_weekday: int, rule_kind: int, rule_n: int, year: int) -> int:
    """Call `rm_datelogic_week_weeks_in_year`."""
    return cast("int", _call("week_weeks_in_year", (first_weekday, rule_kind, rule_n, year)))


def week_week_pair(
    first_weekday: int, rule_kind: int, rule_n: int, year: int, month: int, day: int
) -> tuple[int, int]:
    """Call `rm_datelogic_week_week_pair`."""
    return cast(
        "tuple[int, int]", _call("week_week_pair", (first_weekday, rule_kind, rule_n, year, month, day))
    )


def week_week_start(
    first_weekday: int, rule_kind: int, rule_n: int, week_year: int, week: int
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_week_week_start`."""
    return cast(
        "datetime.datetime | DateTime",
        _call("week_week_start", (first_weekday, rule_kind, rule_n, week_year, week)),
    )


def arithmetic_add_fields(
    value: DateTimeLike, difference: DifferenceLike, subtract: int
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_arithmetic_add_fields`."""
    return cast("datetime.datetime | DateTime", _call("arithmetic_add_fields", (value, difference, subtract)))


def instant_parse_shown_utc(text: str) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_instant_parse_shown_utc`."""
    return cast("datetime.datetime | DateTime", _call("instant_parse_shown_utc", (text,)))


def instant_format_shown_utc(value: DateTimeLike) -> str:
    """Call `rm_datelogic_instant_format_shown_utc`."""
    return cast("str", _call("instant_format_shown_utc", (value,)))


def settings_context_new() -> Settings:
    """Call `rm_datelogic_settings_context_new`."""
    return cast("Settings", _call("settings_context_new", ()))


def settings_context_free(handle: Settings) -> None:
    """Free the handle of the C function `rm_datelogic_settings_context_free`."""
    handle.close()


def settings_set_language(handle: Settings, text: str) -> None:
    """Call `rm_datelogic_settings_set_language`."""
    _call("settings_set_language", (handle, text))


def settings_set_date_order(handle: Settings, us_order: int) -> None:
    """Call `rm_datelogic_settings_set_date_order`."""
    _call("settings_set_date_order", (handle, us_order))


def settings_context_add_holiday(handle: Settings, date: str, name: str) -> None:
    """Call `rm_datelogic_settings_context_add_holiday`."""
    _call("settings_context_add_holiday", (handle, date, name))


def settings_set_working_day(handle: Settings, start_seconds: int, end_seconds: int) -> None:
    """Call `rm_datelogic_settings_set_working_day`."""
    _call("settings_set_working_day", (handle, start_seconds, end_seconds))


def parse_parse_date_text(
    handle: Settings, text: str, *, today: DateTimeLike | None = None
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_parse_parse_date_text`."""
    return cast("datetime.datetime | DateTime", _call("parse_parse_date_text", (handle, text, _clock(today))))


def format_render(handle: Settings, value: DateTimeLike, pattern: str) -> str:
    """Call `rm_datelogic_format_render`."""
    return cast("str", _call("format_render", (handle, value, pattern)))


def working_step(
    handle: Settings, value: DateTimeLike, days: int, backward: int
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_working_step`."""
    return cast("datetime.datetime | DateTime", _call("working_step", (handle, value, days, backward)))


def recurrence_recurrence_new() -> Recurrence:
    """Call `rm_datelogic_recurrence_recurrence_new`."""
    return cast("Recurrence", _call("recurrence_recurrence_new", ()))


def recurrence_recurrence_free(handle: Recurrence) -> None:
    """Free the handle of the C function `rm_datelogic_recurrence_recurrence_free`."""
    handle.close()


def recurrence_recurrence_set_frequency(
    handle: Recurrence, settings: Settings, text: str, *, now: DateTimeLike | None = None
) -> None:
    """Call `rm_datelogic_recurrence_recurrence_set_frequency`."""
    _call("recurrence_recurrence_set_frequency", (handle, settings, _clock(now), text))


def recurrence_set_anchor(handle: Recurrence, value: DateTimeLike) -> None:
    """Call `rm_datelogic_recurrence_set_anchor`."""
    _call("recurrence_set_anchor", (handle, value))


def recurrence_set_lower(handle: Recurrence, value: DateTimeLike) -> None:
    """Call `rm_datelogic_recurrence_set_lower`."""
    _call("recurrence_set_lower", (handle, value))


def recurrence_set_upper(handle: Recurrence, value: DateTimeLike) -> None:
    """Call `rm_datelogic_recurrence_set_upper`."""
    _call("recurrence_set_upper", (handle, value))


def recurrence_recurrence_dates(
    handle: Recurrence,
    settings: Settings,
    low: DateTimeLike,
    high: DateTimeLike,
    *,
    now: DateTimeLike | None = None,
) -> list[datetime.datetime | DateTime]:
    """Call `rm_datelogic_recurrence_recurrence_dates`."""
    return cast(
        "list[datetime.datetime | DateTime]",
        _call("recurrence_recurrence_dates", (handle, settings, _clock(now), low, high)),
    )


def working_is_working_time(handle: Settings, value: DateTimeLike) -> bool:
    """Call `rm_datelogic_working_is_working_time`."""
    return cast("bool", _call("working_is_working_time", (handle, value)))


def working_nearest(handle: Settings, value: DateTimeLike, later: int) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_working_nearest`."""
    return cast("datetime.datetime | DateTime", _call("working_nearest", (handle, value, later)))


def business_arith_add_business_in(
    handle: Settings,
    value: DateTimeLike,
    difference: DifferenceLike,
    kind: int,
    subtract: int,
    day_start: int,
    day_seconds: int,
    week_days: int,
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_business_arith_add_business_in`."""
    return cast(
        "datetime.datetime | DateTime",
        _call(
            "business_arith_add_business_in",
            (handle, value, difference, kind, subtract, day_start, day_seconds, week_days),
        ),
    )


def business_arith_invert_business_in(
    handle: Settings,
    value: DateTimeLike,
    difference: DifferenceLike,
    kind: int,
    day_start: int,
    day_seconds: int,
    week_days: int,
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_business_arith_invert_business_in`."""
    return cast(
        "datetime.datetime | DateTime",
        _call(
            "business_arith_invert_business_in",
            (handle, value, difference, kind, day_start, day_seconds, week_days),
        ),
    )


def edge_calendar_civil_fields(text: str) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_edge_calendar_civil_fields`."""
    return cast("datetime.datetime | DateTime", _call("edge_calendar_civil_fields", (text,)))


def edge_calendar_weekday_name(number: int) -> str:
    """Call `rm_datelogic_edge_calendar_weekday_name`."""
    return cast("str", _call("edge_calendar_weekday_name", (number,)))


def edge_calendar_weekday_number(name: str) -> int:
    """Call `rm_datelogic_edge_calendar_weekday_number`."""
    return cast("int", _call("edge_calendar_weekday_number", (name,)))


def edge_calendar_shown(value: DateTimeLike, with_clock: int) -> str:
    """Call `rm_datelogic_edge_calendar_shown`."""
    return cast("str", _call("edge_calendar_shown", (value, with_clock)))


def edge_calendar_ordinal_date(year: int, day: float) -> tuple[datetime.datetime | DateTime, bool, bool]:
    """Call `rm_datelogic_edge_calendar_ordinal_date`."""
    return cast(
        "tuple[datetime.datetime | DateTime, bool, bool]", _call("edge_calendar_ordinal_date", (year, day))
    )


def edge_calendar_numbered_day(number: int) -> tuple[datetime.datetime | DateTime, bool]:
    """Call `rm_datelogic_edge_calendar_numbered_day`."""
    return cast("tuple[datetime.datetime | DateTime, bool]", _call("edge_calendar_numbered_day", (number,)))


def edge_calendar_numbered_weekday(
    year: int, month: int, weekday: int, occurrence: int
) -> tuple[datetime.datetime | DateTime, bool]:
    """Call `rm_datelogic_edge_calendar_numbered_weekday`."""
    return cast(
        "tuple[datetime.datetime | DateTime, bool]",
        _call("edge_calendar_numbered_weekday", (year, month, weekday, occurrence)),
    )


def edge_calendar_week_text(first_weekday: int, rule_kind: int, rule_n: int, value: DateTimeLike) -> str:
    """Call `rm_datelogic_edge_calendar_week_text`."""
    return cast("str", _call("edge_calendar_week_text", (first_weekday, rule_kind, rule_n, value)))


def edge_calendar_week_start_fields(
    first_weekday: int, rule_kind: int, rule_n: int, year: int, week: int
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_edge_calendar_week_start_fields`."""
    return cast(
        "datetime.datetime | DateTime",
        _call("edge_calendar_week_start_fields", (first_weekday, rule_kind, rule_n, year, week)),
    )


def week_weekonerule_parse(text: str) -> tuple[int, int]:
    """Call `rm_datelogic_week_weekonerule_parse`."""
    return cast("tuple[int, int]", _call("week_weekonerule_parse", (text,)))


def week_weekrules_week_year_start_number(first_weekday: int, rule_kind: int, rule_n: int, year: int) -> int:
    """Call `rm_datelogic_week_weekrules_week_year_start_number`."""
    return cast(
        "int", _call("week_weekrules_week_year_start_number", (first_weekday, rule_kind, rule_n, year))
    )


def week_weekrules_week_year_start(
    first_weekday: int, rule_kind: int, rule_n: int, year: int
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_week_weekrules_week_year_start`."""
    return cast(
        "datetime.datetime | DateTime",
        _call("week_weekrules_week_year_start", (first_weekday, rule_kind, rule_n, year)),
    )


def week_weekrules_week_in_calendar_year(
    first_weekday: int, rule_kind: int, rule_n: int, year: int, month: int, day: int
) -> int:
    """Call `rm_datelogic_week_weekrules_week_in_calendar_year`."""
    return cast(
        "int",
        _call("week_weekrules_week_in_calendar_year", (first_weekday, rule_kind, rule_n, year, month, day)),
    )


def arithmetic_add_interval(
    value: DateTimeLike, difference: DifferenceLike, kind: int, subtract: int
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_arithmetic_add_interval`."""
    return cast(
        "datetime.datetime | DateTime", _call("arithmetic_add_interval", (value, difference, kind, subtract))
    )


def arithmetic_invert_interval(
    value: DateTimeLike, difference: DifferenceLike, kind: int
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_arithmetic_invert_interval`."""
    return cast(
        "datetime.datetime | DateTime", _call("arithmetic_invert_interval", (value, difference, kind))
    )


def arithmetic_add_business(
    value: DateTimeLike,
    difference: DifferenceLike,
    kind: int,
    subtract: int,
    day_start: int,
    day_seconds: int,
    week_days: int,
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_arithmetic_add_business`."""
    return cast(
        "datetime.datetime | DateTime",
        _call(
            "arithmetic_add_business", (value, difference, kind, subtract, day_start, day_seconds, week_days)
        ),
    )


def arithmetic_invert_business(
    value: DateTimeLike,
    difference: DifferenceLike,
    kind: int,
    day_start: int,
    day_seconds: int,
    week_days: int,
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_arithmetic_invert_business`."""
    return cast(
        "datetime.datetime | DateTime",
        _call("arithmetic_invert_business", (value, difference, kind, day_start, day_seconds, week_days)),
    )


def arithmetic_calcmode_from_name(name: str) -> int:
    """Call `rm_datelogic_arithmetic_calcmode_from_name`."""
    return cast("int", _call("arithmetic_calcmode_from_name", (name,)))


def arithmetic_difference(
    from_: DateTimeLike, to: DateTimeLike, calc_mode: int, day_start: int, day_seconds: int, week_days: int
) -> tuple[datetime.timedelta | Difference, int]:
    """Call `rm_datelogic_arithmetic_difference`."""
    return cast(
        "tuple[datetime.timedelta | Difference, int]",
        _call("arithmetic_difference", (from_, to, calc_mode, day_start, day_seconds, week_days)),
    )


def arithmetic_check_size(difference: DifferenceLike, kind: int) -> None:
    """Call `rm_datelogic_arithmetic_check_size`."""
    _call("arithmetic_check_size", (difference, kind))


def arithmetic_range_interrupts(difference: DifferenceLike, kind: int, subtract: int) -> bool:
    """Call `rm_datelogic_arithmetic_range_interrupts`."""
    return cast("bool", _call("arithmetic_range_interrupts", (difference, kind, subtract)))


def arithmetic_civil(function_name: str, left: str, right: str, subtract: int) -> str:
    """Call `rm_datelogic_arithmetic_civil`."""
    return cast("str", _call("arithmetic_civil", (function_name, left, right, subtract)))


def compare_compare_durations(
    left: DifferenceLike, right: DifferenceLike, mode: int, kind: int, day_seconds: int, week_days: int
) -> int:
    """Call `rm_datelogic_compare_compare_durations`."""
    return cast("int", _call("compare_compare_durations", (left, right, mode, kind, day_seconds, week_days)))


def compare_compare_texts(left: str, right: str, settings: Settings) -> int:
    """Call `rm_datelogic_compare_compare_texts`."""
    return cast("int", _call("compare_compare_texts", (left, right, settings)))


def interval_calc_from_name(name: str) -> int:
    """Call `rm_datelogic_interval_calc_from_name`."""
    return cast("int", _call("interval_calc_from_name", (name,)))


def interval_mode_name(mode: int) -> str:
    """Call `rm_datelogic_interval_mode_name`."""
    return cast("str", _call("interval_mode_name", (mode,)))


def interval_kind_name(kind: int) -> str:
    """Call `rm_datelogic_interval_kind_name`."""
    return cast("str", _call("interval_kind_name", (kind,)))


def interval_kind_from_name(name: str) -> int:
    """Call `rm_datelogic_interval_kind_from_name`."""
    return cast("int", _call("interval_kind_from_name", (name,)))


def interval_interval_field_text(difference: DifferenceLike, mode: int, kind: int) -> str:
    """Call `rm_datelogic_interval_interval_field_text`."""
    return cast("str", _call("interval_interval_field_text", (difference, mode, kind)))


def interval_interval_text(difference: DifferenceLike, mode: int, kind: int) -> str:
    """Call `rm_datelogic_interval_interval_text`."""
    return cast("str", _call("interval_interval_text", (difference, mode, kind)))


def interval_interval_text_carry(difference: DifferenceLike, mode: int, kind: int) -> str:
    """Call `rm_datelogic_interval_interval_text_carry`."""
    return cast("str", _call("interval_interval_text_carry", (difference, mode, kind)))


def interval_interval_normalized(
    difference: DifferenceLike, mode: int, kind: int, day_seconds: int, week_days: int
) -> datetime.timedelta | Difference:
    """Call `rm_datelogic_interval_interval_normalized`."""
    return cast(
        "datetime.timedelta | Difference",
        _call("interval_interval_normalized", (difference, mode, kind, day_seconds, week_days)),
    )


def interval_interval_length_seconds(
    difference: DifferenceLike, mode: int, kind: int, day_seconds: int, week_days: int
) -> int:
    """Call `rm_datelogic_interval_interval_length_seconds`."""
    return cast(
        "int", _call("interval_interval_length_seconds", (difference, mode, kind, day_seconds, week_days))
    )


def interval_interval_convert(
    difference: DifferenceLike, mode: int, kind: int, to_kind: int, day_seconds: int, week_days: int
) -> tuple[datetime.timedelta | Difference, int]:
    """Call `rm_datelogic_interval_interval_convert`."""
    return cast(
        "tuple[datetime.timedelta | Difference, int]",
        _call("interval_interval_convert", (difference, mode, kind, to_kind, day_seconds, week_days)),
    )


def interval_interval_combine(
    left: DifferenceLike,
    right: DifferenceLike,
    mode: int,
    kind: int,
    subtract: int,
    normalize: int,
    day_seconds: int,
    week_days: int,
) -> datetime.timedelta | Difference:
    """Call `rm_datelogic_interval_interval_combine`."""
    return cast(
        "datetime.timedelta | Difference",
        _call(
            "interval_interval_combine",
            (left, right, mode, kind, subtract, normalize, day_seconds, week_days),
        ),
    )


def interval_interval_compare(
    left: DifferenceLike, right: DifferenceLike, mode: int, kind: int, day_seconds: int, week_days: int
) -> int:
    """Call `rm_datelogic_interval_interval_compare`."""
    return cast("int", _call("interval_interval_compare", (left, right, mode, kind, day_seconds, week_days)))


def interval_interval_render(
    difference: DifferenceLike, mode: int, kind: int, pattern: str, day_seconds: int, week_days: int
) -> str:
    """Call `rm_datelogic_interval_interval_render`."""
    return cast(
        "str", _call("interval_interval_render", (difference, mode, kind, pattern, day_seconds, week_days))
    )


def interval_interval_render_with(
    difference: DifferenceLike,
    mode: int,
    kind: int,
    pattern: str,
    day_seconds: int,
    week_days: int,
    calc: int,
    decimals: int,
) -> str:
    """Call `rm_datelogic_interval_interval_render_with`."""
    return cast(
        "str",
        _call(
            "interval_interval_render_with",
            (difference, mode, kind, pattern, day_seconds, week_days, calc, decimals),
        ),
    )


def interval_interval_parse(
    text: str, mode_word: str, no_normalize: int, kind: int, day_seconds: int, week_days: int
) -> tuple[datetime.timedelta | Difference, int, int]:
    """Call `rm_datelogic_interval_interval_parse`."""
    return cast(
        "tuple[datetime.timedelta | Difference, int, int]",
        _call("interval_interval_parse", (text, mode_word, no_normalize, kind, day_seconds, week_days)),
    )


def interval_interval_parse_words(
    text: str,
    mode_word: str,
    no_normalize: int,
    kind: int,
    day_seconds: int,
    week_days: int,
    settings: Settings,
) -> tuple[datetime.timedelta | Difference, int, int]:
    """Call `rm_datelogic_interval_interval_parse_words`."""
    return cast(
        "tuple[datetime.timedelta | Difference, int, int]",
        _call(
            "interval_interval_parse_words",
            (text, mode_word, no_normalize, kind, day_seconds, week_days, settings),
        ),
    )


def date_set_datevalue_from_civil(zone: str, fields: DateTimeLike, prefer_dst: int) -> DateValue:
    """Call `rm_datelogic_date_set_datevalue_from_civil`."""
    return cast("DateValue", _call("date_set_datevalue_from_civil", (zone, fields, prefer_dst)))


def date_set_datevalue_from_utc(zone: str, utc: int) -> DateValue:
    """Call `rm_datelogic_date_set_datevalue_from_utc`."""
    return cast("DateValue", _call("date_set_datevalue_from_utc", (zone, utc)))


def date_set_datevalue_in_zone(handle: DateValue, zone: str) -> DateValue:
    """Call `rm_datelogic_date_set_datevalue_in_zone`."""
    return cast("DateValue", _call("date_set_datevalue_in_zone", (handle, zone)))


def date_set_datevalue_with_field(
    handle: DateValue, field: str, value: int, has_flag: int, flag: int
) -> DateValue:
    """Call `rm_datelogic_date_set_datevalue_with_field`."""
    return cast("DateValue", _call("date_set_datevalue_with_field", (handle, field, value, has_flag, flag)))


def date_set_datevalue_with_field_text(
    handle: DateValue, field: str, value: int, has_flag: int, flag: int
) -> DateValue:
    """Call `rm_datelogic_date_set_datevalue_with_field_text`."""
    return cast(
        "DateValue", _call("date_set_datevalue_with_field_text", (handle, field, value, has_flag, flag))
    )


def date_set_datevalue_free(handle: DateValue) -> None:
    """Free the handle of the C function `rm_datelogic_date_set_datevalue_free`."""
    handle.close()


def date_set_datevalue_zone(handle: DateValue) -> str:
    """Call `rm_datelogic_date_set_datevalue_zone`."""
    return cast("str", _call("date_set_datevalue_zone", (handle,)))


def date_set_datevalue_compact(handle: DateValue) -> str:
    """Call `rm_datelogic_date_set_datevalue_compact`."""
    return cast("str", _call("date_set_datevalue_compact", (handle,)))


def date_set_datevalue_fields(handle: DateValue) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_date_set_datevalue_fields`."""
    return cast("datetime.datetime | DateTime", _call("date_set_datevalue_fields", (handle,)))


def date_set_datevalue_utc_fields(handle: DateValue) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_date_set_datevalue_utc_fields`."""
    return cast("datetime.datetime | DateTime", _call("date_set_datevalue_utc_fields", (handle,)))


def date_set_datevalue_epoch_seconds(handle: DateValue) -> int:
    """Call `rm_datelogic_date_set_datevalue_epoch_seconds`."""
    return cast("int", _call("date_set_datevalue_epoch_seconds", (handle,)))


def date_set_datevalue_fields_in(handle: DateValue, zone: str) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_date_set_datevalue_fields_in`."""
    return cast("datetime.datetime | DateTime", _call("date_set_datevalue_fields_in", (handle, zone)))


def business_calendar_new(settings: Settings, *, now: DateTimeLike | None = None) -> BusinessCalendar:
    """Call `rm_datelogic_business_calendar_new`."""
    return cast("BusinessCalendar", _call("business_calendar_new", (settings, _clock(now))))


def business_calendar_free(handle: BusinessCalendar) -> None:
    """Free the handle of the C function `rm_datelogic_business_calendar_free`."""
    handle.close()


def business_calendar_hours(handle: BusinessCalendar) -> tuple[int, int]:
    """Call `rm_datelogic_business_calendar_hours`."""
    return cast("tuple[int, int]", _call("business_calendar_hours", (handle,)))


def business_calendar_len(handle: BusinessCalendar) -> int:
    """Call `rm_datelogic_business_calendar_len`."""
    return cast("int", _call("business_calendar_len", (handle,)))


def business_calendar_is_empty(handle: BusinessCalendar) -> bool:
    """Call `rm_datelogic_business_calendar_is_empty`."""
    return cast("bool", _call("business_calendar_is_empty", (handle,)))


def business_calendar_list(handle: BusinessCalendar, year: int) -> str:
    """Call `rm_datelogic_business_calendar_list`."""
    return cast("str", _call("business_calendar_list", (handle, year)))


def business_calendar_labels_on(handle: BusinessCalendar, value: DateTimeLike) -> str:
    """Call `rm_datelogic_business_calendar_labels_on`."""
    return cast("str", _call("business_calendar_labels_on", (handle, value)))


def business_calendar_is_working_day(handle: BusinessCalendar, value: DateTimeLike) -> bool:
    """Call `rm_datelogic_business_calendar_is_working_day`."""
    return cast("bool", _call("business_calendar_is_working_day", (handle, value)))


def business_calendar_is_working_moment(
    handle: BusinessCalendar, value: DateTimeLike, check_time: int
) -> bool:
    """Call `rm_datelogic_business_calendar_is_working_moment`."""
    return cast("bool", _call("business_calendar_is_working_moment", (handle, value, check_time)))


def business_calendar_next(
    handle: BusinessCalendar, value: DateTimeLike, offset: int, check_time: int
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_business_calendar_next`."""
    return cast(
        "datetime.datetime | DateTime", _call("business_calendar_next", (handle, value, offset, check_time))
    )


def business_calendar_previous(
    handle: BusinessCalendar, value: DateTimeLike, offset: int, check_time: int
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_business_calendar_previous`."""
    return cast(
        "datetime.datetime | DateTime",
        _call("business_calendar_previous", (handle, value, offset, check_time)),
    )


def business_calendar_nearest(
    handle: BusinessCalendar, value: DateTimeLike, later: int
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_business_calendar_nearest`."""
    return cast("datetime.datetime | DateTime", _call("business_calendar_nearest", (handle, value, later)))


def error_error_from_code(code: str) -> int:
    """Call `rm_datelogic_error_error_from_code`."""
    return cast("int", _call("error_error_from_code", (code,)))


def encoding_is_known(name: str) -> bool:
    """Call `rm_datelogic_encoding_is_known`."""
    return cast("bool", _call("encoding_is_known", (name,)))


def encoding_decode(name: str, bytes: str) -> str:
    """Call `rm_datelogic_encoding_decode`."""
    return cast("str", _call("encoding_decode", (name, bytes)))


def encoding_auto_candidates(language: str) -> str:
    """Call `rm_datelogic_encoding_auto_candidates`."""
    return cast("str", _call("encoding_auto_candidates", (language,)))


def language_wordtable_month_of(language: str, word: str) -> int:
    """Call `rm_datelogic_language_wordtable_month_of`."""
    return cast("int", _call("language_wordtable_month_of", (language, word)))


def language_wordtable_weekday_of(language: str, word: str) -> int:
    """Call `rm_datelogic_language_wordtable_weekday_of`."""
    return cast("int", _call("language_wordtable_weekday_of", (language, word)))


def language_wordtable_ordinal(language: str, number: int) -> str:
    """Call `rm_datelogic_language_wordtable_ordinal`."""
    return cast("str", _call("language_wordtable_ordinal", (language, number)))


def language_wordtable_to_english(language: str, text: str, names: int) -> str:
    """Call `rm_datelogic_language_wordtable_to_english`."""
    return cast("str", _call("language_wordtable_to_english", (language, text, names)))


def navigation_weekday_from_text(language: str, text: str) -> int:
    """Call `rm_datelogic_navigation_weekday_from_text`."""
    return cast("int", _call("navigation_weekday_from_text", (language, text)))


def navigation_utc_seconds(zone: str, local: DateTimeLike) -> int:
    """Call `rm_datelogic_navigation_utc_seconds`."""
    return cast("int", _call("navigation_utc_seconds", (zone, local)))


def supplied_date_text_flags(text: str) -> int:
    """Call `rm_datelogic_supplied_date_text_flags`."""
    return cast("int", _call("supplied_date_text_flags", (text,)))


def supplied_time_text_flags(text: str) -> int:
    """Call `rm_datelogic_supplied_time_text_flags`."""
    return cast("int", _call("supplied_time_text_flags", (text,)))


def parse_short_year(two_digits: int, rule_kind: int, rule_n: int, current_year: int) -> int:
    """Call `rm_datelogic_parse_short_year`."""
    return cast("int", _call("parse_short_year", (two_digits, rule_kind, rule_n, current_year)))


def parse_parse_iso_date(
    text: str, rule_kind: int, rule_n: int, *, today: DateTimeLike | None = None
) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_parse_parse_iso_date`."""
    return cast(
        "datetime.datetime | DateTime",
        _call("parse_parse_iso_date", (text, _clock(today), rule_kind, rule_n)),
    )


def parse_text_read_time_text(text: str) -> int:
    """Call `rm_datelogic_parse_text_read_time_text`."""
    return cast("int", _call("parse_text_read_time_text", (text,)))


def pattern_parse_with_pattern(handle: Settings, pattern: str, text: str) -> tuple[int, int]:
    """Call `rm_datelogic_pattern_parse_with_pattern`."""
    return cast("tuple[int, int]", _call("pattern_parse_with_pattern", (handle, pattern, text)))


def recurrence_recurrence_frequency_text(handle: Recurrence) -> str:
    """Call `rm_datelogic_recurrence_recurrence_frequency_text`."""
    return cast("str", _call("recurrence_recurrence_frequency_text", (handle,)))


def recurrence_recurrence_describe(handle: Recurrence) -> str:
    """Call `rm_datelogic_recurrence_recurrence_describe`."""
    return cast("str", _call("recurrence_recurrence_describe", (handle,)))


def recurrence_recurrence_modifier_text(handle: Recurrence) -> str:
    """Call `rm_datelogic_recurrence_recurrence_modifier_text`."""
    return cast("str", _call("recurrence_recurrence_modifier_text", (handle,)))


def recurrence_recurrence_nth(
    handle: Recurrence, settings: Settings, n: int, *, now: DateTimeLike | None = None
) -> tuple[datetime.datetime | DateTime, bool]:
    """Call `rm_datelogic_recurrence_recurrence_nth`."""
    return cast(
        "tuple[datetime.datetime | DateTime, bool]",
        _call("recurrence_recurrence_nth", (handle, settings, _clock(now), n)),
    )


def recurrence_frequency_parse(text: str) -> None:
    """Call `rm_datelogic_recurrence_frequency_parse`."""
    _call("recurrence_frequency_parse", (text,))


def recurrence_frequency_text(text: str) -> str:
    """Call `rm_datelogic_recurrence_frequency_text`."""
    return cast("str", _call("recurrence_frequency_text", (text,)))


def recurrence_frequency_is_fixed_date(text: str) -> bool:
    """Call `rm_datelogic_recurrence_frequency_is_fixed_date`."""
    return cast("bool", _call("recurrence_frequency_is_fixed_date", (text,)))


def recurrence_shown(value: DateTimeLike) -> str:
    """Call `rm_datelogic_recurrence_shown`."""
    return cast("str", _call("recurrence_shown", (value,)))


def settings_context_get(handle: Settings, name: str) -> str:
    """Call `rm_datelogic_settings_context_get`."""
    return cast("str", _call("settings_context_get", (handle, name)))


def settings_context_first_weekday(handle: Settings) -> int:
    """Call `rm_datelogic_settings_context_first_weekday`."""
    return cast("int", _call("settings_context_first_weekday", (handle,)))


def settings_context_us_order(handle: Settings) -> bool:
    """Call `rm_datelogic_settings_context_us_order`."""
    return cast("bool", _call("settings_context_us_order", (handle,)))


def settings_context_all_hours(handle: Settings) -> bool:
    """Call `rm_datelogic_settings_context_all_hours`."""
    return cast("bool", _call("settings_context_all_hours", (handle,)))


def settings_context_nearest_prefers_later(handle: Settings) -> bool:
    """Call `rm_datelogic_settings_context_nearest_prefers_later`."""
    return cast("bool", _call("settings_context_nearest_prefers_later", (handle,)))


def zone_events_seconds_of(value: DateTimeLike) -> int:
    """Call `rm_datelogic_zone_events_seconds_of`."""
    return cast("int", _call("zone_events_seconds_of", (value,)))


def zone_events_fields_from(seconds: int) -> datetime.datetime | DateTime:
    """Call `rm_datelogic_zone_events_fields_from`."""
    return cast("datetime.datetime | DateTime", _call("zone_events_fields_from", (seconds,)))


def text_session_shown(value: DateTimeLike) -> str:
    """Call `rm_datelogic_text_session_shown`."""
    return cast("str", _call("text_session_shown", (value,)))


__all__ = [
    "calendar_is_leap_year",
    "calendar_days_in_year",
    "calendar_days_in_month",
    "calendar_day_number",
    "calendar_date_of_day_number",
    "calendar_days_in_all_months",
    "calendar_expand_short_year",
    "calendar_date_of_ordinal",
    "calendar_nth_weekday",
    "calendar_weekday",
    "calendar_epoch_seconds",
    "calendar_civil_from_epoch",
    "calendar_is_valid_date_time",
    "calendar_is_valid_clock",
    "calendar_day_of_year",
    "compare_compare_fields",
    "week_weeks_in_year",
    "week_week_pair",
    "week_week_start",
    "arithmetic_add_fields",
    "instant_parse_shown_utc",
    "instant_format_shown_utc",
    "settings_context_new",
    "settings_context_free",
    "settings_set_language",
    "settings_set_date_order",
    "settings_context_add_holiday",
    "settings_set_working_day",
    "parse_parse_date_text",
    "format_render",
    "working_step",
    "recurrence_recurrence_new",
    "recurrence_recurrence_free",
    "recurrence_recurrence_set_frequency",
    "recurrence_set_anchor",
    "recurrence_set_lower",
    "recurrence_set_upper",
    "recurrence_recurrence_dates",
    "working_is_working_time",
    "working_nearest",
    "business_arith_add_business_in",
    "business_arith_invert_business_in",
    "edge_calendar_civil_fields",
    "edge_calendar_weekday_name",
    "edge_calendar_weekday_number",
    "edge_calendar_shown",
    "edge_calendar_ordinal_date",
    "edge_calendar_numbered_day",
    "edge_calendar_numbered_weekday",
    "edge_calendar_week_text",
    "edge_calendar_week_start_fields",
    "week_weekonerule_parse",
    "week_weekrules_week_year_start_number",
    "week_weekrules_week_year_start",
    "week_weekrules_week_in_calendar_year",
    "arithmetic_add_interval",
    "arithmetic_invert_interval",
    "arithmetic_add_business",
    "arithmetic_invert_business",
    "arithmetic_calcmode_from_name",
    "arithmetic_difference",
    "arithmetic_check_size",
    "arithmetic_range_interrupts",
    "arithmetic_civil",
    "compare_compare_durations",
    "compare_compare_texts",
    "interval_calc_from_name",
    "interval_mode_name",
    "interval_kind_name",
    "interval_kind_from_name",
    "interval_interval_field_text",
    "interval_interval_text",
    "interval_interval_text_carry",
    "interval_interval_normalized",
    "interval_interval_length_seconds",
    "interval_interval_convert",
    "interval_interval_combine",
    "interval_interval_compare",
    "interval_interval_render",
    "interval_interval_render_with",
    "interval_interval_parse",
    "interval_interval_parse_words",
    "date_set_datevalue_from_civil",
    "date_set_datevalue_from_utc",
    "date_set_datevalue_in_zone",
    "date_set_datevalue_with_field",
    "date_set_datevalue_with_field_text",
    "date_set_datevalue_free",
    "date_set_datevalue_zone",
    "date_set_datevalue_compact",
    "date_set_datevalue_fields",
    "date_set_datevalue_utc_fields",
    "date_set_datevalue_epoch_seconds",
    "date_set_datevalue_fields_in",
    "business_calendar_new",
    "business_calendar_free",
    "business_calendar_hours",
    "business_calendar_len",
    "business_calendar_is_empty",
    "business_calendar_list",
    "business_calendar_labels_on",
    "business_calendar_is_working_day",
    "business_calendar_is_working_moment",
    "business_calendar_next",
    "business_calendar_previous",
    "business_calendar_nearest",
    "error_error_from_code",
    "encoding_is_known",
    "encoding_decode",
    "encoding_auto_candidates",
    "language_wordtable_month_of",
    "language_wordtable_weekday_of",
    "language_wordtable_ordinal",
    "language_wordtable_to_english",
    "navigation_weekday_from_text",
    "navigation_utc_seconds",
    "supplied_date_text_flags",
    "supplied_time_text_flags",
    "parse_short_year",
    "parse_parse_iso_date",
    "parse_text_read_time_text",
    "pattern_parse_with_pattern",
    "recurrence_recurrence_frequency_text",
    "recurrence_recurrence_describe",
    "recurrence_recurrence_modifier_text",
    "recurrence_recurrence_nth",
    "recurrence_frequency_parse",
    "recurrence_frequency_text",
    "recurrence_frequency_is_fixed_date",
    "recurrence_shown",
    "settings_context_get",
    "settings_context_first_weekday",
    "settings_context_us_order",
    "settings_context_all_hours",
    "settings_context_nearest_prefers_later",
    "zone_events_seconds_of",
    "zone_events_fields_from",
    "text_session_shown",
]
