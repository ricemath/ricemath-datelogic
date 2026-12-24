@undecided @week-year-start
Feature: Week-year-start outcomes outside the supported year domain
  These rows state the outcome for unusual years. The
  fields are not a valid civil date. Omitted, absent, and empty remain distinct.

  Background:
    Given the fixed calendar profile is
      | property | value |
      | calendar | proleptic Gregorian |
      | first weekday | Monday, numbered 1 where Monday=1 through Sunday=7 |
      | week-one rule | jan4, meaning week one contains January 4 |
      | language | English |
      | timezone | Etc/UTC |
      | fixed clock | no clock input is used by this operation |

  Scenario Outline: Find the week-year start for an unusual year
    When I request calendar.week-year-start with typed arguments <typed arguments>
    Then the ordered fields are <fields>
    And the request uses profile fixed calendar

    Examples:
      | case          | typed arguments                     | fields                            |
      | WYS-OMITTED   | []                                  | rejected                          |
      | WYS-ABSENT    | [{"kind":"absent"}]                 | rejected                          |
      | WYS-EMPTY     | [{"kind":"text","value":""}]        | rejected                          |
      | WYS-TEXT      | [{"kind":"text","value":"year"}]    | rejected                          |
      | WYS-FRACTION  | [{"kind":"decimal","value":2000.5}] | {"year":2000.5,"month":1,"day":3} |
      | WYS-ZERO      | [{"kind":"integer","value":0}]      | {"year":0,"month":1,"day":2}      |
      | WYS-NEGATIVE  | [{"kind":"integer","value":-1}]     | {"year":-1,"month":1,"day":3}     |
      | WYS-YEAR10000 | [{"kind":"integer","value":10000}]  | {"year":10000,"month":1,"day":3}  |
