@date-comparison
Feature: Compare dates as text and as values

  Background:
    Given a fresh English ASCII parsing context with local zone "Etc/UTC"
    And numeric dates use month/day/year order
    And the fixed clock is "2040-02-28 10:20:30 Etc/UTC"
    And text, field collections and absent values are written in JSON notation
    And comparison results -1, 0 and 1 mean before, equal and after respectively
    And null means no comparison result, distinct from equality

  Scenario Outline: Compare two parsed date values for <case>
    Given two fresh date values with the fixed context
    When I parse <left> into the first and <right> into the second
    Then the ordered parse statuses are <statuses>
    And their ordered errors are <errors>
    When I compare the first value with the second without prior value reads
    Then the comparison result is <result>
    And their ordered errors remain <errors>

    Examples:
      | case                    | left                          | right                                  | statuses | errors                                       | result |
      | CMP-VALUE-EQUAL         | "2040-02-29 12:00:00"         | "2040-02-29 12:00:00"                  | [0, 0]   | ["", ""]                                     | 0      |
      | CMP-VALUE-SECOND-BEFORE | "2040-02-29 11:59:59"         | "2040-02-29 12:00:00"                  | [0, 0]   | ["", ""]                                     | -1     |
      | CMP-VALUE-SECOND-AFTER  | "2040-02-29 12:00:01"         | "2040-02-29 12:00:00"                  | [0, 0]   | ["", ""]                                     | 1      |
      | CMP-VALUE-LEAP          | "2040-02-29 23:59:59"         | "2040-03-01 00:00:00"                  | [0, 0]   | ["", ""]                                     | -1     |
      | CMP-VALUE-YEAR          | "2039-12-31 23:59:59"         | "2040-01-01 00:00:00"                  | [0, 0]   | ["", ""]                                     | -1     |
      | CMP-VALUE-SAME-INSTANT  | "2040-02-29 12:00:00 Etc/UTC" | "2040-02-29 07:00:00 America/New_York" | [0, 0]   | ["", ""]                                     | 0      |
      | CMP-VALUE-SAME-WALL     | "2040-02-29 12:00:00 Etc/UTC" | "2040-02-29 12:00:00 America/New_York" | [0, 0]   | ["", ""]                                     | -1     |
      | CMP-VALUE-BAD-LEFT      | "not a date"                  | "2040-02-29 12:00:00"                  | [1, 0]   | ["parse/unrecognized", ""]                   | null   |
      | CMP-VALUE-BAD-RIGHT     | "2040-02-29 12:00:00"         | "not a date"                           | [0, 1]   | ["", "parse/unrecognized"]                   | null   |
      | CMP-VALUE-BOTH-BAD      | "invalid first date"          | "invalid second date"                  | [1, 1]   | ["parse/unrecognized", "parse/unrecognized"] | null   |
      | CMP-VALUE-EMPTY-LEFT    | ""                            | "2040-02-29 12:00:00"                  | [1, 0]   | ["parse/empty", ""]                          | null   |
      | CMP-VALUE-ABSENT-RIGHT  | "2040-02-29 12:00:00"         | null                                   | [0, 1]   | ["", "parse/empty"]                          | null   |

  @undecided
  Scenario Outline: Compare unusual date text for <case>
    Given the text comparison profile
    When I compare date texts <left> and <right>
    Then the comparison result is <result>

    Examples:
      | case                   | left                          | right                                  | result |
      | CMP-TEXT-EQUAL         | "2040-02-29 12:00:00"         | "2040-02-29 12:00:00"                  | 0      |
      | CMP-TEXT-SECOND-BEFORE | "2040-02-29 11:59:59"         | "2040-02-29 12:00:00"                  | -1     |
      | CMP-TEXT-SECOND-AFTER  | "2040-02-29 12:00:01"         | "2040-02-29 12:00:00"                  | 1      |
      | CMP-TEXT-LEAP          | "2040-02-29 23:59:59"         | "2040-03-01 00:00:00"                  | -1     |
      | CMP-TEXT-YEAR          | "2039-12-31 23:59:59"         | "2040-01-01 00:00:00"                  | -1     |
      | CMP-TEXT-SAME-INSTANT  | "2040-02-29 12:00:00 Etc/UTC" | "2040-02-29 07:00:00 America/New_York" | 0      |
      | CMP-TEXT-SAME-WALL     | "2040-02-29 12:00:00 Etc/UTC" | "2040-02-29 12:00:00 America/New_York" | -1     |
      | CMP-TEXT-BAD-LEFT      | "not a date"                  | "2040-02-29 12:00:00"                  | null   |
      | CMP-TEXT-BAD-RIGHT     | "2040-02-29 12:00:00"         | "not a date"                           | null   |
      | CMP-TEXT-BOTH-BAD      | "invalid first date"          | "invalid second date"                  | null   |
      | CMP-TEXT-EMPTY-LEFT    | ""                            | "2040-02-29 12:00:00"                  | null   |
      | CMP-TEXT-ABSENT-RIGHT  | "2040-02-29 12:00:00"         | null                                   | null   |

  @undecided
  Scenario Outline: Compare ordered six-field collections for <case>
    Given the field comparison profile
    When I compare the field collections <left> and <right>
    Then the comparison result is <result>
    And the error before and after comparison is empty

    Examples:
      | case                  | left                      | right                     | result |
      | CMP-CAL-FIELD0-AFTER  | [2040, 2, 29, 12, 34, 56] | [2039, 2, 29, 12, 34, 56] | 1      |
      | CMP-CAL-FIELD0-BEFORE | [2040, 2, 29, 12, 34, 56] | [2041, 2, 29, 12, 34, 56] | -1     |
      | CMP-CAL-FIELD1-AFTER  | [2040, 2, 29, 12, 34, 56] | [2040, 1, 29, 12, 34, 56] | 1      |
      | CMP-CAL-FIELD1-BEFORE | [2040, 2, 29, 12, 34, 56] | [2040, 3, 29, 12, 34, 56] | -1     |
      | CMP-CAL-FIELD2-AFTER  | [2040, 2, 29, 12, 34, 56] | [2040, 2, 28, 12, 34, 56] | 1      |
      | CMP-CAL-FIELD2-BEFORE | [2040, 2, 29, 12, 34, 56] | [2040, 2, 30, 12, 34, 56] | -1     |
      | CMP-CAL-FIELD3-AFTER  | [2040, 2, 29, 12, 34, 56] | [2040, 2, 29, 11, 34, 56] | 1      |
      | CMP-CAL-FIELD3-BEFORE | [2040, 2, 29, 12, 34, 56] | [2040, 2, 29, 13, 34, 56] | -1     |
      | CMP-CAL-FIELD4-AFTER  | [2040, 2, 29, 12, 34, 56] | [2040, 2, 29, 12, 33, 56] | 1      |
      | CMP-CAL-FIELD4-BEFORE | [2040, 2, 29, 12, 34, 56] | [2040, 2, 29, 12, 35, 56] | -1     |
      | CMP-CAL-FIELD5-AFTER  | [2040, 2, 29, 12, 34, 56] | [2040, 2, 29, 12, 34, 55] | 1      |
      | CMP-CAL-FIELD5-BEFORE | [2040, 2, 29, 12, 34, 56] | [2040, 2, 29, 12, 34, 57] | -1     |
      | CMP-CAL-EQUAL         | [2040, 2, 29, 12, 34, 56] | [2040, 2, 29, 12, 34, 56] | 0      |
