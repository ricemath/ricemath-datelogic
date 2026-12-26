// Signatures of the C library. Written by tools/gen_wasm.py; do not edit.
export const signatures = [
 {
  "name": "calendarIsLeapYear",
  "c": "rm_datelogic_calendar_is_leap_year",
  "params": [
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "calendarDaysInYear",
  "c": "rm_datelogic_calendar_days_in_year",
  "params": [
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "calendarDaysInMonth",
  "c": "rm_datelogic_calendar_days_in_month",
  "params": [
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "month",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "calendarDayNumber",
  "c": "rm_datelogic_calendar_day_number",
  "params": [
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "month",
    "kind": "i64"
   },
   {
    "name": "day",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "calendarDateOfDayNumber",
  "c": "rm_datelogic_calendar_date_of_day_number",
  "params": [
   {
    "name": "number",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "calendarDaysInAllMonths",
  "c": "rm_datelogic_calendar_days_in_all_months",
  "params": [
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:u32x12"
   }
  ]
 },
 {
  "name": "calendarExpandShortYear",
  "c": "rm_datelogic_calendar_expand_short_year",
  "params": [
   {
    "name": "twoDigits",
    "kind": "i64"
   },
   {
    "name": "currentYear",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "calendarDateOfOrdinal",
  "c": "rm_datelogic_calendar_date_of_ordinal",
  "params": [
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "ordinal",
    "kind": "i64"
   },
   {
    "name": "month",
    "kind": "o:i64"
   },
   {
    "name": "day",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "calendarNthWeekday",
  "c": "rm_datelogic_calendar_nth_weekday",
  "params": [
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "n",
    "kind": "i64"
   },
   {
    "name": "weekdayNumber",
    "kind": "i64"
   },
   {
    "name": "month",
    "kind": "i64"
   },
   {
    "name": "found",
    "kind": "o:i32"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "calendarWeekday",
  "c": "rm_datelogic_calendar_weekday",
  "params": [
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "month",
    "kind": "i64"
   },
   {
    "name": "day",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "calendarEpochSeconds",
  "c": "rm_datelogic_calendar_epoch_seconds",
  "params": [
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "calendarCivilFromEpoch",
  "c": "rm_datelogic_calendar_civil_from_epoch",
  "params": [
   {
    "name": "seconds",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "calendarIsValidDateTime",
  "c": "rm_datelogic_calendar_is_valid_date_time",
  "params": [
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "calendarIsValidClock",
  "c": "rm_datelogic_calendar_is_valid_clock",
  "params": [
   {
    "name": "hour",
    "kind": "i64"
   },
   {
    "name": "minute",
    "kind": "i64"
   },
   {
    "name": "second",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "calendarDayOfYear",
  "c": "rm_datelogic_calendar_day_of_year",
  "params": [
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "month",
    "kind": "i64"
   },
   {
    "name": "day",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "compareCompareFields",
  "c": "rm_datelogic_compare_compare_fields",
  "params": [
   {
    "name": "left",
    "kind": "i64s"
   },
   {
    "name": "right",
    "kind": "i64s"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "weekWeeksInYear",
  "c": "rm_datelogic_week_weeks_in_year",
  "params": [
   {
    "name": "firstWeekday",
    "kind": "i32"
   },
   {
    "name": "ruleKind",
    "kind": "i32"
   },
   {
    "name": "ruleN",
    "kind": "i32"
   },
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "weekWeekPair",
  "c": "rm_datelogic_week_week_pair",
  "params": [
   {
    "name": "firstWeekday",
    "kind": "i32"
   },
   {
    "name": "ruleKind",
    "kind": "i32"
   },
   {
    "name": "ruleN",
    "kind": "i32"
   },
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "month",
    "kind": "i64"
   },
   {
    "name": "day",
    "kind": "i64"
   },
   {
    "name": "weekYear",
    "kind": "o:i64"
   },
   {
    "name": "week",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "weekWeekStart",
  "c": "rm_datelogic_week_week_start",
  "params": [
   {
    "name": "firstWeekday",
    "kind": "i32"
   },
   {
    "name": "ruleKind",
    "kind": "i32"
   },
   {
    "name": "ruleN",
    "kind": "i32"
   },
   {
    "name": "weekYear",
    "kind": "i64"
   },
   {
    "name": "week",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "arithmeticAddFields",
  "c": "rm_datelogic_arithmetic_add_fields",
  "params": [
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "subtract",
    "kind": "i32"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "instantParseShownUtc",
  "c": "rm_datelogic_instant_parse_shown_utc",
  "params": [
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "instantFormatShownUtc",
  "c": "rm_datelogic_instant_format_shown_utc",
  "params": [
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "settingsContextNew",
  "c": "rm_datelogic_settings_context_new",
  "params": [
   {
    "name": "handle",
    "kind": "o:handle",
    "handle": "settings"
   }
  ]
 },
 {
  "name": "settingsContextFree",
  "c": "rm_datelogic_settings_context_free",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   }
  ]
 },
 {
  "name": "settingsSetLanguage",
  "c": "rm_datelogic_settings_set_language",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "text",
    "kind": "text"
   }
  ]
 },
 {
  "name": "settingsSetDateOrder",
  "c": "rm_datelogic_settings_set_date_order",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "usOrder",
    "kind": "i32"
   }
  ]
 },
 {
  "name": "settingsContextAddHoliday",
  "c": "rm_datelogic_settings_context_add_holiday",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "date",
    "kind": "text"
   },
   {
    "name": "name",
    "kind": "text"
   }
  ]
 },
 {
  "name": "settingsSetWorkingDay",
  "c": "rm_datelogic_settings_set_working_day",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "startSeconds",
    "kind": "i32"
   },
   {
    "name": "endSeconds",
    "kind": "i32"
   }
  ]
 },
 {
  "name": "parseParseDateText",
  "c": "rm_datelogic_parse_parse_date_text",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "today",
    "kind": "datetime"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "formatRender",
  "c": "rm_datelogic_format_render",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "pattern",
    "kind": "text"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "workingStep",
  "c": "rm_datelogic_working_step",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "days",
    "kind": "i64"
   },
   {
    "name": "backward",
    "kind": "i32"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "recurrenceRecurrenceNew",
  "c": "rm_datelogic_recurrence_recurrence_new",
  "params": [
   {
    "name": "handle",
    "kind": "o:handle",
    "handle": "recurrence"
   }
  ]
 },
 {
  "name": "recurrenceRecurrenceFree",
  "c": "rm_datelogic_recurrence_recurrence_free",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "recurrence"
   }
  ]
 },
 {
  "name": "recurrenceRecurrenceSetFrequency",
  "c": "rm_datelogic_recurrence_recurrence_set_frequency",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "recurrence"
   },
   {
    "name": "settings",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "now",
    "kind": "datetime"
   },
   {
    "name": "text",
    "kind": "text"
   }
  ]
 },
 {
  "name": "recurrenceSetAnchor",
  "c": "rm_datelogic_recurrence_set_anchor",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "recurrence"
   },
   {
    "name": "value",
    "kind": "datetime"
   }
  ]
 },
 {
  "name": "recurrenceSetLower",
  "c": "rm_datelogic_recurrence_set_lower",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "recurrence"
   },
   {
    "name": "value",
    "kind": "datetime"
   }
  ]
 },
 {
  "name": "recurrenceSetUpper",
  "c": "rm_datelogic_recurrence_set_upper",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "recurrence"
   },
   {
    "name": "value",
    "kind": "datetime"
   }
  ]
 },
 {
  "name": "recurrenceRecurrenceDates",
  "c": "rm_datelogic_recurrence_recurrence_dates",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "recurrence"
   },
   {
    "name": "settings",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "now",
    "kind": "datetime"
   },
   {
    "name": "low",
    "kind": "datetime"
   },
   {
    "name": "high",
    "kind": "datetime"
   },
   {
    "name": "dates",
    "kind": "o:datetimes"
   }
  ]
 },
 {
  "name": "workingIsWorkingTime",
  "c": "rm_datelogic_working_is_working_time",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "workingNearest",
  "c": "rm_datelogic_working_nearest",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "later",
    "kind": "i32"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "businessArithAddBusinessIn",
  "c": "rm_datelogic_business_arith_add_business_in",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "subtract",
    "kind": "i32"
   },
   {
    "name": "dayStart",
    "kind": "i64"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "businessArithInvertBusinessIn",
  "c": "rm_datelogic_business_arith_invert_business_in",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "dayStart",
    "kind": "i64"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "edgeCalendarCivilFields",
  "c": "rm_datelogic_edge_calendar_civil_fields",
  "params": [
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "edgeCalendarWeekdayName",
  "c": "rm_datelogic_edge_calendar_weekday_name",
  "params": [
   {
    "name": "number",
    "kind": "i64"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "edgeCalendarWeekdayNumber",
  "c": "rm_datelogic_edge_calendar_weekday_number",
  "params": [
   {
    "name": "name",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "edgeCalendarShown",
  "c": "rm_datelogic_edge_calendar_shown",
  "params": [
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "withClock",
    "kind": "i32"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "edgeCalendarOrdinalDate",
  "c": "rm_datelogic_edge_calendar_ordinal_date",
  "params": [
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "day",
    "kind": "f64"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   },
   {
    "name": "found",
    "kind": "o:i32"
   },
   {
    "name": "hasFraction",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "edgeCalendarNumberedDay",
  "c": "rm_datelogic_edge_calendar_numbered_day",
  "params": [
   {
    "name": "number",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   },
   {
    "name": "found",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "edgeCalendarNumberedWeekday",
  "c": "rm_datelogic_edge_calendar_numbered_weekday",
  "params": [
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "month",
    "kind": "i64"
   },
   {
    "name": "weekday",
    "kind": "i64"
   },
   {
    "name": "occurrence",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   },
   {
    "name": "found",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "edgeCalendarWeekText",
  "c": "rm_datelogic_edge_calendar_week_text",
  "params": [
   {
    "name": "firstWeekday",
    "kind": "i32"
   },
   {
    "name": "ruleKind",
    "kind": "i32"
   },
   {
    "name": "ruleN",
    "kind": "i32"
   },
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "edgeCalendarWeekStartFields",
  "c": "rm_datelogic_edge_calendar_week_start_fields",
  "params": [
   {
    "name": "firstWeekday",
    "kind": "i32"
   },
   {
    "name": "ruleKind",
    "kind": "i32"
   },
   {
    "name": "ruleN",
    "kind": "i32"
   },
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "week",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "weekWeekoneruleParse",
  "c": "rm_datelogic_week_weekonerule_parse",
  "params": [
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "kind",
    "kind": "o:i32"
   },
   {
    "name": "n",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "weekWeekrulesWeekYearStartNumber",
  "c": "rm_datelogic_week_weekrules_week_year_start_number",
  "params": [
   {
    "name": "firstWeekday",
    "kind": "i32"
   },
   {
    "name": "ruleKind",
    "kind": "i32"
   },
   {
    "name": "ruleN",
    "kind": "i32"
   },
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "weekWeekrulesWeekYearStart",
  "c": "rm_datelogic_week_weekrules_week_year_start",
  "params": [
   {
    "name": "firstWeekday",
    "kind": "i32"
   },
   {
    "name": "ruleKind",
    "kind": "i32"
   },
   {
    "name": "ruleN",
    "kind": "i32"
   },
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "weekWeekrulesWeekInCalendarYear",
  "c": "rm_datelogic_week_weekrules_week_in_calendar_year",
  "params": [
   {
    "name": "firstWeekday",
    "kind": "i32"
   },
   {
    "name": "ruleKind",
    "kind": "i32"
   },
   {
    "name": "ruleN",
    "kind": "i32"
   },
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "month",
    "kind": "i64"
   },
   {
    "name": "day",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "arithmeticAddInterval",
  "c": "rm_datelogic_arithmetic_add_interval",
  "params": [
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "subtract",
    "kind": "i32"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "arithmeticInvertInterval",
  "c": "rm_datelogic_arithmetic_invert_interval",
  "params": [
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "arithmeticAddBusiness",
  "c": "rm_datelogic_arithmetic_add_business",
  "params": [
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "subtract",
    "kind": "i32"
   },
   {
    "name": "dayStart",
    "kind": "i64"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "arithmeticInvertBusiness",
  "c": "rm_datelogic_arithmetic_invert_business",
  "params": [
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "dayStart",
    "kind": "i64"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "arithmeticCalcmodeFromName",
  "c": "rm_datelogic_arithmetic_calcmode_from_name",
  "params": [
   {
    "name": "name",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "arithmeticDifference",
  "c": "rm_datelogic_arithmetic_difference",
  "params": [
   {
    "name": "from",
    "kind": "datetime"
   },
   {
    "name": "to",
    "kind": "datetime"
   },
   {
    "name": "calcMode",
    "kind": "i32"
   },
   {
    "name": "dayStart",
    "kind": "i64"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:difference"
   },
   {
    "name": "mode",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "arithmeticCheckSize",
  "c": "rm_datelogic_arithmetic_check_size",
  "params": [
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "kind",
    "kind": "i32"
   }
  ]
 },
 {
  "name": "arithmeticRangeInterrupts",
  "c": "rm_datelogic_arithmetic_range_interrupts",
  "params": [
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "subtract",
    "kind": "i32"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "arithmeticCivil",
  "c": "rm_datelogic_arithmetic_civil",
  "params": [
   {
    "name": "functionName",
    "kind": "text"
   },
   {
    "name": "left",
    "kind": "text"
   },
   {
    "name": "right",
    "kind": "text"
   },
   {
    "name": "subtract",
    "kind": "i32"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "compareCompareDurations",
  "c": "rm_datelogic_compare_compare_durations",
  "params": [
   {
    "name": "left",
    "kind": "difference"
   },
   {
    "name": "right",
    "kind": "difference"
   },
   {
    "name": "mode",
    "kind": "i32"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "compareCompareTexts",
  "c": "rm_datelogic_compare_compare_texts",
  "params": [
   {
    "name": "left",
    "kind": "text"
   },
   {
    "name": "right",
    "kind": "text"
   },
   {
    "name": "settings",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "intervalCalcFromName",
  "c": "rm_datelogic_interval_calc_from_name",
  "params": [
   {
    "name": "name",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "intervalModeName",
  "c": "rm_datelogic_interval_mode_name",
  "params": [
   {
    "name": "mode",
    "kind": "i32"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "intervalKindName",
  "c": "rm_datelogic_interval_kind_name",
  "params": [
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "intervalKindFromName",
  "c": "rm_datelogic_interval_kind_from_name",
  "params": [
   {
    "name": "name",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "intervalIntervalFieldText",
  "c": "rm_datelogic_interval_interval_field_text",
  "params": [
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "mode",
    "kind": "i32"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "intervalIntervalText",
  "c": "rm_datelogic_interval_interval_text",
  "params": [
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "mode",
    "kind": "i32"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "intervalIntervalTextCarry",
  "c": "rm_datelogic_interval_interval_text_carry",
  "params": [
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "mode",
    "kind": "i32"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "intervalIntervalNormalized",
  "c": "rm_datelogic_interval_interval_normalized",
  "params": [
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "mode",
    "kind": "i32"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:difference"
   }
  ]
 },
 {
  "name": "intervalIntervalLengthSeconds",
  "c": "rm_datelogic_interval_interval_length_seconds",
  "params": [
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "mode",
    "kind": "i32"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "intervalIntervalConvert",
  "c": "rm_datelogic_interval_interval_convert",
  "params": [
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "mode",
    "kind": "i32"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "toKind",
    "kind": "i32"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:difference"
   },
   {
    "name": "kind",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "intervalIntervalCombine",
  "c": "rm_datelogic_interval_interval_combine",
  "params": [
   {
    "name": "left",
    "kind": "difference"
   },
   {
    "name": "right",
    "kind": "difference"
   },
   {
    "name": "mode",
    "kind": "i32"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "subtract",
    "kind": "i32"
   },
   {
    "name": "normalize",
    "kind": "i32"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:difference"
   }
  ]
 },
 {
  "name": "intervalIntervalCompare",
  "c": "rm_datelogic_interval_interval_compare",
  "params": [
   {
    "name": "left",
    "kind": "difference"
   },
   {
    "name": "right",
    "kind": "difference"
   },
   {
    "name": "mode",
    "kind": "i32"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "intervalIntervalRender",
  "c": "rm_datelogic_interval_interval_render",
  "params": [
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "mode",
    "kind": "i32"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "pattern",
    "kind": "text"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "intervalIntervalRenderWith",
  "c": "rm_datelogic_interval_interval_render_with",
  "params": [
   {
    "name": "difference",
    "kind": "difference"
   },
   {
    "name": "mode",
    "kind": "i32"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "pattern",
    "kind": "text"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "calc",
    "kind": "i32"
   },
   {
    "name": "decimals",
    "kind": "size"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "intervalIntervalParse",
  "c": "rm_datelogic_interval_interval_parse",
  "params": [
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "modeWord",
    "kind": "text"
   },
   {
    "name": "noNormalize",
    "kind": "i32"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:difference"
   },
   {
    "name": "mode",
    "kind": "o:i32"
   },
   {
    "name": "kind",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "intervalIntervalParseWords",
  "c": "rm_datelogic_interval_interval_parse_words",
  "params": [
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "modeWord",
    "kind": "text"
   },
   {
    "name": "noNormalize",
    "kind": "i32"
   },
   {
    "name": "kind",
    "kind": "i32"
   },
   {
    "name": "daySeconds",
    "kind": "i64"
   },
   {
    "name": "weekDays",
    "kind": "i64"
   },
   {
    "name": "settings",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "value",
    "kind": "o:difference"
   },
   {
    "name": "mode",
    "kind": "o:i32"
   },
   {
    "name": "kind",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "dateSetDatevalueFromCivil",
  "c": "rm_datelogic_date_set_datevalue_from_civil",
  "params": [
   {
    "name": "zone",
    "kind": "text"
   },
   {
    "name": "fields",
    "kind": "datetime"
   },
   {
    "name": "preferDst",
    "kind": "i32"
   },
   {
    "name": "handle",
    "kind": "o:handle",
    "handle": "datevalue"
   }
  ]
 },
 {
  "name": "dateSetDatevalueFromUtc",
  "c": "rm_datelogic_date_set_datevalue_from_utc",
  "params": [
   {
    "name": "zone",
    "kind": "text"
   },
   {
    "name": "utc",
    "kind": "i64"
   },
   {
    "name": "handle",
    "kind": "o:handle",
    "handle": "datevalue"
   }
  ]
 },
 {
  "name": "dateSetDatevalueInZone",
  "c": "rm_datelogic_date_set_datevalue_in_zone",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "datevalue"
   },
   {
    "name": "zone",
    "kind": "text"
   },
   {
    "name": "handle",
    "kind": "o:handle",
    "handle": "datevalue"
   }
  ]
 },
 {
  "name": "dateSetDatevalueWithField",
  "c": "rm_datelogic_date_set_datevalue_with_field",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "datevalue"
   },
   {
    "name": "field",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "i64"
   },
   {
    "name": "hasFlag",
    "kind": "i32"
   },
   {
    "name": "flag",
    "kind": "i64"
   },
   {
    "name": "handle",
    "kind": "o:handle",
    "handle": "datevalue"
   }
  ]
 },
 {
  "name": "dateSetDatevalueWithFieldText",
  "c": "rm_datelogic_date_set_datevalue_with_field_text",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "datevalue"
   },
   {
    "name": "field",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "i64"
   },
   {
    "name": "hasFlag",
    "kind": "i32"
   },
   {
    "name": "flag",
    "kind": "i64"
   },
   {
    "name": "handle",
    "kind": "o:handle",
    "handle": "datevalue"
   }
  ]
 },
 {
  "name": "dateSetDatevalueFree",
  "c": "rm_datelogic_date_set_datevalue_free",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "datevalue"
   }
  ]
 },
 {
  "name": "dateSetDatevalueZone",
  "c": "rm_datelogic_date_set_datevalue_zone",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "datevalue"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "dateSetDatevalueCompact",
  "c": "rm_datelogic_date_set_datevalue_compact",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "datevalue"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "dateSetDatevalueFields",
  "c": "rm_datelogic_date_set_datevalue_fields",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "datevalue"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "dateSetDatevalueUtcFields",
  "c": "rm_datelogic_date_set_datevalue_utc_fields",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "datevalue"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "dateSetDatevalueEpochSeconds",
  "c": "rm_datelogic_date_set_datevalue_epoch_seconds",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "datevalue"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "dateSetDatevalueFieldsIn",
  "c": "rm_datelogic_date_set_datevalue_fields_in",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "datevalue"
   },
   {
    "name": "zone",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "businessCalendarNew",
  "c": "rm_datelogic_business_calendar_new",
  "params": [
   {
    "name": "settings",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "now",
    "kind": "datetime"
   },
   {
    "name": "handle",
    "kind": "o:handle",
    "handle": "business_calendar"
   }
  ]
 },
 {
  "name": "businessCalendarFree",
  "c": "rm_datelogic_business_calendar_free",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "business_calendar"
   }
  ]
 },
 {
  "name": "businessCalendarHours",
  "c": "rm_datelogic_business_calendar_hours",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "business_calendar"
   },
   {
    "name": "start",
    "kind": "o:i64"
   },
   {
    "name": "end",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "businessCalendarLen",
  "c": "rm_datelogic_business_calendar_len",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "business_calendar"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "businessCalendarIsEmpty",
  "c": "rm_datelogic_business_calendar_is_empty",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "business_calendar"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "businessCalendarList",
  "c": "rm_datelogic_business_calendar_list",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "business_calendar"
   },
   {
    "name": "year",
    "kind": "i64"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "businessCalendarLabelsOn",
  "c": "rm_datelogic_business_calendar_labels_on",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "business_calendar"
   },
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "businessCalendarIsWorkingDay",
  "c": "rm_datelogic_business_calendar_is_working_day",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "business_calendar"
   },
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "businessCalendarIsWorkingMoment",
  "c": "rm_datelogic_business_calendar_is_working_moment",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "business_calendar"
   },
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "checkTime",
    "kind": "i32"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "businessCalendarNext",
  "c": "rm_datelogic_business_calendar_next",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "business_calendar"
   },
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "offset",
    "kind": "u32"
   },
   {
    "name": "checkTime",
    "kind": "i32"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "businessCalendarPrevious",
  "c": "rm_datelogic_business_calendar_previous",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "business_calendar"
   },
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "offset",
    "kind": "u32"
   },
   {
    "name": "checkTime",
    "kind": "i32"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "businessCalendarNearest",
  "c": "rm_datelogic_business_calendar_nearest",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "business_calendar"
   },
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "later",
    "kind": "i32"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "errorErrorFromCode",
  "c": "rm_datelogic_error_error_from_code",
  "params": [
   {
    "name": "code",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "encodingIsKnown",
  "c": "rm_datelogic_encoding_is_known",
  "params": [
   {
    "name": "name",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "encodingDecode",
  "c": "rm_datelogic_encoding_decode",
  "params": [
   {
    "name": "name",
    "kind": "text"
   },
   {
    "name": "bytes",
    "kind": "text"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "encodingAutoCandidates",
  "c": "rm_datelogic_encoding_auto_candidates",
  "params": [
   {
    "name": "language",
    "kind": "text"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "languageWordtableMonthOf",
  "c": "rm_datelogic_language_wordtable_month_of",
  "params": [
   {
    "name": "language",
    "kind": "text"
   },
   {
    "name": "word",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "languageWordtableWeekdayOf",
  "c": "rm_datelogic_language_wordtable_weekday_of",
  "params": [
   {
    "name": "language",
    "kind": "text"
   },
   {
    "name": "word",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "languageWordtableOrdinal",
  "c": "rm_datelogic_language_wordtable_ordinal",
  "params": [
   {
    "name": "language",
    "kind": "text"
   },
   {
    "name": "number",
    "kind": "i64"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "languageWordtableToEnglish",
  "c": "rm_datelogic_language_wordtable_to_english",
  "params": [
   {
    "name": "language",
    "kind": "text"
   },
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "names",
    "kind": "i32"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "navigationWeekdayFromText",
  "c": "rm_datelogic_navigation_weekday_from_text",
  "params": [
   {
    "name": "language",
    "kind": "text"
   },
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "navigationUtcSeconds",
  "c": "rm_datelogic_navigation_utc_seconds",
  "params": [
   {
    "name": "zone",
    "kind": "text"
   },
   {
    "name": "local",
    "kind": "datetime"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "suppliedDateTextFlags",
  "c": "rm_datelogic_supplied_date_text_flags",
  "params": [
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "suppliedTimeTextFlags",
  "c": "rm_datelogic_supplied_time_text_flags",
  "params": [
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "parseShortYear",
  "c": "rm_datelogic_parse_short_year",
  "params": [
   {
    "name": "twoDigits",
    "kind": "i64"
   },
   {
    "name": "ruleKind",
    "kind": "i32"
   },
   {
    "name": "ruleN",
    "kind": "i32"
   },
   {
    "name": "currentYear",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "parseParseIsoDate",
  "c": "rm_datelogic_parse_parse_iso_date",
  "params": [
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "today",
    "kind": "datetime"
   },
   {
    "name": "ruleKind",
    "kind": "i32"
   },
   {
    "name": "ruleN",
    "kind": "i32"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "parseTextReadTimeText",
  "c": "rm_datelogic_parse_text_read_time_text",
  "params": [
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "patternParseWithPattern",
  "c": "rm_datelogic_pattern_parse_with_pattern",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "pattern",
    "kind": "text"
   },
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "utc",
    "kind": "o:i64"
   },
   {
    "name": "offset",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "recurrenceRecurrenceFrequencyText",
  "c": "rm_datelogic_recurrence_recurrence_frequency_text",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "recurrence"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "recurrenceRecurrenceDescribe",
  "c": "rm_datelogic_recurrence_recurrence_describe",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "recurrence"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "recurrenceRecurrenceModifierText",
  "c": "rm_datelogic_recurrence_recurrence_modifier_text",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "recurrence"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "recurrenceRecurrenceNth",
  "c": "rm_datelogic_recurrence_recurrence_nth",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "recurrence"
   },
   {
    "name": "settings",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "now",
    "kind": "datetime"
   },
   {
    "name": "n",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   },
   {
    "name": "found",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "recurrenceFrequencyParse",
  "c": "rm_datelogic_recurrence_frequency_parse",
  "params": [
   {
    "name": "text",
    "kind": "text"
   }
  ]
 },
 {
  "name": "recurrenceFrequencyText",
  "c": "rm_datelogic_recurrence_frequency_text",
  "params": [
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "recurrenceFrequencyIsFixedDate",
  "c": "rm_datelogic_recurrence_frequency_is_fixed_date",
  "params": [
   {
    "name": "text",
    "kind": "text"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "recurrenceShown",
  "c": "rm_datelogic_recurrence_shown",
  "params": [
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "settingsContextGet",
  "c": "rm_datelogic_settings_context_get",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "name",
    "kind": "text"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 },
 {
  "name": "settingsContextFirstWeekday",
  "c": "rm_datelogic_settings_context_first_weekday",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "settingsContextUsOrder",
  "c": "rm_datelogic_settings_context_us_order",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "settingsContextAllHours",
  "c": "rm_datelogic_settings_context_all_hours",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "settingsContextNearestPrefersLater",
  "c": "rm_datelogic_settings_context_nearest_prefers_later",
  "params": [
   {
    "name": "handle",
    "kind": "handle",
    "handle": "settings"
   },
   {
    "name": "value",
    "kind": "o:i32"
   }
  ]
 },
 {
  "name": "zoneEventsSecondsOf",
  "c": "rm_datelogic_zone_events_seconds_of",
  "params": [
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "value",
    "kind": "o:i64"
   }
  ]
 },
 {
  "name": "zoneEventsFieldsFrom",
  "c": "rm_datelogic_zone_events_fields_from",
  "params": [
   {
    "name": "seconds",
    "kind": "i64"
   },
   {
    "name": "value",
    "kind": "o:datetime"
   }
  ]
 },
 {
  "name": "textSessionShown",
  "c": "rm_datelogic_text_session_shown",
  "params": [
   {
    "name": "value",
    "kind": "datetime"
   },
   {
    "name": "text",
    "kind": "o:text"
   }
  ]
 }
];
