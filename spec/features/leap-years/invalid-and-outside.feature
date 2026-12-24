@leap-year @undecided
Feature: Leap-year requests with invalid values and unusual years

  Background:
    Given the leap-year profile "gregorian-2040" has:
      | setting                   | value                              |
      | calendar                  | proleptic Gregorian                |
      | supported year interval   | 0001 through 9999                  |
      | fixed clock     | 2040-02-28 10:20:30 in Etc/UTC     |
      | input language            | English                            |
      | default short-year window | current year minus 89 through plus 10 |

  Scenario Outline: Answer an invalid or unusual request for <case>
    Given leap-year profile "<profile>"
    When it classifies <request>
    Then the outcome is <outcome>

    Examples:
      | case                      | profile  | request                   | outcome                 |
      | LY-EDGE-OMITTED-BASE      | calendar | omitted argument          | the request is rejected |
      | LY-EDGE-OMITTED-TEXT      | text     | omitted argument          | the request is rejected |
      | LY-EDGE-ABSENT-BASE       | calendar | explicit absent value     | the request is rejected |
      | LY-EDGE-ABSENT-TEXT       | text     | explicit absent value     | the request is rejected |
      | LY-EDGE-EMPTY-BASE        | calendar | empty text                | the request is rejected |
      | LY-EDGE-EMPTY-TEXT        | text     | empty text                | the request is rejected |
      | LY-EDGE-SPACE-BASE        | calendar | text containing one space | the request is rejected |
      | LY-EDGE-SPACE-TEXT        | text     | text containing one space | the request is rejected |
      | LY-EDGE-NONNUMERIC4-BASE  | calendar | text "abcd"               | the request is rejected |
      | LY-EDGE-NONNUMERIC4-TEXT  | text     | text "abcd"               | the request is rejected |
      | LY-EDGE-NONNUMERIC3-BASE  | calendar | text "abc"                | the request is rejected |
      | LY-EDGE-NONNUMERIC3-TEXT  | text     | text "abc"                | the request is rejected |
      | LY-EDGE-FRACTION-BASE     | calendar | number 2000.5             | numeric flag 1          |
      | LY-EDGE-FRACTION-TEXT     | text     | number 2000.5             | numeric flag 1          |
      | LY-EDGE-ZERO-BASE         | calendar | number 0                  | numeric flag 1          |
      | LY-EDGE-ZERO-TEXT         | text     | number 0                  | numeric flag 1          |
      | LY-EDGE-NEGATIVE4-BASE    | calendar | number -4                 | numeric flag 1          |
      | LY-EDGE-NEGATIVE4-TEXT    | text     | number -4                 | numeric flag 1          |
      | LY-EDGE-NEGATIVE400-BASE  | calendar | number -400               | numeric flag 1          |
      | LY-EDGE-NEGATIVE400-TEXT  | text     | number -400               | numeric flag 1          |
      | LY-EDGE-NEGATIVE100-BASE  | calendar | number -100               | numeric flag 0          |
      | LY-EDGE-NEGATIVE100-TEXT  | text     | number -100               | numeric flag 0          |
      | LY-EDGE-OUTSIDE10000-BASE | calendar | number 10000              | numeric flag 1          |
      | LY-EDGE-OUTSIDE10000-TEXT | text     | number 10000              | numeric flag 1          |
