@partial-parsing-edges
Feature: Resolve the longest date prefix for each input shape

  Background:
    Given displayed date-times normalize the six civil fields to "YYYY-MM-DD HH:MM:SS"
    And zone labels describe the supplied context; abbreviation and offset assertions are separate
    And a fresh English parsing context with local zone "Etc/UTC"
    And the fixed date-time is "2040-02-28 10:20:30 Etc/UTC"
    And omitted clock fields default to midnight
    And numeric dates use month/day/year order

  Scenario Outline: A token may itself contain the whole date for <case>
    Given the "text" profile receives tokens ["March 1 2040", "tail"]
    When I request a date from the longest leading token prefix
    Then the result is text "2040-03-01 00:00:00 Etc/UTC"
    And exactly 1 token is consumed
    And the remaining tokens are ["tail"]

    Examples:
      | case                              |
      | PPE-PREFIX-TEXT-TOKEN-WHOLE-WORDS |

  Scenario Outline: Empty tokens can participate in a successful joined prefix for <case>
    Given the "text" profile receives tokens <tokens>
    When I request a date from the longest leading token prefix
    Then the result is text "<result>"
    And exactly <consumed> tokens are consumed
    And the remaining tokens are ["tail"]

    Examples:
      | case                         | tokens                             | consumed | result                      |
      | PPE-PREFIX-TEXT-EMPTY-FIRST  | ["", "2040-02-29", "tail"]         | 2        | 2040-02-29 00:00:00 Etc/UTC |
      | PPE-PREFIX-TEXT-EMPTY-MIDDLE | ["March", "", "1", "2040", "tail"] | 4        | 2040-03-01 00:00:00 Etc/UTC |

  Scenario Outline: The longest valid prefix includes an explicit time for <case>
    Given the "text" profile receives tokens ["March", "1", "2040", "16:05", "tail"]
    When I request a date from the longest leading token prefix
    Then the result is text "2040-03-01 16:05:00 Etc/UTC"
    And exactly 4 tokens are consumed
    And the remaining tokens are ["tail"]

    Examples:
      | case                              |
      | PPE-PREFIX-TEXT-DATE-TIME-LONGEST |

  Scenario Outline: Ambiguous numeric tokens use the longest accepted interpretation for <case>
    Given the "text" profile receives tokens ["10", "11", "12", "tail"]
    When I request a date from the longest leading token prefix
    Then the result is text "2012-10-11 00:00:00 Etc/UTC"
    And exactly 3 tokens are consumed
    And the remaining tokens are ["tail"]

    Examples:
      | case                              |
      | PPE-PREFIX-TEXT-AMBIGUOUS-NUMERIC |

  Scenario Outline: A numeric token is accepted and consumed for <case>
    Given the "text" profile receives numeric token 2040 followed by text token "tail"
    When I request a date from the longest leading token prefix
    Then the result is text "2040-01-01 00:00:00 Etc/UTC"
    And exactly 1 token is consumed
    And the remaining tokens are ["tail"]

    Examples:
      | case                          |
      | PPE-PREFIX-TEXT-NUMERIC-TOKEN |

  Scenario Outline: Plain and held text do not use prefix fallback for <case>
    Given the "text" profile receives <shape> containing "March 1 2040 tail"
    When I request a date from the input
    Then the result is empty text
    And the input remains "March 1 2040 tail"

    Examples:
      | case                          | shape      |
      | PPE-PREFIX-TEXT-SCALAR-SUFFIX | held       |
      | PPE-PREFIX-TEXT-PLAIN-SUFFIX  | plain text |

  @undecided
  Scenario Outline: An absent leading token can be consumed with a following date for <case>
    Given the "text" profile receives tokens [absent, "2040-02-29", "tail"]
    When I request a date from the longest leading token prefix
    Then the result is text "2040-02-29 00:00:00 Etc/UTC"
    And exactly 2 tokens are consumed
    And the remaining tokens are ["tail"]

    Examples:
      | case                         |
      | PPE-PREFIX-TEXT-ABSENT-TOKEN |
