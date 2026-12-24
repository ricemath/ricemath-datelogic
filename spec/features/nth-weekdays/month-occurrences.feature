@calendar @nth-weekday
Feature: Monthly ordinal weekday occurrences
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
      | NWD-P2-MONTH-FIRST-FORWARD | {"year":{"type":"number","value":2040},"occurrence":{"type":"number","value":1},"weekday":{"type":"number","value":3},"month":{"type":"number","value":2}} | {"status":"completed","value":{"type":"ordered-date-fields","field_order":["year","month","day"],"fields":[{"type":"number","value":2040},{"type":"number","value":2},{"type":"number","value":1}]}} |
      | NWD-P2-MONTH-LATER-FORWARD | {"year":{"type":"number","value":2040},"occurrence":{"type":"number","value":2},"weekday":{"type":"number","value":7},"month":{"type":"number","value":2}} | {"status":"completed","value":{"type":"ordered-date-fields","field_order":["year","month","day"],"fields":[{"type":"number","value":2040},{"type":"number","value":2},{"type":"number","value":12}]}} |
      | NWD-P2-MONTH-FIFTH-FORWARD | {"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":5},"weekday":{"type":"number","value":4},"month":{"type":"number","value":5}} | {"status":"completed","value":{"type":"ordered-date-fields","field_order":["year","month","day"],"fields":[{"type":"number","value":2041},{"type":"number","value":5},{"type":"number","value":30}]}} |
      | NWD-P2-MONTH-LAST-REVERSE | {"year":{"type":"number","value":2040},"occurrence":{"type":"number","value":-1},"weekday":{"type":"number","value":4},"month":{"type":"number","value":2}} | {"status":"completed","value":{"type":"ordered-date-fields","field_order":["year","month","day"],"fields":[{"type":"number","value":2040},{"type":"number","value":2},{"type":"number","value":23}]}} |
      | NWD-P2-MONTH-LATER-REVERSE | {"year":{"type":"number","value":2040},"occurrence":{"type":"number","value":-2},"weekday":{"type":"number","value":1},"month":{"type":"number","value":2}} | {"status":"completed","value":{"type":"ordered-date-fields","field_order":["year","month","day"],"fields":[{"type":"number","value":2040},{"type":"number","value":2},{"type":"number","value":20}]}} |
      | NWD-P2-MONTH-FIFTH-REVERSE | {"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":-5},"weekday":{"type":"number","value":5},"month":{"type":"number","value":5}} | {"status":"completed","value":{"type":"ordered-date-fields","field_order":["year","month","day"],"fields":[{"type":"number","value":2041},{"type":"number","value":5},{"type":"number","value":3}]}} |
