@calendar @year-day @edge
Feature: Ordinal conversion at boundaries

  Scenario Outline: Century, 400-year and supported-year boundaries [<case>]
    When the <profile> profile computes <function> of <arguments>
    Then the computed value is <value>

    Examples:
      | case                | profile  | function        | arguments   | value                   |
      | INV-CENTURY-CAL     | calendar | date-of-ordinal | [1900, 60]  | [1900, 3, 1]            |
      | INV-400-SERVICE     | calendar | date-of-ordinal | [2000, 60]  | [2000, 2, 29]           |
      | INV-FIRST-YEAR-CAL  | calendar | date-of-ordinal | ["0001", 1] | [1, 1, 1]               |
      | INV-LAST-YEAR-CAL   | calendar | date-of-ordinal | [9999, 365] | [9999, 12, 31]          |
      | INV-CENTURY-TEXT    | text     | date-of-ordinal | [1900, 60]  | [1900, 3, 1, 0, 0, 0]   |
      | INV-400-CURRENT     | text     | date-of-ordinal | [2000, 60]  | [2000, 2, 29, 0, 0, 0]  |
      | INV-FIRST-YEAR-TEXT | text     | date-of-ordinal | ["0001", 1] | [1, 1, 1, 0, 0, 0]      |
      | INV-LAST-YEAR-TEXT  | text     | date-of-ordinal | [9999, 365] | [9999, 12, 31, 0, 0, 0] |

  @undecided
  Scenario Outline: Out-of-range and fractional ordinals [<case>]
    When the <profile> profile computes <function> of <arguments>
    Then the computed value is <value>

    Examples:
      | case               | profile  | function        | arguments          | value                           |
      | OVERFLOW-CAL       | calendar | date-of-ordinal | [2100, 366]        | rejected                        |
      | OVERFLOW-TEXT      | text     | date-of-ordinal | [2100, 366]        | rejected                        |
      | HALF-CAL           | calendar | date-of-ordinal | [2040, 0.5]        | rejected                        |
      | HALF-TEXT          | text     | date-of-ordinal | [2040, 0.5]        | rejected                        |
      | MINUS-HALF-CAL     | calendar | date-of-ordinal | [2040, -0.5]       | rejected                        |
      | NEARLY-367-SERVICE | calendar | date-of-ordinal | [2040, 366.999999] | [2040, 12, 31, 23, 59, "59.91"] |
