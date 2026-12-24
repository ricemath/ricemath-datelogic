@epoch @edge
Feature: Epoch seconds at boundaries
  Seconds are signed and count from 1970-01-01 00:00:00 UTC.

  Scenario Outline: Civil fields far from the epoch [<case>]
    When the <profile> profile computes <function> of <arguments>
    Then the computed value is <value>

    Examples:
      | case            | profile  | function      | arguments                    | value        |
      | FIRST-CAL       | calendar | epoch-seconds | [["0001", 1, 1, 0, 0, 0]]    | -62135596800 |
      | 1900-SERVICE    | calendar | epoch-seconds | [[1900, 3, 1, 0, 0, 0]]      | -2203891200  |
      | INT32-MIN-CAL   | calendar | epoch-seconds | [[1901, 12, 13, 20, 45, 52]] | -2147483648  |
      | DAY-BEFORE-CAL  | calendar | epoch-seconds | [[1969, 12, 31, 0, 0, 0]]    | -86400       |
      | INT32-MAX-CAL   | calendar | epoch-seconds | [[2038, 1, 19, 3, 14, 7]]    | 2147483647   |
      | 2100-SERVICE    | calendar | epoch-seconds | [[2100, 3, 1, 0, 0, 0]]      | 4107542400   |
      | LAST-CAL        | calendar | epoch-seconds | [[9999, 12, 31, 23, 59, 59]] | 253402300799 |
      | END-OF-DAY-CAL  | calendar | epoch-seconds | [[2040, 2, 29, 24, 0, 0]]    | 2214172800   |
      | FIRST-TEXT      | text     | epoch-seconds | [1, 1, "0001", 0, 0, 0]      | -62135596800 |
      | 1900-CURRENT    | text     | epoch-seconds | [3, 1, 1900, 0, 0, 0]        | -2203891200  |
      | INT32-MIN-TEXT  | text     | epoch-seconds | [12, 13, 1901, 20, 45, 52]   | -2147483648  |
      | DAY-BEFORE-TEXT | text     | epoch-seconds | [12, 31, 1969, 0, 0, 0]      | -86400       |
      | INT32-MAX-TEXT  | text     | epoch-seconds | [1, 19, 2038, 3, 14, 7]      | 2147483647   |
      | 2100-CURRENT    | text     | epoch-seconds | [3, 1, 2100, 0, 0, 0]        | 4107542400   |
      | LAST-TEXT       | text     | epoch-seconds | [12, 31, 9999, 23, 59, 59]   | 253402300799 |
      | END-OF-DAY-TEXT | text     | epoch-seconds | [2, 29, 2040, 24, 0, 0]      | 2214172800   |

  Scenario Outline: Recover civil fields far from the epoch [<case>]
    When the calendar profile computes <function> of <arguments>
    Then the computed value is <value>

    Examples:
      | case                  | function      | arguments      | value                      |
      | FIRST                 | epoch-seconds | [-62135596800] | [1, 1, 1, 0, 0, 0]         |
      | 1900                  | epoch-seconds | [-2208988800]  | [1900, 1, 1, 0, 0, 0]      |
      | BELOW-INT32           | epoch-seconds | [-2147483649]  | [1901, 12, 13, 20, 45, 51] |
      | MINUS-ONE-DAY-AND-ONE | epoch-seconds | [-86401]       | [1969, 12, 30, 23, 59, 59] |
      | MINUS-ONE-DAY         | epoch-seconds | [-86400]       | [1969, 12, 31, 0, 0, 0]    |
      | INT32-MAX             | epoch-seconds | [2147483647]   | [2038, 1, 19, 3, 14, 7]    |
      | 2100                  | epoch-seconds | [4107542400]   | [2100, 3, 1, 0, 0, 0]      |
      | LAST                  | epoch-seconds | [253402300799] | [9999, 12, 31, 23, 59, 59] |

  @undecided
  Scenario Outline: Seconds outside the supported years and fractional seconds [<case>]
    When the calendar profile computes <function> of <arguments>
    Then the computed value is <value>

    Examples:
      | case              | function      | arguments      | value                        |
      | AFTER-LAST-YEAR   | epoch-seconds | [253402300800] | rejected                     |
      | BEFORE-FIRST-YEAR | epoch-seconds | [-62135596801] | rejected                     |
      | FRACTION          | epoch-seconds | [1.5]          | [1970, 1, 1, 0, 0, 1.5]      |
      | NEGATIVE-FRACTION | epoch-seconds | [-1.5]         | [1969, 12, 31, 23, 59, 58.5] |

  Scenario: A date that was never set has no epoch seconds
    When I request epoch seconds from a date that was never set
    Then no epoch value is returned

  @undecided
  Scenario: Replacing an instant with one after year 9999 fails and keeps the value
    Given a stored date-time "2040-04-13 12:34:56" in "Etc/UTC"
    When I replace its instant with epoch seconds 253402300800
    Then replacement reports failure status 1 with an empty error
    And the stored date-time is "2040-04-13 12:34:56" in "Etc/UTC"
