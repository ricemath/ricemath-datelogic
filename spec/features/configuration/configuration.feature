@configuration
Feature: Ordered configuration contexts
  Typed records distinguish omitted values, empty text, absent results, and diagnostics.

  Background:
    Given each case starts in a fresh process and temporary working directory
    And no user, system, or prior-case configuration is inherited
    And the process timezone is UTC with the C UTF-8 locale
    And weekday numbers 1 through 7 mean Monday through Sunday
    And US numeric date order means month, day, then year
    And workweek endpoints 1 and 5 mean Monday through Friday
    And workday endpoints 09:00 and 17:00 bound the workday
    And value FirstWeekday 1 starts each week on Monday
    And value WeekOneRule jan4 means week one contains January 4
    And value OmittedTime midnight supplies 00:00:00 when a date omits its time
    And value ClearHolidays 1 and ClearEvents 1 start those collections empty
    And the selected profile has these ordered settings:
      | profile | setting | typed value |
      | value | RestoreDefaults | text "1" |
      | value | FixedClock | text "2040-02-28-10:20:30,Etc/UTC" |
      | value | Language | text "English" |
      | value | Encoding | text "ASCII" |
      | value | NumericDateOrder | text "US" |
      | value | SerializedForm | text "0" |
      | value | FirstWeekday | text "1" |
      | value | WeekOneRule | text "jan4" |
      | value | OmittedTime | text "midnight" |
      | value | BusinessWeekStart | text "1" |
      | value | BusinessWeekEnd | text "5" |
      | value | BusinessDayStart | text "09:00" |
      | value | BusinessDayEnd | text "17:00" |
      | value | BusinessDayAllHours | text "0" |
      | value | ClearHolidays | text "1" |
      | value | ClearEvents | text "1" |

  Scenario Outline: Apply one configuration request
    Given I select profile value
    When I apply typed configuration request <request>
    Then its typed result is <result>
    And its diagnostic outcome is <diagnostic>

    Examples:
      | case | request | result | diagnostic |
      | CFG-TEXT-RESTOREDEFAULTS | {"settings":[{"name":"NumericDateOrder","value":{"type":"text","value":"non-US"}},{"name":"RestoreDefaults","value":{"type":"text","value":"x"}}],"read_names":["numericdateorder"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"numericdateorder","value":{"type":"text","value":"US"}}]} | no diagnostic |
      | CFG-TEXT-SETTINGSFILE-MISSING | {"settings":[{"name":"SettingsFile","value":{"type":"text","value":"/tmp/no-such-settings-file"}}],"read_names":["settingsfile"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"settingsfile","value":{"type":"text","value":""}}]} | missing-file diagnostic |
      | CFG-TEXT-LANGUAGE | {"settings":[{"name":"Language","value":{"type":"text","value":"English"}}],"read_names":["language"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"language","value":{"type":"text","value":"English"}}]} | no diagnostic |
      | CFG-TEXT-ENCODING-INVALID | {"settings":[{"name":"Encoding","value":{"type":"text","value":"not-an-encoding"}}],"read_names":["encoding"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"encoding","value":{"type":"text","value":"ASCII"}}]} | invalid-setting diagnostic |
      | CFG-TEXT-FIRSTWEEKDAY | {"settings":[{"name":"FirstWeekday","value":{"type":"text","value":"7"}}],"read_names":["firstweekday"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"firstweekday","value":{"type":"text","value":"7"}}]} | no diagnostic |
      | CFG-TEXT-WEEK1-INVALID | {"settings":[{"name":"WeekOneRule","value":{"type":"text","value":"dow9"}}],"read_names":["weekonerule"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"weekonerule","value":{"type":"text","value":"jan4"}}]} | invalid-setting diagnostic |
      | CFG-TEXT-SERIALIZEDFORM | {"settings":[{"name":"SerializedForm","value":{"type":"text","value":"2"}}],"read_names":["serializedform"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"serializedform","value":{"type":"text","value":"2"}}]} | no diagnostic |
      | CFG-TEXT-NUMERICDATEORDER | {"settings":[{"name":"NumericDateOrder","value":{"type":"text","value":"US"}}],"read_names":["numericdateorder"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"numericdateorder","value":{"type":"text","value":"US"}}]} | no diagnostic |
      | CFG-TEXT-SHORTYEARRULE | {"settings":[{"name":"ShortYearRule","value":{"type":"text","value":"C##"}}],"read_names":["shortyearrule"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"shortyearrule","value":{"type":"text","value":"89"}}]} | invalid-setting diagnostic |
      | CFG-TEXT-OMITTEDTIME | {"settings":[{"name":"OmittedTime","value":{"type":"text","value":"curr"}}],"read_names":["omittedtime"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"omittedtime","value":{"type":"text","value":"curr"}}]} | no diagnostic |
      | CFG-TEXT-PERIODSEP | {"settings":[{"name":"PeriodTimeSeparator","value":{"type":"text","value":"1"}}],"read_names":["periodtimeseparator"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"periodtimeseparator","value":{"type":"text","value":"1"}}]} | no diagnostic |
      | CFG-TEXT-MMMYYYY | {"settings":[{"name":"MonthYearOrder","value":{"type":"text","value":"last"}}],"read_names":["monthyearorder"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"monthyearorder","value":{"type":"text","value":"last"}}]} | no diagnostic |
      | CFG-TEXT-WORKWEEK | {"settings":[{"name":"BusinessWeekStart","value":{"type":"text","value":"2"}},{"name":"BusinessWeekEnd","value":{"type":"text","value":"6"}}],"read_names":["businessweekstart","businessweekend"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"businessweekstart","value":{"type":"text","value":"2"}},{"name":"businessweekend","value":{"type":"text","value":"6"}}]} | no diagnostic |
      | CFG-TEXT-WORKDAY24 | {"settings":[{"name":"BusinessDayAllHours","value":{"type":"text","value":"1"}}],"read_names":["businessdayallhours"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"businessdayallhours","value":{"type":"text","value":"1"}}]} | no diagnostic |
      | CFG-TEXT-WORKDAY-INVALID | {"settings":[{"name":"BusinessDayStart","value":{"type":"text","value":"18:00"}},{"name":"BusinessDayEnd","value":{"type":"text","value":"17:00"}}],"read_names":["businessdaystart","businessdayend"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"businessdaystart","value":{"type":"text","value":"09:00:00"}},{"name":"businessdayend","value":{"type":"text","value":"17:00:00"}}]} | invalid-setting diagnostic |
      | CFG-TEXT-NEARESTPREFERSLATER | {"settings":[{"name":"NearestPrefersLater","value":{"type":"text","value":"0"}}],"read_names":["nearestpreferslater"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"nearestpreferslater","value":{"type":"text","value":"0"}}]} | no diagnostic |
      | CFG-TEXT-ERASE-HOLIDAYS | {"settings":[{"name":"ClearHolidays","value":{"type":"text","value":""}}],"read_names":["clearholidays"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"clearholidays","value":{"type":"text","value":""}}]} | no diagnostic |
      | CFG-TEXT-ERASE-EVENTS | {"settings":[{"name":"ClearEvents","value":{"type":"text","value":""}}],"read_names":["clearevents"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"clearevents","value":{"type":"text","value":""}}]} | no diagnostic |
      | CFG-TEXT-REPEATRANGE | {"settings":[{"name":"RepeatRange","value":{"type":"text","value":"week"}}],"read_names":["repeatrange"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"repeatrange","value":{"type":"text","value":"week"}}]} | no diagnostic |
      | CFG-TEXT-MAXRECUR-INVALID | {"settings":[{"name":"RepeatSearchLimit","value":{"type":"text","value":"no"}}],"read_names":["repeatsearchlimit"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"repeatsearchlimit","value":{"type":"text","value":"no"}}]} | no diagnostic |
      | CFG-TEXT-RUNNINGCLOCK | {"settings":[{"name":"RunningClock","value":{"type":"text","value":"2040-02-29-12:34:56,Etc/UTC"}}],"read_names":["runningclock"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"runningclock","value":{"type":"number","value":1}}]} | no diagnostic |
      | CFG-TEXT-FIXEDCLOCK | {"settings":[{"name":"FixedClock","value":{"type":"text","value":"2040-02-29-12:34:56,Etc/UTC"}}],"read_names":["fixedclock"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"fixedclock","value":{"type":"number","value":1}}]} | no diagnostic |
      | CFG-TEXT-POSIX | {"settings":[{"name":"PosixDirectives","value":{"type":"text","value":"1"}}],"read_names":["posixdirectives"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"posixdirectives","value":{"type":"text","value":"1"}}]} | no diagnostic |
      | CFG-TEXT-TZ-INVALID | {"settings":[{"name":"TZ","value":{"type":"text","value":"No/Such_Zone"}}],"read_names":["tz"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"tz","value":{"type":"text","value":""}}]} | invalid-zone diagnostic |
      | CFG-TEXT-JANUARYFIRSTRULE | {"settings":[{"name":"JanuaryFirstRule","value":{"type":"text","value":"1"}}],"read_names":["januaryfirstrule"]} | {"apply_result":{"type":"absent"},"stored":[{"name":"januaryfirstrule","value":{"type":"text","value":""}}]} | deprecated-setting diagnostic |
