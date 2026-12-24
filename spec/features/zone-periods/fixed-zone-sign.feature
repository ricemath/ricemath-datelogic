@timezone @periods @undecided
Feature: Fixed zones with a sign in the name
  The IANA zone Etc/GMT+5 is five hours behind UTC.

  Background:
    Given timezone data "tzdata2026c" and rules "tzcode2026c"
    And the process zone is "Etc/UTC"

  Scenario Outline: A fixed zone named Etc/GMT+5 is five hours behind UTC for <case>
    When I make the request <request>
    Then the period summary is "<period>"

    Examples:
      | case | request | period |
      | ZP-ALL-FIXED | {"year":2040,"zone":"Etc/GMT+5"} | 0001-01-02 00:00:00 UTC through 9999-12-31 00:00:00 UTC, -05:00:00, -05, dst 0 |
      | ZP-DATE-WALL-FIXED | {"date":[2040,6,1,12,0,0],"isdst":0,"wall_clock":true,"zone":"Etc/GMT+5"} | 0001-01-02 00:00:00 UTC through 9999-12-31 00:00:00 UTC, -05:00:00, -05, dst 0 |
