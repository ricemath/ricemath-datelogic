@calendar @nth-weekday @edge
Feature: Weekday occurrences at boundaries
  Arguments are year, occurrence, weekday (Monday 1) and an optional month.

  Scenario Outline: Supported-year, leap and century occurrences [<case>]
    When the calendar profile computes <function> of <arguments>
    Then the computed value is <value>

    Examples:
      | case                       | function    | arguments        | value          |
      | FIRST-YEAR-FIRST-MONDAY    | nth-weekday | [1, 1, 1]        | [1, 1, 1]      |
      | FIRST-YEAR-LAST-FRIDAY-DEC | nth-weekday | [1, -1, 5, 12]   | [1, 12, 28]    |
      | LAST-YEAR-LAST-FRIDAY      | nth-weekday | [9999, -1, 5]    | [9999, 12, 31] |
      | LAST-YEAR-FIFTH-FRIDAY     | nth-weekday | [9999, 5, 5, 12] | [9999, 12, 31] |
      | LEAP-FIFTH-PRESENT         | nth-weekday | [2040, 5, 3, 2]  | [2040, 2, 29]  |
      | LEAP-FIFTH-ABSENT          | nth-weekday | [2040, 5, 4, 2]  | null           |
      | CENTURY-FIFTH              | nth-weekday | [1900, 5, 4, 3]  | [1900, 3, 29]  |
      | CENTURY-NEG-FIFTH          | nth-weekday | [2100, -5, 1, 3] | [2100, 3, 1]   |
      | YEAR-53-PRESENT            | nth-weekday | [2041, 53, 2]    | [2041, 12, 31] |
      | YEAR-53-ABSENT             | nth-weekday | [2040, 53, 2]    | null           |
      | YEAR-NEG53-ABSENT          | nth-weekday | [2040, -53, 2]   | null           |

  @undecided
  Scenario Outline: Fractional and negative-zero occurrences [<case>]
    When the calendar profile computes <function> of <arguments>
    Then the computed value is <value>

    Examples:
      | case           | function    | arguments          | value         |
      | FRACTION-FIRST | nth-weekday | [2040, 1.5, 2, 4]  | [2040, 4, 3]  |
      | FRACTION-LAST  | nth-weekday | [2040, -1.5, 2, 4] | [2040, 4, 24] |
      | NEGATIVE-ZERO  | nth-weekday | [2040, -0.0, 2, 4] | rejected      |
      | FRACTION-YEAR  | nth-weekday | [2040, 2.5, 2]     | [2040, 1, 10] |
