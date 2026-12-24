@partial-parsing
Feature: Parse a date from a complete text value or the longest leading token prefix

  Background:
    Given a fresh English parsing context with local zone "Etc/UTC"
    And the fixed date-time is "2040-02-28 10:20:30 Etc/UTC"
    And omitted clock fields default to midnight

  Scenario Outline: Parse whole plain and held text without changing the input for <case>
    Given the "text" leading-date profile
    And the input is "<shape>" containing "2040-02-29"
    When I request a date from the input with no parser gates
    Then the result is text "2040-02-29 00:00:00 Etc/UTC"
    And the input still contains "2040-02-29"

    Examples:
      | case                        | shape      |
      | PP-PREFIX-TEXT-PLAIN-WHOLE  | plain text |
      | PP-PREFIX-TEXT-SCALAR-WHOLE | held       |

  Scenario Outline: Consume the longest successful leading token prefix for <case>
    Given the "text" leading-date profile
    And the ordered input tokens are ["March", "1", "2040", "--verbose"]
    When I request a date from the input with no parser gates
    Then the result is text "2040-03-01 00:00:00 Etc/UTC"
    And exactly 3 input tokens are consumed
    And the remaining ordered tokens are ["--verbose"]

    Examples:
      | case                         |
      | PP-PREFIX-TEXT-ARRAY-LONGEST |

  Scenario Outline: Consume a whole one-token collection for <case>
    Given the "text" leading-date profile
    And the ordered input tokens are ["2040-02-29"]
    When I request a date from the input with no parser gates
    Then the result is text "2040-02-29 00:00:00 Etc/UTC"
    And exactly 1 input token is consumed
    And the remaining ordered tokens are []

    Examples:
      | case                       |
      | PP-PREFIX-TEXT-ARRAY-WHOLE |

  Scenario Outline: Preserve a token collection when no prefix parses for <case>
    Given the "text" leading-date profile
    And the ordered input tokens are ["not-a-date", "--verbose"]
    When I request a date from the input with no parser gates
    Then the result is empty text
    And exactly 0 input tokens are consumed
    And the remaining ordered tokens are ["not-a-date", "--verbose"]

    Examples:
      | case                      |
      | PP-PREFIX-TEXT-ARRAY-NONE |

  Scenario Outline: Return empty text for an empty plain input for <case>
    Given the "text" leading-date profile
    And the input is plain text containing empty text
    When I request a date from the input with no parser gates
    Then the result is empty text

    Examples:
      | case                       |
      | PP-PREFIX-TEXT-PLAIN-EMPTY |

  @undecided
  Scenario Outline: Read an empty token collection for <case>
    Given the "text" leading-date profile
    And the ordered input tokens are []
    When I request a date from the input with no parser gates
    Then the result is "<result>"
    And exactly 0 input tokens are consumed
    And the remaining ordered tokens are []

    Examples:
      | case                       | result     |
      | PP-PREFIX-TEXT-ARRAY-EMPTY | empty text |

  @PP-PREFIX-TEXT-GATE @undecided
  Scenario: A disabled ISO route can still consume a date accepted by another route
    Given the "text" leading-date profile
    And the ordered input tokens are ["2040-02-29", "tail"]
    When I request a date from the input with parser gate "skip-iso"
    Then the result is text "2040-02-29 00:00:00 Etc/UTC"
    And exactly 1 input token is consumed
    And the remaining ordered tokens are ["tail"]

  @PP-PREFIX-TEXT-GATE-REJECT
  Scenario: A disabled ISO route preserves tokens when no other route accepts them
    Given the "text" leading-date profile
    And the ordered input tokens are ["--02", "tail"]
    When I request a date from the input with parser gate "skip-iso"
    Then the result is empty text
    And exactly 0 input tokens are consumed
    And the remaining ordered tokens are ["--02", "tail"]
