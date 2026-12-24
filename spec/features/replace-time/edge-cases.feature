@date @replace-time @edge
Feature: Edge requests when replacing the clock time of date text

  Scenario Outline: Replace time at the limits of the request forms: <case>
    Given the text replacement profile
    And date text "<date text>"
    When I replace its time with <time request>
    Then the date.replace-time result is <result>

    Examples:
      | case                    | date text                            | time request                 | result                  |
      | RTE-CUR-YEAR-END        | 2040-12-31 16:05:09                  | ordered fields [23, 59, 59]  | text "2040123123:59:59" |
      | RTE-CUR-HOUR-ONLY-FIELD | 2040-02-29 16:05:09                  | ordered fields [7]           | text "2040022907:00:00" |
      | RTE-CUR-FOUR-FIELDS     | 2040-02-29 16:05:09                  | ordered fields [7, 8, 9, 10] | text "2040022907:08:09" |
      | RTE-CUR-END-OF-DAY-TEXT | 2040-02-29 16:05:09                  | time text "24:00:00"         | text "2040022924:00:00" |
      | RTE-CUR-COMPACT         | 2040-02-29 16:05:09                  | time text "070809"           | text "2040022907:08:09" |
      | RTE-CUR-FRACTION        | 2040-02-29 16:05:09                  | ordered fields [7, 8, 1.5]   | empty text              |
      | RTE-CUR-SPRING-GAP      | 2040-03-11 16:05:09 America/New_York | ordered fields [2, 30, 0]    | empty text              |
      | RTE-CUR-SECOND-60       | 2040-02-29 16:05:09                  | ordered fields [7, 0, 60]    | empty text              |

  @undecided
  Scenario Outline: Unreadable time text is rejected by the text profile: <case>
    Given the text replacement profile
    And date text "2040-02-29 16:05:09"
    When I replace its time with <time request>
    Then the replacement fails without a result

    Examples:
      | case                     | time request    |
      | RTE-CUR-ONE-DIGIT-MINUTE | time text "7:5" |
      | RTE-CUR-EMPTY-TIME       | time text ""    |
