@calendar @nth-weekday
Feature: Malformed and out-of-domain ordinal weekday inputs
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
      | NWD-P5-OCCURRENCE-ZERO | {"description":"zero occurrence","fields":{"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":0},"weekday":{"type":"number","value":3},"month":{"type":"number","value":5}}} | {"status":"rejected"} |
      | NWD-P5-MONTH-OCCURRENCE-PLUS6 | {"description":"month occurrence above positive limit","fields":{"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":6},"weekday":{"type":"number","value":3},"month":{"type":"number","value":5}}} | {"status":"completed","value":{"type":"absent"}} |
      | NWD-P5-MONTH-OCCURRENCE-MINUS6 | {"description":"month occurrence below negative limit","fields":{"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":-6},"weekday":{"type":"number","value":5},"month":{"type":"number","value":5}}} | {"status":"completed","value":{"type":"absent"}} |
      | NWD-P5-YEAR-OCCURRENCE-PLUS54 | {"description":"year occurrence above positive limit","fields":{"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":54},"weekday":{"type":"number","value":2},"month":{"type":"omitted"}}} | {"status":"completed","value":{"type":"absent"}} |
      | NWD-P5-YEAR-OCCURRENCE-MINUS54 | {"description":"year occurrence below negative limit","fields":{"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":-54},"weekday":{"type":"number","value":2},"month":{"type":"omitted"}}} | {"status":"completed","value":{"type":"absent"}} |
      | NWD-P5-WEEKDAY-ZERO | {"description":"weekday below documented range","fields":{"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":1},"weekday":{"type":"number","value":0},"month":{"type":"number","value":5}}} | {"status":"rejected"} |
      | NWD-P5-WEEKDAY-EIGHT | {"description":"weekday above documented range","fields":{"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":1},"weekday":{"type":"number","value":8},"month":{"type":"number","value":5}}} | {"status":"rejected"} |
      | NWD-P5-MONTH-ZERO | {"description":"false month value selects whole-year mode","fields":{"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":1},"weekday":{"type":"number","value":2},"month":{"type":"number","value":0}}} | {"status":"completed","value":{"type":"ordered-date-fields","field_order":["year","month","day"],"fields":[{"type":"number","value":2041},{"type":"number","value":1},{"type":"number","value":1}]}} |
      | NWD-P5-MONTH-13 | {"description":"month above documented range","fields":{"year":{"type":"number","value":2041},"occurrence":{"type":"number","value":1},"weekday":{"type":"number","value":2},"month":{"type":"number","value":13}}} | {"status":"rejected"} |
      | NWD-P5-ALL-OMITTED | {"description":"all required fields omitted","fields":{"year":{"type":"omitted"},"occurrence":{"type":"omitted"},"weekday":{"type":"omitted"},"month":{"type":"omitted"}}} | {"status":"rejected"} |
      | NWD-P5-ALL-ABSENT | {"description":"all fields explicitly absent","fields":{"year":{"type":"absent"},"occurrence":{"type":"absent"},"weekday":{"type":"absent"},"month":{"type":"absent"}}} | {"status":"rejected"} |
      | NWD-P5-ALL-NONNUMERIC | {"description":"all fields nonnumeric text","fields":{"year":{"type":"text","value":"year"},"occurrence":{"type":"text","value":"occurrence"},"weekday":{"type":"text","value":"weekday"},"month":{"type":"text","value":"month"}}} | {"status":"rejected"} |
