@calendar @weekday
Feature: Every numeric weekday
  The calendar profile takes one ordered year, month, day list. The text profile takes separate
  month, day and year fields and applies short-year rule 89 to a two-digit year.

  Background:
    Given each case starts in a fresh process and temporary working directory
    And the timezone is UTC, the language is English, and the locale is C UTF-8
    And the text profile uses the fixed clock 2040-02-28 10:20:30 UTC
    And weekday 1 means Monday through weekday 7 meaning Sunday
    And a named civil date has fields year, month, and day

  Scenario Outline: Find the weekday of one request
    Given I select profile <profile>
    When I request weekdays with <request>
    Then the ordered outcomes are <result>

    Examples:
      | case         | profile  | request                                            | result                                         |
      | WD-P1-BASE-1 | calendar | {"civil_dates":[{"year":2040,"month":4,"day":9}]}  | {"calls":[{"status":"completed","weekday":1}]} |
      | WD-P1-BASE-2 | calendar | {"civil_dates":[{"year":2040,"month":4,"day":10}]} | {"calls":[{"status":"completed","weekday":2}]} |
      | WD-P1-BASE-3 | calendar | {"civil_dates":[{"year":2040,"month":4,"day":11}]} | {"calls":[{"status":"completed","weekday":3}]} |
      | WD-P1-BASE-4 | calendar | {"civil_dates":[{"year":2040,"month":4,"day":12}]} | {"calls":[{"status":"completed","weekday":4}]} |
      | WD-P1-BASE-5 | calendar | {"civil_dates":[{"year":2040,"month":4,"day":13}]} | {"calls":[{"status":"completed","weekday":5}]} |
      | WD-P1-BASE-6 | calendar | {"civil_dates":[{"year":2040,"month":4,"day":14}]} | {"calls":[{"status":"completed","weekday":6}]} |
      | WD-P1-BASE-7 | calendar | {"civil_dates":[{"year":2040,"month":4,"day":15}]} | {"calls":[{"status":"completed","weekday":7}]} |
      | WD-P1-TEXT-1 | text     | {"civil_dates":[{"year":2040,"month":4,"day":9}]}  | {"calls":[{"status":"completed","weekday":1}]} |
      | WD-P1-TEXT-2 | text     | {"civil_dates":[{"year":2040,"month":4,"day":10}]} | {"calls":[{"status":"completed","weekday":2}]} |
      | WD-P1-TEXT-3 | text     | {"civil_dates":[{"year":2040,"month":4,"day":11}]} | {"calls":[{"status":"completed","weekday":3}]} |
      | WD-P1-TEXT-4 | text     | {"civil_dates":[{"year":2040,"month":4,"day":12}]} | {"calls":[{"status":"completed","weekday":4}]} |
      | WD-P1-TEXT-5 | text     | {"civil_dates":[{"year":2040,"month":4,"day":13}]} | {"calls":[{"status":"completed","weekday":5}]} |
      | WD-P1-TEXT-6 | text     | {"civil_dates":[{"year":2040,"month":4,"day":14}]} | {"calls":[{"status":"completed","weekday":6}]} |
      | WD-P1-TEXT-7 | text     | {"civil_dates":[{"year":2040,"month":4,"day":15}]} | {"calls":[{"status":"completed","weekday":7}]} |
