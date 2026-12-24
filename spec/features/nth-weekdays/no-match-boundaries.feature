@calendar @nth-weekday
Feature: Occurrences that do not exist
  Each row gives an ordered three-field date or no result for one request.
  Years run from 0001 to 9999, weekdays from 1 (Monday) to 7 (Sunday). An omitted month means the whole year.

  Background:
    Given each case starts in a fresh process and temporary working directory
    And the timezone is UTC, the language is English, and the locale is C UTF-8
    And weekday 1 means Monday through weekday 7 meaning Sunday
    And positive occurrences count forward and negative occurrences count backward

  Scenario Outline: Find one ordinal weekday occurrence
    Given I select profile calendar
    When I request an ordinal weekday with <request>
    Then the outcome is <result>

    Examples:
      | case | request | result |
      | NWD-P4-MONTH-FIFTH-NO-MATCH | {"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":5},"weekday":{"type":"number","value":1},"month":{"type":"number","value":2}} | {"status":"completed","value":{"type":"absent"}} |
      | NWD-P4-MONTH-NEG-FIFTH-NO-MATCH | {"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":-5},"weekday":{"type":"number","value":2},"month":{"type":"number","value":2}} | {"status":"completed","value":{"type":"absent"}} |
      | NWD-P4-YEAR-53-NO-MATCH | {"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":53},"weekday":{"type":"number","value":4},"month":{"type":"omitted"}} | {"status":"completed","value":{"type":"absent"}} |
      | NWD-P4-YEAR-NEG53-NO-MATCH | {"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":-53},"weekday":{"type":"number","value":5},"month":{"type":"omitted"}} | {"status":"completed","value":{"type":"absent"}} |
