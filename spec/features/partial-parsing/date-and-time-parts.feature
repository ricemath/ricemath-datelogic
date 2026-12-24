@partial-parsing
Feature: Change only the date or time part of a date-time value
  Every example starts in a fresh English context.

  Background:
    Given the local time zone is "Etc/UTC"
    And the fixed date-time is "2040-02-28 10:20:30 Etc/UTC"
    And numeric dates use month/day/year order
    And omitted clock fields default to midnight

  Scenario Outline: Change the date part while applying stored defaults for <case>
    Given the stored date-time is "<initial>"
    When I request date-only parsing of "<text>" with no parser gates
    Then the numeric status is 0
    And the value is local date-time "<result>"
    And the error text is empty

    Examples:
      | case       | initial                     | text                   | result                      |
      | PP-DATE-01 | unset                       | 2040-02-29             | 2040-02-29 00:00:00 Etc/UTC |
      | PP-DATE-02 | 2039-12-31 07:08:09 Etc/UTC | 2040-02-29             | 2040-02-29 07:08:09 Etc/UTC |
      | PP-DATE-03 | 2039-12-31 07:08:09 Etc/UTC | March 1 2040           | 2040-03-01 07:08:09 Etc/UTC |
      | PP-DATE-04 | 2039-12-31 07:08:09 Etc/UTC | 2040-02                | 2040-02-01 07:08:09 Etc/UTC |
      | PP-DATE-05 | 2039-12-31 07:08:09 Etc/UTC | Wednesday              | 2040-02-29 07:08:09 Etc/UTC |
      | PP-DATE-06 | 2039-12-31 07:08:09 Etc/UTC | tomorrow               | 2040-02-29 07:08:09 Etc/UTC |
      | PP-DATE-13 | 2039-12-31 07:08:09 Etc/UTC | last day in March 2040 | 2040-03-31 07:08:09 Etc/UTC |

  Scenario Outline: Reject a disabled or invalid date-only request without changing the value for <case>
    Given the stored date-time is "2039-12-31 07:08:09 Etc/UTC"
    When I request date-only parsing of "<text>" with parser gates "<gates>"
    Then the numeric status is 1
    And the error text is "<error>"
    And reading the value as date-time text returns empty text while that error is present
    And the error text after that read is "<error>"
    And clearing the error returns no value
    And the error text is empty after clearing
    And a new date-time text read returns "2039-12-31 07:08:09 Etc/UTC"
    And the error text remains empty after that read

    Examples:
      | case       | text                   | gates        | error                  |
      | PP-DATE-07 | --02                   | skip-iso     | date-only/unrecognized |
      | PP-DATE-08 | March 1 2040           | skip-common  | date-only/unrecognized |
      | PP-DATE-09 | Wednesday              | skip-weekday | date-only/unrecognized |
      | PP-DATE-14 | last day in March 2040 | skip-other   | date-only/unrecognized |
      | PP-DATE-11 | [empty text]           | none         | date-only/empty        |
      | PP-DATE-12 | 2040-02-30             | none         | date-only/invalid-date |

  @PP-DATE-10 @undecided
  Scenario: Special and relative gates do not prevent the tomorrow spelling
    Given the stored date-time is "2039-12-31 07:08:09 Etc/UTC"
    When I request date-only parsing of "tomorrow" with parser gates "skip-special, skip-duration"
    Then the numeric status is 0
    And the value is local date-time "2040-02-29 07:08:09 Etc/UTC"
    And the error text is empty

  Scenario Outline: Parse every complete ISO time form for <case>
    Given the stored date-time is "2039-12-31 07:08:09 Etc/UTC"
    When I request time-only parsing of "<text>" with no parser gates
    Then the numeric status is 0
    And the value is local date-time "<result>"
    And the error text is empty

    Examples:
      | case        | text        | result                      |
      | PP-TIME-I01 | 160509      | 2039-12-31 16:05:09 Etc/UTC |
      | PP-TIME-I02 | 16:05:09    | 2039-12-31 16:05:09 Etc/UTC |
      | PP-TIME-I03 | 160509,25   | 2039-12-31 16:05:09 Etc/UTC |
      | PP-TIME-I04 | 16:05:09,25 | 2039-12-31 16:05:09 Etc/UTC |
      | PP-TIME-I05 | 1605,5      | 2039-12-31 16:05:30 Etc/UTC |
      | PP-TIME-I06 | 16:05,5     | 2039-12-31 16:05:30 Etc/UTC |
      | PP-TIME-I07 | 16,5        | 2039-12-31 16:30:00 Etc/UTC |
      | PP-TIME-I08 | -0509       | 2039-12-31 10:05:09 Etc/UTC |
      | PP-TIME-I09 | -05:09      | 2039-12-31 10:05:09 Etc/UTC |
      | PP-TIME-I10 | --09        | 2039-12-31 10:20:09 Etc/UTC |
      | PP-TIME-I11 | -0509,25    | 2039-12-31 10:05:09 Etc/UTC |
      | PP-TIME-I12 | -05:09,25   | 2039-12-31 10:05:09 Etc/UTC |
      | PP-TIME-I13 | -05,5       | 2039-12-31 10:05:30 Etc/UTC |
      | PP-TIME-I14 | --09,25     | 2039-12-31 10:20:09 Etc/UTC |
      | PP-TIME-I15 | 1605        | 2039-12-31 16:05:00 Etc/UTC |
      | PP-TIME-I16 | 16:05       | 2039-12-31 16:05:00 Etc/UTC |

  Scenario Outline: Parse each truncated ISO time form for <case>
    Given the stored date-time is "2039-12-31 07:08:09 Etc/UTC"
    When I request time-only parsing of "<text>" with no parser gates
    Then the numeric status is 0
    And the value is local date-time "<result>"

    Examples:
      | case        | text | result                      |
      | PP-TIME-T01 | 16   | 2039-12-31 16:00:00 Etc/UTC |
      | PP-TIME-T02 | -05  | 2039-12-31 10:05:00 Etc/UTC |

  Scenario Outline: Parse non-ISO numeric, meridiem, and fractional time for <case>
    Given the stored date-time is "2039-12-31 07:08:09 Etc/UTC"
    When I request time-only parsing of "<text>" with parser gates "<gates>"
    Then the numeric status is 0
    And the value is local date-time "<result>"

    Examples:
      | case        | text          | gates    | result                      |
      | PP-TIME-O01 | 23:05:09      | skip-iso | 2039-12-31 23:05:09 Etc/UTC |
      | PP-TIME-O02 | 4:05:09 PM    | none     | 2039-12-31 16:05:09 Etc/UTC |
      | PP-TIME-O03 | 4:05:09       | skip-iso | 2039-12-31 04:05:09 Etc/UTC |
      | PP-TIME-O04 | 23:05:09.25   | none     | 2039-12-31 23:05:09 Etc/UTC |
      | PP-TIME-O05 | 4:05:09.25 PM | none     | 2039-12-31 16:05:09 Etc/UTC |
      | PP-TIME-O06 | 4:05:09.25    | none     | 2039-12-31 04:05:09 Etc/UTC |
      | PP-TIME-O07 | 23:05.5       | none     | 2039-12-31 23:05:30 Etc/UTC |
      | PP-TIME-O08 | 4:05.5 PM     | none     | 2039-12-31 16:05:30 Etc/UTC |
      | PP-TIME-O09 | 4:05.5        | none     | 2039-12-31 04:05:30 Etc/UTC |
      | PP-TIME-O10 | 23.5          | none     | 2039-12-31 23:30:00 Etc/UTC |
      | PP-TIME-O11 | 4.5 PM        | none     | 2039-12-31 16:30:00 Etc/UTC |
      | PP-TIME-O12 | 4.5           | none     | 2039-12-31 04:30:00 Etc/UTC |
      | PP-TIME-O13 | 23:05         | skip-iso | 2039-12-31 23:05:00 Etc/UTC |
      | PP-TIME-O14 | 4:05 PM       | none     | 2039-12-31 16:05:00 Etc/UTC |
      | PP-TIME-O15 | 4:05          | skip-iso | 2039-12-31 04:05:00 Etc/UTC |
      | PP-TIME-O16 | 4 PM          | none     | 2039-12-31 16:00:00 Etc/UTC |

  @PP-TIME-DEFAULT
  Scenario: An unset value takes its civil date from the fixed clock
    Given the stored date-time is unset
    When I request time-only parsing of "16:05:09" with no parser gates
    Then the numeric status is 0
    And the value is local date-time "2040-02-28 16:05:09 Etc/UTC"

  Scenario Outline: Reject a disabled or invalid time without changing the value for <case>
    Given the stored date-time is "2039-12-31 07:08:09 Etc/UTC"
    When I request time-only parsing of "<text>" with parser gates "<gates>"
    Then the numeric status is 1
    And the error text is "<error>"
    And reading the value as date-time text returns empty text while that error is present
    And the error text after that read is "<error>"
    And clearing the error returns no value
    And the error text is empty after clearing
    And a new date-time text read returns "2039-12-31 07:08:09 Etc/UTC"
    And the error text remains empty after that read

    Examples:
      | case               | text         | gates      | error                  |
      | PP-TIME-GATE-ISO   | 160509       | skip-iso   | time-only/unrecognized |
      | PP-TIME-GATE-OTHER | noon         | skip-other | time-only/unrecognized |
      | PP-TIME-EMPTY      | [empty text] | none       | time-only/empty        |
      | PP-TIME-INVALID    | 25:61:70     | none       | time-only/unrecognized |
