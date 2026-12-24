@calendar @year-day @undecided
Feature: Year-day conversions for unusual inputs

  Background:
    Given three civil fields are ordered year, month, day
    And six civil fields are ordered year, month, day, hour, minute, second
    Given the year-day profile "gregorian-2040" has:
      | setting                 | value                          |
      | calendar                | proleptic Gregorian            |
      | supported year interval | 0001 through 9999              |
      | fixed clock   | 2040-02-28 10:20:30 in Etc/UTC |
      | process time zone       | Etc/UTC                        |
      | input language          | English                        |
      | input date order        | month-day-year                 |
      | external config files   | ignored                        |

  Scenario Outline: Short-year interpretation for <case>
    Given year-day profile "text" has short-year setting "C19"
    When it requests the ordinal within the year for year text "00", month 3, and day 1
    Then the numeric ordinal is exactly <ordinal>

    Examples:
      | case                   | ordinal |
      | YDC-FWD-TEXT-SHORT-C19 | 61      |

  Scenario: A leap day in a common year is rejected
    Given year-day profile "calendar service"
    When it requests the ordinal within the year for civil fields [2039,2,29]
    Then the numeric ordinal is rejected

  Scenario Outline: Out-of-domain inverse inputs expose unchecked fields for <case>
    Given year-day profile "<profile>"
    When it requests civil fields for year <year> and ordinal <ordinal>
    Then the ordered fields are <fields>

    Examples:
      | case                     | profile          | year | ordinal | fields   |
      | YDC-EDGE-CAL-COMMON-366  | calendar service | 2039 | 366     | rejected |
      | YDC-EDGE-CAL-LEAP-367    | calendar service | 2040 | 367     | rejected |
      | YDC-EDGE-CAL-ZERO        | calendar service | 2040 | 0       | rejected |
      | YDC-EDGE-CAL-NEGATIVE    | calendar service | 2040 | -1      | rejected |
      | YDC-EDGE-TEXT-COMMON-366 | text             | 2039 | 366     | rejected |
