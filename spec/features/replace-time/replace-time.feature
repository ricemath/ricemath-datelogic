@date @replace-time
Feature: Replace a date value's clock fields
  Each request uses its stated replacement profile with English text, an
  Etc/UTC local zone, US numeric dates, and the fixed clock
  2040-02-28 10:20:30. Results are serialized date text; an empty result is
  distinct from a date text result.

  Scenario Outline: Replace time through documented request forms
    Given the text replacement profile
    And date text "<date text>"
    When I replace its time with <time request>
    Then the date.replace-time result is <result>

    Examples:
      | case                              | date text           | time request                | result                  |
      | RT-PORT-TEXT-FIELDS-ORDINARY      | 2040-02-29 16:05:09 | ordered fields [7, 8, 9]    | text "2040022907:08:09" |
      | RT-PORT-TEXT-TEXT-HOUR            | 2040-02-29 16:05:09 | time text "05"              | text "2040022905:00:00" |
      | RT-PORT-TEXT-TEXT-MINUTE          | 2040-02-29 16:05:09 | time text "05:06"           | text "2040022905:06:00" |
      | RT-PORT-TEXT-TEXT-SECOND          | 2040-02-29 16:05:09 | time text "05:06:07"        | text "2040022905:06:07" |
      | RT-PORT-TEXT-FIELDS-LOWER         | 2040-02-29 16:05:09 | ordered fields [0, 0, 0]    | text "2040022900:00:00" |
      | RT-PORT-TEXT-FIELDS-UPPER         | 2040-02-29 16:05:09 | ordered fields [23, 59, 59] | text "2040022923:59:59" |
      | RT-PORT-TEXT-FIELDS-BAD-MINUTE    | 2040-02-29 16:05:09 | ordered fields [7, 60, 0]   | empty text              |
      | RT-PORT-TEXT-FIELDS-NEGATIVE-HOUR | 2040-02-29 16:05:09 | ordered fields [-1, 0, 0]   | empty text              |
      | RT-PORT-TEXT-BAD-DATE             | not a calendar date | ordered fields [7, 8, 9]    | empty text              |
