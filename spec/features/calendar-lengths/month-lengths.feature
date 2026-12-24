@calendar-lengths
Feature: Length of each Gregorian month
  Each row is one days-in-month request with a numeric year and month.

  Background:
    Given the calendar zone is "Etc/UTC" and the fixed clock is "2040-02-28 10:20:30"
    And the calendar uses the proleptic Gregorian leap-year rule

  Scenario Outline: Report every month in representative common and leap years
    Given I use the <profile> profile
    When I request the length of month <month> in year <year>
    Then the calendar.days-in-month result is <result>

    Examples:
      | case              | profile  | year | month | result    |
      | CL-CAL-M-2039-01  | calendar | 2039 | 1     | number 31 |
      | CL-CAL-M-2039-02  | calendar | 2039 | 2     | number 28 |
      | CL-CAL-M-2039-03  | calendar | 2039 | 3     | number 31 |
      | CL-CAL-M-2039-04  | calendar | 2039 | 4     | number 30 |
      | CL-CAL-M-2039-05  | calendar | 2039 | 5     | number 31 |
      | CL-CAL-M-2039-06  | calendar | 2039 | 6     | number 30 |
      | CL-CAL-M-2039-07  | calendar | 2039 | 7     | number 31 |
      | CL-CAL-M-2039-08  | calendar | 2039 | 8     | number 31 |
      | CL-CAL-M-2039-09  | calendar | 2039 | 9     | number 30 |
      | CL-CAL-M-2039-10  | calendar | 2039 | 10    | number 31 |
      | CL-CAL-M-2039-11  | calendar | 2039 | 11    | number 30 |
      | CL-CAL-M-2039-12  | calendar | 2039 | 12    | number 31 |
      | CL-CAL-M-2040-01  | calendar | 2040 | 1     | number 31 |
      | CL-CAL-M-2040-02  | calendar | 2040 | 2     | number 29 |
      | CL-CAL-M-2040-03  | calendar | 2040 | 3     | number 31 |
      | CL-CAL-M-2040-04  | calendar | 2040 | 4     | number 30 |
      | CL-CAL-M-2040-05  | calendar | 2040 | 5     | number 31 |
      | CL-CAL-M-2040-06  | calendar | 2040 | 6     | number 30 |
      | CL-CAL-M-2040-07  | calendar | 2040 | 7     | number 31 |
      | CL-CAL-M-2040-08  | calendar | 2040 | 8     | number 31 |
      | CL-CAL-M-2040-09  | calendar | 2040 | 9     | number 30 |
      | CL-CAL-M-2040-10  | calendar | 2040 | 10    | number 31 |
      | CL-CAL-M-2040-11  | calendar | 2040 | 11    | number 30 |
      | CL-CAL-M-2040-12  | calendar | 2040 | 12    | number 31 |
      | CL-TEXT-M-2039-01 | text     | 2039 | 1     | number 31 |
      | CL-TEXT-M-2039-02 | text     | 2039 | 2     | number 28 |
      | CL-TEXT-M-2039-03 | text     | 2039 | 3     | number 31 |
      | CL-TEXT-M-2039-04 | text     | 2039 | 4     | number 30 |
      | CL-TEXT-M-2039-05 | text     | 2039 | 5     | number 31 |
      | CL-TEXT-M-2039-06 | text     | 2039 | 6     | number 30 |
      | CL-TEXT-M-2039-07 | text     | 2039 | 7     | number 31 |
      | CL-TEXT-M-2039-08 | text     | 2039 | 8     | number 31 |
      | CL-TEXT-M-2039-09 | text     | 2039 | 9     | number 30 |
      | CL-TEXT-M-2039-10 | text     | 2039 | 10    | number 31 |
      | CL-TEXT-M-2039-11 | text     | 2039 | 11    | number 30 |
      | CL-TEXT-M-2039-12 | text     | 2039 | 12    | number 31 |
      | CL-TEXT-M-2040-01 | text     | 2040 | 1     | number 31 |
      | CL-TEXT-M-2040-02 | text     | 2040 | 2     | number 29 |
      | CL-TEXT-M-2040-03 | text     | 2040 | 3     | number 31 |
      | CL-TEXT-M-2040-04 | text     | 2040 | 4     | number 30 |
      | CL-TEXT-M-2040-05 | text     | 2040 | 5     | number 31 |
      | CL-TEXT-M-2040-06 | text     | 2040 | 6     | number 30 |
      | CL-TEXT-M-2040-07 | text     | 2040 | 7     | number 31 |
      | CL-TEXT-M-2040-08 | text     | 2040 | 8     | number 31 |
      | CL-TEXT-M-2040-09 | text     | 2040 | 9     | number 30 |
      | CL-TEXT-M-2040-10 | text     | 2040 | 10    | number 31 |
      | CL-TEXT-M-2040-11 | text     | 2040 | 11    | number 30 |
      | CL-TEXT-M-2040-12 | text     | 2040 | 12    | number 31 |
