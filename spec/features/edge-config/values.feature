@edge-config
Feature: Setting values at and beyond their limits
  A refused value is reported and does not replace the old one.
  Cell notation: {U+00A0} is that character, {200 x ab} is "ab" 200 times (SPACE is a
  blank there) and {nothing} is empty text.

  Scenario Outline: EC-VAL Values at and beyond the limits of a setting, case <case>
    Given the clock stands at "2040-02-28 10:20:30" in zone "Etc/UTC"
    When I change the setting "<name>" to "<value>"
    Then the setting is accepted

    Examples:
      | case | name | value |
      | EC-VAL-001 | FirstWeekday | 1 |
      | EC-VAL-002 | FirstWeekday | 7 |
      | EC-VAL-015 | BusinessWeekStart | 1 |
      | EC-VAL-016 | BusinessWeekStart | 4 |
      | EC-VAL-024 | BusinessWeekEnd | 2 |
      | EC-VAL-025 | BusinessWeekEnd | 7 |
      | EC-VAL-032 | BusinessDayStart | 0 |
      | EC-VAL-033 | BusinessDayStart | 00:00 |
      | EC-VAL-034 | BusinessDayStart | 0:00 |
      | EC-VAL-035 | BusinessDayStart | 00:00:00 |
      | EC-VAL-036 | BusinessDayStart | 16:59:59 |
      | EC-VAL-037 | BusinessDayStart | 8:30 |
      | EC-VAL-038 | BusinessDayStart | 0830 |
      | EC-VAL-048 | BusinessDayEnd | 24:00 |
      | EC-VAL-049 | BusinessDayEnd | 24:00:00 |
      | EC-VAL-050 | BusinessDayEnd | 24 |
      | EC-VAL-051 | BusinessDayEnd | 08:00:01 |
      | EC-VAL-052 | BusinessDayEnd | 23:59:59 |
      | EC-VAL-060 | BusinessDayAllHours | 0 |
      | EC-VAL-061 | BusinessDayAllHours | 1 |
      | EC-VAL-062 | ShortYearRule | 0 |
      | EC-VAL-063 | ShortYearRule | 1 |
      | EC-VAL-064 | ShortYearRule | 99 |
      | EC-VAL-065 | ShortYearRule | 100 |
      | EC-VAL-066 | ShortYearRule | c |
      | EC-VAL-067 | ShortYearRule | C |
      | EC-VAL-068 | ShortYearRule | c19 |
      | EC-VAL-069 | ShortYearRule | c0000 |
      | EC-VAL-070 | ShortYearRule | c9999 |
      | EC-VAL-071 | ShortYearRule | c99 |
      | EC-VAL-072 | ShortYearRule | c00 |
      | EC-VAL-081 | OmittedTime | midnight |
      | EC-VAL-082 | OmittedTime | curr |
      | EC-VAL-083 | OmittedTime | MIDNIGHT |
      | EC-VAL-084 | OmittedTime | Curr |
      | EC-VAL-090 | MonthYearOrder | first |
      | EC-VAL-091 | MonthYearOrder | last |
      | EC-VAL-092 | MonthYearOrder | First |
      | EC-VAL-093 | MonthYearOrder | {nothing} |
      | EC-VAL-097 | RepeatRange | none |
      | EC-VAL-098 | RepeatRange | day |
      | EC-VAL-099 | RepeatRange | week |
      | EC-VAL-100 | RepeatRange | month |
      | EC-VAL-101 | RepeatRange | year |
      | EC-VAL-102 | RepeatRange | all |
      | EC-VAL-107 | RepeatSearchLimit | 1 |
      | EC-VAL-108 | RepeatSearchLimit | 1000000 |
      | EC-VAL-114 | WeekOneRule | jan1 |
      | EC-VAL-115 | WeekOneRule | jan7 |
      | EC-VAL-116 | WeekOneRule | dow1 |
      | EC-VAL-117 | WeekOneRule | dow7 |
      | EC-VAL-118 | WeekOneRule | firstweekday |
      | EC-VAL-128 | Language | English |
      | EC-VAL-129 | Language | english |
      | EC-VAL-130 | Language | ENGLISH |
      | EC-VAL-131 | Language | en |
      | EC-VAL-132 | Language | EN_US |
      | EC-VAL-133 | Language | Norwegian |
      | EC-VAL-134 | Language | nb_NO |
      | EC-VAL-135 | Language | Nederlands |
      | EC-VAL-136 | Language | sv |
      | EC-VAL-137 | Language | tr_TR |
      | EC-VAL-147 | Encoding | utf-8 |
      | EC-VAL-148 | Encoding | UTF8 |
      | EC-VAL-149 | Encoding | utf8 |
      | EC-VAL-150 | Encoding | latin1 |
      | EC-VAL-151 | Encoding | ISO-8859-15 |
      | EC-VAL-152 | Encoding | cp1252 |
      | EC-VAL-153 | Encoding | koi8-r |
      | EC-VAL-154 | Encoding | ascii |
      | EC-VAL-155 | Encoding | utf-16 |
      | EC-VAL-156 | Encoding | shiftjis |
      | EC-VAL-157 | Encoding | {nothing} |
      | EC-VAL-158 | Encoding | , |
      | EC-VAL-159 | Encoding | utf-8,latin1 |
      | EC-VAL-165 | NumericDateOrder | US |
      | EC-VAL-166 | NumericDateOrder | non-US |
      | EC-VAL-167 | PeriodTimeSeparator | 0 |
      | EC-VAL-168 | PeriodTimeSeparator | 1 |
      | EC-VAL-169 | NearestPrefersLater | 0 |
      | EC-VAL-170 | NearestPrefersLater | 1 |
      | EC-VAL-171 | PosixDirectives | 0 |
      | EC-VAL-172 | PosixDirectives | 1 |
      | EC-VAL-173 | SerializedForm | 0 |
      | EC-VAL-174 | SerializedForm | 1 |
      | EC-VAL-175 | SerializedForm | 2 |
      | EC-VAL-178 | FixedClock | 2041-10-17-05:06:07 |
      | EC-VAL-179 | FixedClock | 2041101705:06:07 |
      | EC-VAL-180 | FixedClock | 2041-10-17-05:06:07,Asia/Tokyo |
      | EC-VAL-181 | FixedClock | 2040-02-29-00:00:00 |
      | EC-VAL-182 | FixedClock | 2041-10-17-05:06:07,EST |
      | EC-VAL-183 | FixedClock | now |
      | EC-VAL-184 | FixedClock | now,Asia/Tokyo |
      | EC-VAL-185 | FixedClock | zone,Asia/Tokyo |
      | EC-VAL-201 | ClearHolidays | 1 |
      | EC-VAL-202 | ClearHolidays | 0 |
      | EC-VAL-205 | firstweekday | 7 |
      | EC-VAL-210 | ClearEvents | 1 |
      | EC-VAL-211 | ClearEvents | 0 |

  Scenario Outline: EC-VAL Values at and beyond the limits of a setting, case <case> (refused)
    Given the clock stands at "2040-02-28 10:20:30" in zone "Etc/UTC"
    When I change the setting "<name>" to "<value>"
    Then the setting is refused

    Examples:
      | case | name | value |
      | EC-VAL-003 | FirstWeekday | 0 |
      | EC-VAL-004 | FirstWeekday | 8 |
      | EC-VAL-005 | FirstWeekday | -1 |
      | EC-VAL-006 | FirstWeekday | 1.5 |
      | EC-VAL-008 | FirstWeekday | {nothing} |
      | EC-VAL-011 | FirstWeekday | one |
      | EC-VAL-012 | FirstWeekday | １ |
      | EC-VAL-014 | FirstWeekday | 99999999999999999999 |
      | EC-VAL-017 | BusinessWeekStart | 0 |
      | EC-VAL-018 | BusinessWeekStart | 5 |
      | EC-VAL-019 | BusinessWeekStart | 6 |
      | EC-VAL-020 | BusinessWeekStart | 8 |
      | EC-VAL-021 | BusinessWeekStart | {nothing} |
      | EC-VAL-022 | BusinessWeekStart | Monday |
      | EC-VAL-026 | BusinessWeekEnd | 1 |
      | EC-VAL-027 | BusinessWeekEnd | 0 |
      | EC-VAL-028 | BusinessWeekEnd | 8 |
      | EC-VAL-029 | BusinessWeekEnd | {nothing} |
      | EC-VAL-030 | BusinessWeekEnd | Friday |
      | EC-VAL-031 | BusinessWeekEnd | 7.0 |
      | EC-VAL-040 | BusinessDayStart | 17:00:01 |
      | EC-VAL-041 | BusinessDayStart | 24:00 |
      | EC-VAL-042 | BusinessDayStart | -1 |
      | EC-VAL-043 | BusinessDayStart | 8am |
      | EC-VAL-044 | BusinessDayStart | {nothing} |
      | EC-VAL-045 | BusinessDayStart | 8:60 |
      | EC-VAL-046 | BusinessDayStart | 8:30:60 |
      | EC-VAL-047 | BusinessDayStart | 8:5 |
      | EC-VAL-054 | BusinessDayEnd | 07:59:59 |
      | EC-VAL-055 | BusinessDayEnd | 24:01 |
      | EC-VAL-056 | BusinessDayEnd | 25 |
      | EC-VAL-057 | BusinessDayEnd | 5pm |
      | EC-VAL-058 | BusinessDayEnd | {nothing} |
      | EC-VAL-059 | BusinessDayEnd | 17:60 |
      | EC-VAL-073 | ShortYearRule | -1 |
      | EC-VAL-074 | ShortYearRule | {nothing} |
      | EC-VAL-075 | ShortYearRule | c1 |
      | EC-VAL-076 | ShortYearRule | c123 |
      | EC-VAL-077 | ShortYearRule | c12345 |
      | EC-VAL-078 | ShortYearRule | x19 |
      | EC-VAL-079 | ShortYearRule | 89.5 |
      | EC-VAL-080 | ShortYearRule | cc |
      | EC-VAL-085 | OmittedTime | {nothing} |
      | EC-VAL-086 | OmittedTime | now |
      | EC-VAL-087 | OmittedTime | current |
      | EC-VAL-088 | OmittedTime | 12:00 |
      | EC-VAL-089 | OmittedTime | 0 |
      | EC-VAL-094 | MonthYearOrder | 1 |
      | EC-VAL-095 | MonthYearOrder | middle |
      | EC-VAL-096 | MonthYearOrder | firstweekday |
      | EC-VAL-103 | RepeatRange | {nothing} |
      | EC-VAL-104 | RepeatRange | days |
      | EC-VAL-105 | RepeatRange | hour |
      | EC-VAL-106 | RepeatRange | decade |
      | EC-VAL-119 | WeekOneRule | jan0 |
      | EC-VAL-120 | WeekOneRule | jan8 |
      | EC-VAL-121 | WeekOneRule | jan04 |
      | EC-VAL-122 | WeekOneRule | dow0 |
      | EC-VAL-123 | WeekOneRule | dow8 |
      | EC-VAL-124 | WeekOneRule | {nothing} |
      | EC-VAL-125 | WeekOneRule | jan 4 |
      | EC-VAL-126 | WeekOneRule | 4 |
      | EC-VAL-127 | WeekOneRule | {U+0020}jan4 |
      | EC-VAL-138 | Language | {nothing} |
      | EC-VAL-139 | Language | Englisch |
      | EC-VAL-140 | Language | en-US |
      | EC-VAL-141 | Language | e |
      | EC-VAL-142 | Language | English{U+0020} |
      | EC-VAL-143 | Language | de_AT |
      | EC-VAL-144 | Language | no |
      | EC-VAL-145 | Language | zh |
      | EC-VAL-146 | Language | ../english |
      | EC-VAL-160 | Encoding | utf-9 |
      | EC-VAL-161 | Encoding | none |
      | EC-VAL-164 | Encoding | {U+0020}bogus |
      | EC-VAL-187 | FixedClock | 2041-10-17 |
      | EC-VAL-188 | FixedClock | 2041-10-17 05:06:07 |
      | EC-VAL-190 | FixedClock | 2041-10-17-05:06 |
      | EC-VAL-192 | FixedClock | {nothing} |
      | EC-VAL-193 | FixedClock | today |
      | EC-VAL-194 | FixedClock | 2041-10-17-05:06:07, |
      | EC-VAL-195 | FixedClock | 2041-10-17-05:06:07,Mars/Base |
      | EC-VAL-196 | FixedClock | 2041-10-17T05:06:07 |
      | EC-VAL-197 | FixedClock | 0000-01-01-00:00:00 |
      | EC-VAL-198 | SettingsFile | /nonexistent.cnf |
      | EC-VAL-199 | SettingsFile | / |
      | EC-VAL-203 | NoSuchName | 1 |
      | EC-VAL-204 | NoSuchName | {nothing} |
      | EC-VAL-206 | firstweekday | 9 |
      | EC-VAL-207 | JanuaryFirstRule | 0 |
      | EC-VAL-208 | JanuaryFirstRule | 1 |
      | EC-VAL-209 | JanuaryFirstRule | 2 |
      | EC-VAL-212 | RunningClock | garbage |
      | EC-VAL-214 | TZ | UTC |
      | EC-VAL-215 | TZ | Nowhere/City |
      | EC-VAL-039 | BusinessDayStart | 17:00 |
      | EC-VAL-053 | BusinessDayEnd | 08:00 |
      | EC-VAL-109 | RepeatSearchLimit | 0 |
      | EC-VAL-110 | RepeatSearchLimit | -1 |
      | EC-VAL-111 | RepeatSearchLimit | x |
      | EC-VAL-112 | RepeatSearchLimit | {nothing} |
      | EC-VAL-113 | RepeatSearchLimit | 1.5 |
      | EC-VAL-162 | Encoding | utf-8;latin1 |
      | EC-VAL-163 | Encoding | utf-8,latin1,ascii |
      | EC-VAL-176 | SerializedForm | 3 |
      | EC-VAL-177 | SerializedForm | -1 |
      | EC-VAL-186 | FixedClock | 2041-02-29-00:00:00 |
      | EC-VAL-191 | FixedClock | 2041-13-01-00:00:00 |
      | EC-VAL-213 | RunningClock | 2041-02-29-00:00:00 |

  Scenario Outline: EC-VAL Values at and beyond the limits of a setting - readings that differ from plain expectation, case <case>
    Given the clock stands at "2040-02-28 10:20:30" in zone "Etc/UTC"
    When I change the setting "<name>" to "<value>"
    Then the setting is accepted

    Examples:
      | case | name | value |
      | EC-VAL-007 | FirstWeekday | 07 |
      | EC-VAL-009 | FirstWeekday | {U+0020}1 |
      | EC-VAL-010 | FirstWeekday | 1{U+0020} |
      | EC-VAL-013 | FirstWeekday | 1{U+000A} |
      | EC-VAL-023 | BusinessWeekStart | 02 |
      | EC-VAL-189 | FixedClock | 2041-10-17-24:00:00 |
      | EC-VAL-200 | SettingsFile | {nothing} |
