@parsing
Feature: Interpret truncated date text
  Each row starts with a fresh context. The value profile returns a stored date value; the text
  profile returns a date from a text request.

  Background:
    Given a fresh English date-parsing context with:
      | setting | value |
      | time zone | Etc/UTC |
      | fixed clock | 2040-02-28 10:20:30 |
      | numeric date order | month then day |
      | omitted time | midnight |
      | first weekday | Monday |
      | first week | week containing January 4 |
      | working days | Monday through Friday |
      | working hours | 09:00 through 17:00 |
      | holidays and events | none |
    And no grammar family is disabled

  @undecided
  Scenario Outline: Interpret date text for <case>
    Given date-parsing profile "<profile>"
    And the month-year interpretation setting is "<month-year mode>"
    When I interpret the complete text "<text>" as a date
    Then parsing succeeds with local date-time "<expected date-time>" in "Etc/UTC"

    Examples:
      | case                                     | profile | month-year mode | text    | expected date-time  |
      | PARSE-COMMON-MONTHYEAR-01-DISABLED-VALUE | value   | default         | Feb2040 | 2040-02-20 00:00:00 |
      | PARSE-COMMON-MONTHYEAR-01-DISABLED-TEXT  | text    | default         | Feb2040 | 2040-02-20 00:00:00 |

  @undecided
  Scenario Outline: Reject date text for <case>
    Given date-parsing profile "<profile>"
    And the month-year interpretation setting is "<month-year mode>"
    When I interpret the complete text "<text>" as a date
    Then parsing rejects the text and returns no date value

    Examples:
      | case                                       | profile | month-year mode | text     |
      | PARSE-COMMON-NAMED-JOINED-12-DEFAULT-VALUE | value   | default         | 40 Feb29 |
      | PARSE-COMMON-NAMED-JOINED-12-DEFAULT-TEXT  | text    | default         | 40 Feb29 |
