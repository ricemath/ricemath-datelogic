@undecided @week-count
Feature: Week-count behavior outside the supported year domain
  These rows state the outcome for unusual years.
  Week one contains January 4 and weeks begin on Monday.

  Scenario Outline: Count the weeks of an unusual year
    When I request calendar.weeks-in-year with typed arguments <arguments>
    Then the configured week count is <count>

    Examples:
      | case         | arguments | count    |
      | WCE-ZERO     | [0]       | 52       |
      | WCE-NEGATIVE | [-1]      | 52       |
      | WCE-HIGH     | [10000]   | 52       |
      | WCE-OMITTED  | []        | rejected |
      | WCE-ABSENT   | [null]    | rejected |
      | WCE-EMPTY    | [""]      | rejected |
      | WCE-TEXT     | ["year"]  | rejected |
      | WCE-SHORT    | ["00"]    | 52       |

  Scenario Outline: Count the weeks of a year with a fraction
    When I request calendar.weeks-in-year with typed arguments <arguments>
    Then the configured week count is rejected

    Examples:
      | case         | arguments |
      | WCE-FRACTION | [2000.5]  |
