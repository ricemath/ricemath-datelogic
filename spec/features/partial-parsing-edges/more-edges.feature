@partial-parsing-edges @edges
Feature: Prefix recovery and daylight-saving boundaries of partial parsing

  Background:
    Given a fresh English parsing context with local zone "Etc/UTC"
    And the fixed date-time is "2040-02-28 10:20:30 Etc/UTC"

  Scenario Outline: The longest prefix of <tokens> is used by text
    Given the "text" profile receives tokens <tokens>
    When I request a date from the longest leading token prefix
    Then the result is text "<result> Etc/UTC"
    And exactly <consumed> tokens are consumed
    And the remaining tokens are <rest>

    Examples:
      | tokens                                    | result              | consumed | rest      |
      | ["March", "1", "2040", "25:00"]           | 2040-03-01 00:00:00 | 3        | ["25:00"] |
      | ["2040-02-29", ""]                        | 2040-02-29 00:00:00 | 2        | []        |
      | ["2040-02-29", "16:05:09", "EST", "tail"] | 2040-02-29 21:05:09 | 3        | ["tail"]  |
      | ["in", "2", "days", "tail"]               | 2040-03-01 10:20:30 | 3        | ["tail"]  |
      | ["29", "Feb", "2040"]                     | 2040-02-29 00:00:00 | 3        | []        |

  @undecided
  Scenario Outline: A prefix of <tokens> is accepted by text
    Given the "text" profile receives tokens <tokens>
    When I request a date from the longest leading token prefix
    Then the result is text "<result> Etc/UTC"
    And exactly <consumed> tokens are consumed
    And the remaining tokens are <rest>

    Examples:
      | tokens               | result              | consumed | rest         |
      | ["x", "2040-02-29"]  | 2040-02-28 13:00:00 | 2        | []           |
      | ["2039", "02", "29"] | 2039-01-01 00:00:00 | 1        | ["02", "29"] |

  Scenario Outline: No prefix of <tokens> parses in text
    Given the "text" profile receives tokens <tokens>
    When I request a date from the longest leading token prefix
    Then the result is empty text
    And exactly 0 tokens are consumed
    And the remaining tokens are <tokens>

    Examples:
      | tokens                 |
      | ["2040-02-30", "tail"] |
      | ["", "", ""]           |

  Scenario Outline: Time-only parsing of <text> around a daylight-saving change
    Given the configured local zone is "America/New_York"
    And the value is "<initial> America/New_York"
    When I request time-only parsing of "<text>"
    Then the numeric status is 0 and the immediate error is empty
    And the GMT value is "<gmt> Etc/UTC"
    And the rendered zone and offset are "<zone>"

    Examples:
      | initial             | text     | gmt                 | zone       |
      | 2040-03-11 01:30:00 | 01:59:59 | 2040-03-11 06:59:59 | EST\|-0500 |
      | 2040-03-11 01:30:00 | 03:00:00 | 2040-03-11 07:00:00 | EDT\|-0400 |
      | 2040-11-04 00:30:00 | 00:59:59 | 2040-11-04 04:59:59 | EDT\|-0400 |
      | 2040-11-04 00:30:00 | 01:00:00 | 2040-11-04 06:00:00 | EST\|-0500 |
      | 2040-11-04 00:30:00 | 02:00:00 | 2040-11-04 07:00:00 | EST\|-0500 |

  Scenario Outline: Time-only parsing rejects the skipped time <text>
    Given the configured local zone is "America/New_York"
    And the value is "2040-03-11 01:30:00 America/New_York"
    When I request time-only parsing of "<text>"
    Then the numeric status is 1 and the immediate error is "time-only/invalid-in-zone"

    Examples:
      | text     |
      | 02:00:00 |
      | 02:59:59 |

  Scenario Outline: Date-only parsing retains the clock <initial> onto <date>
    Given the configured local zone is "America/New_York"
    And the value is "<initial> America/New_York"
    When I request date-only parsing of "<date>"
    Then the numeric status is <status> and the immediate error is "<error>"

    Examples:
      | initial             | date       | status | error                     |
      | 2040-03-09 02:30:00 | 2040-03-11 | 1      | date-only/invalid-in-zone |
      | 2040-03-10 02:00:00 | 2040-03-11 | 1      | date-only/invalid-in-zone |

  Scenario Outline: Date-only parsing moves <initial> to <date> across the transition
    Given the configured local zone is "America/New_York"
    And the value is "<initial> America/New_York"
    When I request date-only parsing of "<date>"
    Then the numeric status is 0 and the immediate error is empty
    And the GMT value is "<gmt> Etc/UTC"
    And the rendered zone and offset are "<zone>"

    Examples:
      | initial             | date       | gmt                 | zone       |
      | 2040-03-09 02:30:00 | 2040-03-10 | 2040-03-10 07:30:00 | EST\|-0500 |
      | 2040-03-09 02:30:00 | 2040-03-12 | 2040-03-12 06:30:00 | EDT\|-0400 |
      | 2040-03-10 03:00:00 | 2040-03-11 | 2040-03-11 07:00:00 | EDT\|-0400 |
      | 2040-11-03 00:30:00 | 2040-11-04 | 2040-11-04 04:30:00 | EDT\|-0400 |
