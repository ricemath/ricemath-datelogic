@scripted-cases
Feature: Date text forms at the edges of the parser

  English ASCII profile, non-US numeric date order, local zone Etc/UTC and fixed
  clock 2040-02-28 10:20:30.

  Scenario: SCR-PAR-001 morning hour other than twelve
    Given a date "d"
    Then "d" answers "parse" with ["3:15 am"] as 0
    And "d" answers "value" as "2040-02-28 03:15:00"

  Scenario: SCR-PAR-002 morning hour with a written date
    Given a date "d"
    Then "d" answers "parse" with ["Jan 2 2041 3:15 am"] as 0
    And "d" answers "value" as "2041-01-02 03:15:00"

  Scenario: SCR-PAR-003 time of day only as end of day
    Given a date "d"
    When "d" does "parse" with ["2041-01-02 03:04:05"]
    Then "d" answers "parse-time" with ["24:00:00"] as 0
    And "d" answers "value" as "2041-01-02 00:00:00"

  Scenario: SCR-PAR-004 end of day without seconds
    Given a date "d"
    When "d" does "parse" with ["2041-01-02 03:04:05"]
    Then "d" answers "parse-time" with ["24:00"] as 0
    And "d" answers "value" as "2041-01-02 00:00:00"

  Scenario: SCR-PAR-005 end of day with the standard formats switched off
    Given a date "d"
    When "d" does "parse" with ["2041-01-02 03:04:05"]
    Then "d" answers "parse-time" with ["24:00:00", "skip-iso"] as 0
    And "d" answers "value" as "2041-01-03 00:00:00"

  Scenario: SCR-PAR-006 a zone name with no date
    Given a date "d"
    Then "d" answers "parse" with ["America/Chicago"] as 1
    And the error of "d" is "parse/unrecognized"

  Scenario: SCR-PAR-007 a numeric offset that no zone has
    Given a date "d"
    Then "d" answers "parse" with ["2041-01-02 10:00 +03:17"] as 1
    And the error of "d" is "parse/unknown-zone"

  Scenario: SCR-PAR-008 an offset that contradicts the zone on that date
    Given a date "d"
    Then "d" answers "parse" with ["2041-07-01 12:00 -06:00 America/Chicago"] as 1
    And the error of "d" is "parse/unrecognized"

  Scenario: SCR-PAR-009 an abbreviation of another zone
    Given a date "d"
    Then "d" answers "parse" with ["2041-07-01 12:00 CDT America/New_York"] as 1
    And the error of "d" is "parse/unrecognized"

  Scenario: SCR-PAR-010 a clock time and an hour offset together
    Given a date "d"
    Then "d" answers "parse" with ["10:00 in 2 hours"] as 1
    And the error of "d" is "parse/two-times"

  Scenario: SCR-PAR-011 an offset longer than ten thousand years
    Given a date "d"
    Then "d" answers "parse" with ["in 20000 years"] as 1
    And the error of "d" is "parse/offset-too-large"

  Scenario: SCR-PAR-012 a weekday beside a day offset
    Given a date "d"
    Then "d" answers "parse" with ["in 2 days on Friday"] as 1
    And the error of "d" is "parse/weekday-not-allowed"

  Scenario: SCR-PAR-013 a fifth weekday that the month lacks
    Given a date "d"
    Then "d" answers "parse" with ["5th Monday in February 2041"] as 1
    And the error of "d" is "parse/unrecognized"

  Scenario: SCR-PAR-014 week number zero
    Given a date "d"
    Then "d" answers "parse" with ["sunday week 0 in 2041"] as 1
    And the error of "d" is "parse/unrecognized"

  Scenario: SCR-PAR-015 the word last with no unit
    Given a date "d"
    Then "d" answers "parse" with ["last 2041"] as 1
    And the error of "d" is "parse/unrecognized"

  Scenario: SCR-PAR-016 words that match no form
    Given a date "d"
    Then "d" answers "parse" with ["foo day"] as 1
    And the error of "d" is "parse/unrecognized"

  Scenario: SCR-PAR-017 a holiday name with no holiday definitions
    Given a date "d"
    Then "d" answers "parse" with ["Christmas 2041"] as 1
    And the error of "d" is "parse/unrecognized"

  Scenario: SCR-PAR-018 a summer abbreviation on a winter date after now
    Given a date "d"
    Then "d" answers "parse" with ["now EDT"] as 1
    And the error of "d" is "parse/unrecognized"

  Scenario: SCR-PAR-019 a summer abbreviation on a winter date after an epoch count
    Given a date "d"
    Then "d" answers "parse" with ["epoch 100 CEST"] as 1
    And the error of "d" is "parse/unrecognized"

  Scenario: SCR-PAR-020 first weekday of a year
    Given a date "d"
    Then "d" answers "parse" with ["1st Friday in 2041"] as 0
    And "d" answers "value" as "2041-01-04 00:00:00"

  Scenario: SCR-PAR-021 weekday of a numbered week
    Given a date "d"
    Then "d" answers "parse" with ["sunday week 22 in 2041"] as 0
    And "d" answers "value" as "2041-06-02 00:00:00"

  Scenario: SCR-PAR-022 first weekday of a month
    Given a date "d"
    Then "d" answers "parse" with ["1st Monday in February 2041"] as 0
    And "d" answers "value" as "2041-02-04 00:00:00"

  Scenario: SCR-PAR-023 an ordinal week after the word in
    Given a date "d"
    Then "d" answers "parse" with ["in 3rd week"] as 0
    And "d" answers "value" as "2040-03-20 10:20:30"

  Scenario: SCR-PAR-024 now in an abbreviated zone
    Given a date "d"
    Then "d" answers "parse" with ["now EST"] as 0
    And "d" answers "value" as "2040-02-28 05:20:30"

  Scenario: SCR-PAR-025 now in a named zone
    Given a date "d"
    Then "d" answers "parse" with ["now America/Chicago"] as 0
    And "d" answers "value" as "2040-02-28 04:20:30"

  Scenario: SCR-PAR-026 now at an offset
    Given a date "d"
    Then "d" answers "parse" with ["now +05:00"] as 0
    And "d" answers "value" as "2040-02-28 15:20:30"

  Scenario: SCR-PAR-027 epoch seconds in an abbreviated zone
    Given a date "d"
    Then "d" answers "parse" with ["epoch 100 EST"] as 0
    And "d" answers "value" as "1969-12-31 19:01:40"

  Scenario: SCR-PAR-028 epoch seconds at an offset
    Given a date "d"
    Then "d" answers "parse" with ["epoch 100 +05:00"] as 0
    And "d" answers "value" as "1970-01-01 05:01:40"

  Scenario: SCR-PAR-029 epoch seconds with an abbreviation shared by several zones
    Given a date "d"
    Then "d" answers "parse" with ["epoch 100 IST"] as 0
    And "d" answers "value" as "1970-01-01 05:31:40"

  Scenario: SCR-PAR-030 two digits read as a century
    Given a date "d"
    Then "d" answers "parse" with ["20"] as 0
    And "d" answers "value" as "2000-01-01 00:00:00"

  Scenario: SCR-PAR-031 year before a month name is refused
    Given a date "d"
    Then "d" answers "parse" with ["2041 Dec"] as 1
    And "d" answers "value" as null

  Scenario: SCR-PAR-032 the last week of a year is not a date form
    Given a date "d"
    Then "d" answers "parse" with ["last week in 2041"] as 1
    And "d" answers "value" as null

  Scenario: SCR-PAR-033 full month name and year taken as the first day
    Given a date "d"
    When "d" does "configure" with ["monthyearorder", "first"]
    Then "d" answers "parse" with ["December 2041"] as 0
    And "d" answers "value" as "2041-12-01 00:00:00"

  Scenario: SCR-PAR-034 full month name and year taken as the last day
    Given a date "d"
    When "d" does "configure" with ["monthyearorder", "last"]
    Then "d" answers "parse" with ["December 2041"] as 0
    And "d" answers "value" as "2041-12-31 23:59:59"

  Scenario: SCR-PAR-035 short month name, slash and year taken as the first day
    Given a date "d"
    When "d" does "configure" with ["monthyearorder", "first"]
    Then "d" answers "parse" with ["Dec/2041"] as 0
    And "d" answers "value" as "2041-12-01 00:00:00"

  Scenario: SCR-PAR-036 short month name, slash and year taken as the last day
    Given a date "d"
    When "d" does "configure" with ["monthyearorder", "last"]
    Then "d" answers "parse" with ["Dec/2041"] as 0
    And "d" answers "value" as "2041-12-31 23:59:59"

  Scenario: SCR-PAR-037 month and year text followed by replacing the time
    Given a date "d"
    When "d" does "parse" with ["Dec 2041"]
    Then "d" answers "replace" with ["time", [1, 2, 3]] as 0
    And "d" answers "value" as "2041-12-20 01:02:03"

  Scenario: SCR-PAR-038 month and year text followed by replacing date and time
    Given a date "d"
    When "d" does "parse" with ["Dec 2041"]
    Then "d" answers "replace" with ["date", [2042, 1, 2, 3, 4, 5]] as 0
    And "d" answers "value" as "2042-01-02 03:04:05"

  Scenario: SCR-PAR-039 month and year text followed by replacing the zoned date
    Given a date "d"
    When "d" does "parse" with ["Dec 2041"]
    Then "d" answers "replace" with ["zdate", [2042, 1, 2, 3, 4, 5]] as 0
    And "d" answers "value" as "2042-01-02 03:04:05"

  Scenario: SCR-PAR-040 Monday of a week when weeks start on Sunday
    Given a date "d"
    When "d" does "configure" with ["firstweekday", 7]
    Then "d" answers "parse" with ["Monday week 10 2041"] as 0
    And "d" answers "value" as "2041-03-04 00:00:00"

  Scenario: SCR-PAR-041 Sunday of a week when weeks start on Sunday
    Given a date "d"
    When "d" does "configure" with ["firstweekday", 7]
    Then "d" answers "parse" with ["Sunday week 10 2041"] as 0
    And "d" answers "value" as "2041-03-03 00:00:00"

  Scenario: SCR-PAR-042 ISO week day when weeks start on Sunday
    Given a date "d"
    When "d" does "configure" with ["firstweekday", 7]
    Then "d" answers "parse" with ["2041-W10-1"] as 0
    And "d" answers "value" as "2041-03-03 00:00:00"

  Scenario: SCR-PAR-043 weekday beside a week offset when weeks start on Sunday
    Given a date "d"
    When "d" does "configure" with ["firstweekday", 7]
    Then "d" answers "parse" with ["in 1 week on Monday"] as 0
    And "d" answers "value" as "2040-03-05 10:20:30"

  Scenario: SCR-PAR-044 next week with a weekday when weeks start on Sunday
    Given a date "d"
    When "d" does "configure" with ["firstweekday", 7]
    Then "d" answers "parse" with ["next week Sunday"] as 0
    And "d" answers "value" as "2040-03-04 10:20:30"

  Scenario: SCR-PAR-045 a holiday of one year asked in that year
    Given the definitions ["*Holidays", "2040/7/4 = Special", "7/5 = Yearly Day"]
    And a date "d"
    Then "d" answers "parse" with ["Special 2040"] as 0
    And "d" answers "value" as "2040-07-04 00:00:00"

  Scenario: SCR-PAR-046 a holiday of one year asked in another year
    Given the definitions ["*Holidays", "2040/7/4 = Special", "7/5 = Yearly Day"]
    And a date "d"
    Then "d" answers "parse" with ["Special 2050"] as 1
    And the error of "d" is "parse/unrecognized"

  Scenario: SCR-PAR-047 a yearly holiday asked by name and year
    Given the definitions ["*Holidays", "2040/7/4 = Special", "7/5 = Yearly Day"]
    And a date "d"
    Then "d" answers "parse" with ["Yearly Day 2050"] as 0
    And "d" answers "value" as "2050-05-07 00:00:00"

  Scenario: SCR-PAR-048 bytes that are not valid UTF-8 under a UTF-8 setting
    Given a date "d"
    When "d" does "configure" with ["encoding", "utf-8"]
    Then "d" answers "parse" with ["\u00ff\u00fe"] as 1
    And the error of "d" is "parse/unrecognized"

  Scenario: SCR-PAR-049 a week date with a one-digit year is rejected
    Given a date "d"
    Then "d" answers "parse" with ["-9-W02-3"] as 1
    And the error of "d" is "parse/unrecognized"
