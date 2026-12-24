@date-set
Feature: Replacing one civil or clock field

  English ASCII profile, non-US numeric date order, local zone Etc/UTC and fixed
  clock 2040-02-28 10:20:30. A valid value is read before the request; an
  unset or error-bearing value is not. After the request the stored text,
  stored fields, local reading and UTC reading are taken in that order.

  Scenario Outline: Accepted replacement: <case>
    Given the stored date <initial>
    When I apply the replacement <request>
    Then the replacement status is <status>
    And the error before the request is <before>
    And the request error is <error>
    And the stored date text is <stored>
    And the stored fields are <fields>
    And the local reading is <local>
    And the UTC reading is <utc>
    And the error after all readings is <after>

    Examples:
      | case | initial | request | status | before | error | stored | fields | local | utc | after |
      | DSET-FIELD-001-YEAR | valid "2040-02-29 16:05:09 America/Chicago" | selector text "y"; arguments [number 2044] | 0 | "" | "" | "2044022916:05:09" | "2044-02-29 16:05:09" | "2044-02-29 22:05:09" | "2044-02-29 22:05:09" | "" |
      | DSET-FIELD-002-MONTH | valid "2040-02-29 16:05:09 America/Chicago" | selector text "m"; arguments [number 1] | 0 | "" | "" | "2040012916:05:09" | "2040-01-29 16:05:09" | "2040-01-29 22:05:09" | "2040-01-29 22:05:09" | "" |
      | DSET-FIELD-003-DAY | valid "2040-02-29 16:05:09 America/Chicago" | selector text "d"; arguments [number 1] | 0 | "" | "" | "2040020116:05:09" | "2040-02-01 16:05:09" | "2040-02-01 22:05:09" | "2040-02-01 22:05:09" | "" |
      | DSET-FIELD-004-HOUR-ZERO | valid "2040-02-29 16:05:09 America/Chicago" | selector text "h"; arguments [number 0] | 0 | "" | "" | "2040022900:05:09" | "2040-02-29 00:05:09" | "2040-02-29 06:05:09" | "2040-02-29 06:05:09" | "" |
      | DSET-FIELD-005-MINUTE-ZERO | valid "2040-02-29 16:05:09 America/Chicago" | selector text "mn"; arguments [number 0] | 0 | "" | "" | "2040022916:00:09" | "2040-02-29 16:00:09" | "2040-02-29 22:00:09" | "2040-02-29 22:00:09" | "" |
      | DSET-FIELD-006-SECOND-ZERO | valid "2040-02-29 16:05:09 America/Chicago" | selector text "s"; arguments [number 0] | 0 | "" | "" | "2040022916:05:00" | "2040-02-29 16:05:00" | "2040-02-29 22:05:00" | "2040-02-29 22:05:00" | "" |
      | DSET-FIELD-020-UPPERCASE | valid "2040-02-29 16:05:09 America/Chicago" | selector text "D"; arguments [number 1] | 0 | "" | "" | "2040020116:05:09" | "2040-02-01 16:05:09" | "2040-02-01 22:05:09" | "2040-02-01 22:05:09" | "" |
      | DSET-FIELD-028-OVERLAP-STANDARD | valid "2024-11-03 00:30:00 America/New_York" | selector text "h"; arguments [number 1, number 0] | 0 | "" | "" | "2024110301:30:00" | "2024-11-03 01:30:00" | "2024-11-03 06:30:00" | "2024-11-03 06:30:00" | "" |
      | DSET-FIELD-029-OVERLAP-DAYLIGHT | valid "2024-11-03 00:30:00 America/New_York" | selector text "h"; arguments [number 1, number 1] | 0 | "" | "" | "2024110301:30:00" | "2024-11-03 01:30:00" | "2024-11-03 05:30:00" | "2024-11-03 05:30:00" | "" |
      | DSET-FIELD-027-OVERLAP-DEFAULT | valid "2024-11-03 00:30:00 America/New_York" | selector text "h"; arguments [number 1] | 0 | "" | "" | "2024110301:30:00" | "2024-11-03 01:30:00" | "2024-11-03 05:30:00" | "2024-11-03 05:30:00" | "" |
      | DSET-FIELD-008-MONTH-ZERO | valid "2040-02-29 16:05:09 America/Chicago" | selector text "m"; arguments [number 0] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-009-DAY-ZERO | valid "2040-02-29 16:05:09 America/Chicago" | selector text "d"; arguments [number 0] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-010-MONTH-13 | valid "2040-02-29 16:05:09 America/Chicago" | selector text "m"; arguments [number 13] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-011-DAY-31-WIDE | valid "2040-02-29 16:05:09 America/Chicago" | selector text "d"; arguments [number 31] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-012-DAY-32 | valid "2040-02-29 16:05:09 America/Chicago" | selector text "d"; arguments [number 32] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-013-HOUR-24 | valid "2040-02-29 16:05:09 America/Chicago" | selector text "h"; arguments [number 24] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-014-MINUTE-60 | valid "2040-02-29 16:05:09 America/Chicago" | selector text "mn"; arguments [number 60] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-015-SECOND-60 | valid "2040-02-29 16:05:09 America/Chicago" | selector text "s"; arguments [number 60] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-016-NONNUMERIC | valid "2040-02-29 16:05:09 America/Chicago" | selector text "d"; arguments [text "nope"] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-017-ABSENT | valid "2040-02-29 16:05:09 America/Chicago" | selector text "d"; arguments [absent] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-033-ISDST-TWO | valid "2040-02-29 16:05:09 America/New_York" | selector text "d"; arguments [number 1, number 2] | 0 | "" | "" | "2040020116:05:09" | "2040-02-01 16:05:09" | "2040-02-01 21:05:09" | "2040-02-01 21:05:09" | "" |
      | DSET-FIELD-034-NEGATIVE-DAY | valid "2040-02-29 16:05:09 America/New_York" | selector text "d"; arguments [number -1] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |

  Scenario Outline: Refused replacement empties the value: <case>
    Given the stored date <initial>
    When I apply the replacement <request>
    Then the replacement status is <status>
    And the error before the request is <before>
    And the request error is <error>
    And the stored date text is <stored>
    And the stored fields are <fields>
    And the local reading is <local>
    And the UTC reading is <utc>
    And the error after all readings is <after>

    Examples:
      | case | initial | request | status | before | error | stored | fields | local | utc | after |
      | DSET-FIELD-007-YEAR-ZERO | valid "2040-02-29 16:05:09 America/Chicago" | selector text "y"; arguments [number 0] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-018-OMITTED-VALUE | valid "2040-02-29 16:05:09 America/Chicago" | selector text "d"; arguments [] | 1 | "" | "set/invalid-arguments" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-019-EXTRA-ARGUMENT | valid "2040-02-29 16:05:09 America/Chicago" | selector text "d"; arguments [number 1, number 0, text "extra"] | 1 | "" | "set/invalid-arguments" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-021-UNKNOWN | valid "2040-02-29 16:05:09 America/Chicago" | selector text "bogus"; arguments [number 1] | 1 | "" | "set/unknown-field" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-022-EMPTY-NAME | valid "2040-02-29 16:05:09 America/Chicago" | selector text ""; arguments [number 1] | 1 | "" | "set/unknown-field" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-023-OMITTED-NAME | valid "2040-02-29 16:05:09 America/Chicago" | selector omitted; arguments [] | 1 | "" | "set/unknown-field" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-024-MULTIPLE-FIELDS | valid "2040-02-29 16:05:09 America/Chicago" | selector text "y"; arguments [number 2044, text "m", number 1] | 1 | "" | "set/invalid-arguments" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-025-UNSET-VALUE | unset | selector text "d"; arguments [number 1] | 1 | "" | "" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-026-ERROR-VALUE | valid "2040-02-29 16:05:09 Etc/UTC", then parse "not a valid date phrase" | selector text "d"; arguments [number 1] | 1 | "parse/unrecognized" | "parse/unrecognized" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-030-SCR-DEFAULT | valid "2024-03-10 01:30:00 America/New_York" | selector text "h"; arguments [number 2] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-031-SCR-STANDARD | valid "2024-03-10 01:30:00 America/New_York" | selector text "h"; arguments [number 2, number 0] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |
      | DSET-FIELD-032-SCR-DAYLIGHT | valid "2024-03-10 01:30:00 America/New_York" | selector text "h"; arguments [number 2, number 1] | 1 | "" | "set/invalid-date" | "" | "" | "" | "" | "value/no-value" |
