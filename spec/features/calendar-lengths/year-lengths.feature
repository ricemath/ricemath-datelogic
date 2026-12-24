@calendar-lengths
Feature: Length of Gregorian years
  Century controls distinguish divisibility by 100 from divisibility by 400.

  Background:
    Given the calendar zone is "Etc/UTC" and the fixed clock is "2040-02-28 10:20:30"
    And the calendar uses the proleptic Gregorian leap-year rule

  Scenario Outline: Report ordinary and century year lengths
    Given I use the <profile> profile
    When I request the length of year <year>
    Then the calendar.days-in-year result is <result>

    Examples:
      | case           | profile  | year | result     |
      | CL-CAL-Y-1900  | calendar | 1900 | number 365 |
      | CL-CAL-Y-2000  | calendar | 2000 | number 366 |
      | CL-CAL-Y-2039  | calendar | 2039 | number 365 |
      | CL-CAL-Y-2040  | calendar | 2040 | number 366 |
      | CL-CAL-Y-2100  | calendar | 2100 | number 365 |
      | CL-TEXT-Y-1900 | text     | 1900 | number 365 |
      | CL-TEXT-Y-2000 | text     | 2000 | number 366 |
      | CL-TEXT-Y-2039 | text     | 2039 | number 365 |
      | CL-TEXT-Y-2040 | text     | 2040 | number 366 |
      | CL-TEXT-Y-2100 | text     | 2100 | number 365 |
