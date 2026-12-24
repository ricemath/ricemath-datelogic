@navigation @text
Feature: Return previous and next occurrences from date text
  English, month-first numeric dates, zone Etc/UTC, fixed clock
  2040-02-28 10:20:30, weeks start Monday, omitted times are midnight.
  In the arguments, null means an absent value and a list is one argument.
  A result is written as YYYY-MM-DD HH:MM:SS.

  Scenario Outline: Text requests navigate weekday and partial-clock predicates [<case>]
    When the text profile looks for the <direction> occurrence of "<input text>" with <arguments>
    Then the navigation text is "<result>"

    Examples:
      | case                              | direction | input text                  | arguments                                             | result              |
      | NAV-TEXT-NEXT-NUMERIC-CURR0       | next      | 2040-11-23 18:15:00 Etc/UTC | [number 5, number 0]                                  | 2040-11-30 18:15:00 |
      | NAV-TEXT-NEXT-NUMERIC-CURR1       | next      | 2040-11-23 18:15:00 Etc/UTC | [number 5, number 1]                                  | 2040-11-23 18:15:00 |
      | NAV-TEXT-NEXT-NUMERIC-CURR2-LATER | next      | 2040-11-23 18:15:00 Etc/UTC | [number 5, number 2, text "19:30:00"]                 | 2040-11-23 19:30:00 |
      | NAV-TEXT-PREV-NUMERIC-CURR0       | previous  | 2040-11-23 18:15:00 Etc/UTC | [number 5, number 0]                                  | 2040-11-16 18:15:00 |
      | NAV-TEXT-PREV-NUMERIC-CURR1       | previous  | 2040-11-23 18:15:00 Etc/UTC | [number 5, number 1]                                  | 2040-11-23 18:15:00 |
      | NAV-TEXT-PREV-NUMERIC-CURR2-LATER | previous  | 2040-11-23 18:15:00 Etc/UTC | [number 5, number 2, text "19:30:00"]                 | 2040-11-16 19:30:00 |
      | NAV-TEXT-NEXT-ABBREVIATED-WEEKDAY | next      | 2040-11-23 18:15:00 Etc/UTC | [text "Fri", number 1]                                | 2040-11-23 18:15:00 |
      | NAV-TEXT-PREV-FULL-WEEKDAY        | previous  | 2040-11-23 18:15:00 Etc/UTC | [text "Friday", number 1]                             | 2040-11-23 18:15:00 |
      | NAV-TEXT-NEXT-CHAR-WEEKDAY        | next      | 2040-11-23 18:15:00 Etc/UTC | [text "F", number 1]                                  | 2040-11-23 18:15:00 |
      | NAV-TEXT-NEXT-NONMATCH            | next      | 2040-11-23 18:15:00 Etc/UTC | [number 7, number 0]                                  | 2040-11-25 18:15:00 |
      | NAV-TEXT-NEXT-WEEKDAY-TIME-TEXT   | next      | 2040-11-23 18:15:00 Etc/UTC | [number 4, number 1, text "12:30"]                    | 2040-11-29 12:30:00 |
      | NAV-TEXT-PREV-WEEKDAY-COMPONENTS  | previous  | 2040-11-23 18:15:00 Etc/UTC | [number 4, number 1, number 12, number 30, number 45] | 2040-11-22 12:30:45 |
      | NAV-TEXT-NEXT-CLOCK-TEXT-CURR0    | next      | 2040-11-23 18:15:00 Etc/UTC | [null, number 0, text "18:15"]                        | 2040-11-24 18:15:00 |
      | NAV-TEXT-NEXT-MINUTE-COMPONENTS   | next      | 2040-11-23 18:15:00 Etc/UTC | [null, number 0, null, number 15, null]               | 2040-11-23 19:15:00 |
      | NAV-TEXT-PREV-SECOND-COMPONENTS   | previous  | 2040-11-23 18:15:00 Etc/UTC | [null, number 0, null, null, number 9]                | 2040-11-23 18:14:09 |
      | NAV-TEXT-NEXT-CLOCK-CURR2         | next      | 2040-11-23 18:15:00 Etc/UTC | [null, number 2, text "18:15"]                        | 2040-11-23 18:15:00 |
      | NAV-TEXT-NEXT-LEAP-MIDNIGHT       | next      | 2040-02-28 23:59:59 Etc/UTC | [null, number 0, number 0, number 0, number 0]        | 2040-02-29 00:00:00 |
      | NAV-TEXT-PREV-YEAR-WEEKDAY        | previous  | 2040-01-01 00:00:00 Etc/UTC | [number 6, number 0]                                  | 2039-12-31 00:00:00 |

  Scenario Outline: Invalid source and weekday inputs return empty text [<case>]
    When the text profile looks for the <direction> occurrence of "<input text>" with <arguments>
    Then the navigation text is empty

    Examples:
      | case                            | direction | input text                  | arguments                 |
      | NAV-TEXT-NEXT-INVALID-DATE      | next      | not a valid date phrase     | [number 5, number 1]      |
      | NAV-TEXT-PREV-DOW-EIGHT         | previous  | 2040-11-23 18:15:00 Etc/UTC | [number 8, number 1]      |
      | NAV-TEXT-NEXT-UNKNOWN-WEEKDAY   | next      | 2040-11-23 18:15:00 Etc/UTC | [text "Funday", number 1] |
      | NAV-TEXT-PREV-MISSING-PREDICATE | previous  | 2040-11-23 18:15:00 Etc/UTC | [null, number 0]          |

  @undecided
  Scenario Outline: Extra clock components in a text request [<case>]
    When the text profile looks for the <direction> occurrence of "<input text>" with <arguments>
    Then the navigation outcome is <result>

    Examples:
      | case                          | direction | input text                  | arguments                                                     | result     |
      | NAV-TEXT-NEXT-EXTRA-COMPONENT | next      | 2040-11-23 18:15:00 Etc/UTC | [number 5, number 1, number 12, number 0, number 0, number 9] | empty text |
