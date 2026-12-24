@calendar-lengths
Feature: Ordered month lengths and short years
  An all-month request returns January through December in order.
  A short-year setting selects the hundred-year window before the leap-year rule is applied.

  Background:
    Given the calendar zone is "Etc/UTC" and the fixed clock is "2040-02-28 10:20:30"
    And the calendar uses the proleptic Gregorian leap-year rule

  Scenario Outline: Return all month lengths in calendar order
    Given I use the calendar profile
    When I request all month lengths for year <year>
    Then the calendar.days-in-month result is <result>

    Examples:
      | case                | year | result                                                |
      | CL-CAL-M0-2039-LIST | 2039 | ordered numbers [31,28,31,30,31,30,31,31,30,31,30,31] |
      | CL-CAL-M0-2040-LIST | 2040 | ordered numbers [31,29,31,30,31,30,31,31,30,31,30,31] |
