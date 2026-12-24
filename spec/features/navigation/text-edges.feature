@navigation @text @edge
Feature: Clock-only, boundary and weekday-name navigation from date text
  The inclusion mode 0 is strict, 1 accepts the start itself, 2 accepts today only at another time.

  Scenario Outline: Usual requests [<case>]
    When the text profile looks for the <direction> occurrence of "<input text>" with <arguments>
    Then the navigation outcome is <result>

    Examples:
      | case                              | direction | input text          | arguments                                      | result              |
      | NEXT-HOUR-PASSED-TEXT             | next      | 2040-11-23 18:15:00 | [null, number 0, number 18]                    | 2040-11-24 18:00:00 |
      | PREV-HOUR-PASSED-TEXT             | previous  | 2040-11-23 18:15:00 | [null, number 0, number 18]                    | 2040-11-23 18:00:00 |
      | NEXT-HOUR-AHEAD-TEXT              | next      | 2040-11-23 18:15:00 | [null, number 0, number 19]                    | 2040-11-23 19:00:00 |
      | PREV-HOUR-AHEAD-TEXT              | previous  | 2040-11-23 18:15:00 | [null, number 0, number 19]                    | 2040-11-22 19:00:00 |
      | NEXT-MINUTE-AHEAD-TEXT            | next      | 2040-11-23 18:15:00 | [null, number 0, null, number 30]              | 2040-11-23 18:30:00 |
      | PREV-MINUTE-AHEAD-TEXT            | previous  | 2040-11-23 18:15:00 | [null, number 0, null, number 30]              | 2040-11-23 17:30:00 |
      | NEXT-MINUTE-PASSED-TEXT           | next      | 2040-11-23 18:15:00 | [null, number 0, null, number 10]              | 2040-11-23 19:10:00 |
      | PREV-MINUTE-PASSED-TEXT           | previous  | 2040-11-23 18:15:00 | [null, number 0, null, number 10]              | 2040-11-23 18:10:00 |
      | NEXT-SECOND-AHEAD-TEXT            | next      | 2040-11-23 18:15:00 | [null, number 0, null, null, number 30]        | 2040-11-23 18:15:30 |
      | PREV-SECOND-AHEAD-TEXT            | previous  | 2040-11-23 18:15:00 | [null, number 0, null, null, number 30]        | 2040-11-23 18:14:30 |
      | NEXT-SECOND-EQUAL-STRICT-TEXT     | next      | 2040-11-23 18:15:00 | [null, number 0, null, null, number 0]         | 2040-11-23 18:16:00 |
      | PREV-SECOND-EQUAL-INCLUSIVE-TEXT  | previous  | 2040-11-23 18:15:00 | [null, number 1, null, null, number 0]         | 2040-11-23 18:15:00 |
      | NEXT-MIDNIGHT-TEXT-ZERO-TEXT      | next      | 2040-11-23 18:15:00 | [null, number 0, text "0"]                     | 2040-11-24 00:00:00 |
      | PREV-CLOCK-TEXT-TEXT              | previous  | 2040-11-23 18:15:00 | [number 5, number 1, text "12:30:45"]          | 2040-11-23 12:30:45 |
      | NEXT-LOWERCASE-NAME-TEXT          | next      | 2040-11-23 18:15:00 | [text "thursday", number 0]                    | 2040-11-29 18:15:00 |
      | PREV-UPPERCASE-ABBREVIATION-TEXT  | previous  | 2040-11-23 18:15:00 | [text "THU", number 0]                         | 2040-11-22 18:15:00 |
      | NEXT-DIGIT-TEXT-OUT-OF-RANGE-TEXT | next      | 2040-11-23 18:15:00 | [text "9", number 0]                           | empty text          |
      | NEXT-EPOCH-TEXT                   | next      | 1969-12-31 23:59:59 | [null, number 0, number 0, number 0, number 0] | 1970-01-01 00:00:00 |
      | PREV-CENTURY-WEDNESDAY-TEXT       | previous  | 1900-03-01          | [number 3, number 0]                           | 1900-02-28 00:00:00 |
      | PREV-WRITTEN-DATE-TEXT            | previous  | February 29, 2040   | [number 3, number 1]                           | 2040-02-29 00:00:00 |
      | NEXT-LEAP-SATURDAY-TEXT           | next      | 2040022923:59:59    | [number 6, number 0]                           | 2040-03-03 23:59:59 |
      | NEXT-LAST-YEAR-TEXT               | next      | 9999-12-24          | [number 5, number 0]                           | 9999-12-31 00:00:00 |
      | PREV-CHARACTER-NAME-TEXT          | previous  | 2040-11-23 18:15:00 | [text "F", number 0]                           | 2040-11-16 18:15:00 |
      | PREV-COMPACT-INPUT-TEXT           | previous  | 2040112318:15:00    | [number 5, number 0]                           | 2040-11-16 18:15:00 |
      | PREV-SUNDAY-TEXT                  | previous  | 2040-11-23 18:15:00 | [number 7, number 0]                           | 2040-11-18 18:15:00 |

  @undecided
  Scenario Outline: Requests at boundaries [<case>]
    When the text profile looks for the <direction> occurrence of "<input text>" with <arguments>
    Then the navigation outcome is <result>

    Examples:
      | case                            | direction | input text          | arguments                                            | result              |
      | NEXT-CURR2-EQUAL-CLOCK-TEXT     | next      | 2040-11-23 18:15:00 | [number 5, number 2, number 18, number 15, number 0] | 2040-11-30 18:15:00 |
      | PREV-CURR2-EQUAL-CLOCK-TEXT     | previous  | 2040-11-23 18:15:00 | [number 5, number 2, number 18, number 15, number 0] | 2040-11-16 18:15:00 |
      | PREV-BEFORE-FIRST-YEAR-DAY-TEXT | previous  | 0001-01-01          | [number 1, number 0]                                 | empty text          |
      | PREV-INTO-FIRST-YEAR-DAY-TEXT   | previous  | 0001-01-08          | [number 1, number 0]                                 | empty text          |
      | NEXT-END-OF-DAY-HOUR-TEXT       | next      | 2040-11-23 18:15:00 | [null, number 0, number 24, number 0, number 0]      | 2040-11-23 24:00:00 |
      | PREV-END-OF-DAY-HOUR-TEXT       | previous  | 2040-11-23 18:15:00 | [null, number 0, number 24, number 0, number 0]      | 2040-11-22 24:00:00 |
      | NEXT-PAST-LAST-YEAR-TEXT        | next      | 9999-12-31          | [number 5, number 0]                                 | empty text          |
      | NEXT-TOMORROW-TEXT              | next      | tomorrow            | [number 3, number 1]                                 | 2040-02-29 00:00:00 |
