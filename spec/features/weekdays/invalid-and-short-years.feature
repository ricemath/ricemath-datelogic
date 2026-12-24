@calendar @weekday
Feature: Malformed weekday inputs and short years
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
      | case | profile | request | result |
      | WD-P3-FIELD-CAL-MONTH-ZERO | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":0},"day":{"type":"number","value":15}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-MONTH-13 | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":13},"day":{"type":"number","value":15}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-MONTH-NEG1 | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":-1},"day":{"type":"number","value":15}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-MONTH-FRACTION | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1.5},"day":{"type":"number","value":15}}} | {"calls":[{"status":"completed","weekday":7}]} |
      | WD-P3-FIELD-CAL-DAY-ZERO | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1},"day":{"type":"number","value":0}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-DAY-NEG1 | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1},"day":{"type":"number","value":-1}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-DAY-32 | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1},"day":{"type":"number","value":32}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-DAY-FRACTION | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1},"day":{"type":"number","value":1.5}}} | {"calls":[{"status":"completed","weekday":7}]} |
      | WD-P3-FIELD-CAL-COMMON-FEB29 | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2041},"month":{"type":"number","value":2},"day":{"type":"number","value":29}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-LEAP-FEB30 | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":2},"day":{"type":"number","value":30}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-APRIL31 | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":4},"day":{"type":"number","value":31}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-YEAR-ZERO | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":0},"month":{"type":"number","value":1},"day":{"type":"number","value":1}}} | {"calls":[{"status":"completed","weekday":7}]} |
      | WD-P3-FIELD-CAL-YEAR-NEG1 | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":-1},"month":{"type":"number","value":1},"day":{"type":"number","value":1}}} | {"calls":[{"status":"completed","weekday":6}]} |
      | WD-P3-FIELD-CAL-YEAR-10000 | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":10000},"month":{"type":"number","value":1},"day":{"type":"number","value":1}}} | {"calls":[{"status":"completed","weekday":6}]} |
      | WD-P3-FIELD-CAL-YEAR-FRACTION | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040.5},"month":{"type":"number","value":1},"day":{"type":"number","value":1}}} | {"calls":[{"status":"completed","weekday":7}]} |
      | WD-P3-FIELD-CAL-YEAR-EMPTY | calendar | {"shape":"three named date fields","fields":{"year":{"type":"empty-text"},"month":{"type":"number","value":1},"day":{"type":"number","value":1}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-MONTH-EMPTY | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"empty-text"},"day":{"type":"number","value":1}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-DAY-EMPTY | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1},"day":{"type":"empty-text"}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-YEAR-NONNUMERIC | calendar | {"shape":"three named date fields","fields":{"year":{"type":"text","value":"year"},"month":{"type":"number","value":1},"day":{"type":"number","value":1}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-MONTH-NONNUMERIC | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"text","value":"month"},"day":{"type":"number","value":1}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-DAY-NONNUMERIC | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1},"day":{"type":"text","value":"day"}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-YEAR-ABSENT | calendar | {"shape":"three named date fields","fields":{"year":{"type":"absent"},"month":{"type":"number","value":1},"day":{"type":"number","value":1}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-MONTH-ABSENT | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"absent"},"day":{"type":"number","value":1}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-CAL-DAY-ABSENT | calendar | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1},"day":{"type":"absent"}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-MONTH-ZERO | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":0},"day":{"type":"number","value":15}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-MONTH-13 | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":13},"day":{"type":"number","value":15}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-MONTH-NEG1 | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":-1},"day":{"type":"number","value":15}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-MONTH-FRACTION | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1.5},"day":{"type":"number","value":15}}} | {"calls":[{"status":"completed","weekday":7}]} |
      | WD-P3-FIELD-TEXT-DAY-ZERO | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1},"day":{"type":"number","value":0}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-DAY-NEG1 | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1},"day":{"type":"number","value":-1}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-DAY-32 | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1},"day":{"type":"number","value":32}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-DAY-FRACTION | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1},"day":{"type":"number","value":1.5}}} | {"calls":[{"status":"completed","weekday":7}]} |
      | WD-P3-FIELD-TEXT-COMMON-FEB29 | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2041},"month":{"type":"number","value":2},"day":{"type":"number","value":29}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-LEAP-FEB30 | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":2},"day":{"type":"number","value":30}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-APRIL31 | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":4},"day":{"type":"number","value":31}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-YEAR-ZERO | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":0},"month":{"type":"number","value":1},"day":{"type":"number","value":1}}} | {"calls":[{"status":"completed","weekday":7}]} |
      | WD-P3-FIELD-TEXT-YEAR-NEG1 | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":-1},"month":{"type":"number","value":1},"day":{"type":"number","value":1}}} | {"calls":[{"status":"completed","weekday":6}]} |
      | WD-P3-FIELD-TEXT-YEAR-10000 | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":10000},"month":{"type":"number","value":1},"day":{"type":"number","value":1}}} | {"calls":[{"status":"completed","weekday":6}]} |
      | WD-P3-FIELD-TEXT-YEAR-FRACTION | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040.5},"month":{"type":"number","value":1},"day":{"type":"number","value":1}}} | {"calls":[{"status":"completed","weekday":7}]} |
      | WD-P3-FIELD-TEXT-YEAR-EMPTY | text | {"shape":"three named date fields","fields":{"year":{"type":"empty-text"},"month":{"type":"number","value":1},"day":{"type":"number","value":1}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-MONTH-EMPTY | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"empty-text"},"day":{"type":"number","value":1}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-DAY-EMPTY | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1},"day":{"type":"empty-text"}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-YEAR-NONNUMERIC | text | {"shape":"three named date fields","fields":{"year":{"type":"text","value":"year"},"month":{"type":"number","value":1},"day":{"type":"number","value":1}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-MONTH-NONNUMERIC | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"text","value":"month"},"day":{"type":"number","value":1}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-DAY-NONNUMERIC | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1},"day":{"type":"text","value":"day"}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-YEAR-ABSENT | text | {"shape":"three named date fields","fields":{"year":{"type":"absent"},"month":{"type":"number","value":1},"day":{"type":"number","value":1}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-MONTH-ABSENT | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"absent"},"day":{"type":"number","value":1}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-FIELD-TEXT-DAY-ABSENT | text | {"shape":"three named date fields","fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":1},"day":{"type":"absent"}}} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-MISSING-CAL-ALL | calendar | {"shape":"positional fields","field_order":["year","month","day"],"provided":[]} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-MISSING-CAL-AFTER-FIRST | calendar | {"shape":"positional fields","field_order":["year","month","day"],"provided":[{"type":"number","value":2040}]} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-MISSING-CAL-AFTER-SECOND | calendar | {"shape":"positional fields","field_order":["year","month","day"],"provided":[{"type":"number","value":2040},{"type":"number","value":2}]} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-EXTRA-BASE | calendar | {"shape":"positional fields","field_order":["year","month","day"],"provided":[{"type":"number","value":2040},{"type":"number","value":2},{"type":"number","value":29},{"type":"number","value":17}]} | {"calls":[{"status":"completed","weekday":3}]} |
      | WD-P3-MISSING-TEXT-ALL | text | {"shape":"positional fields","field_order":["month","day","year"],"provided":[]} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-MISSING-TEXT-AFTER-FIRST | text | {"shape":"positional fields","field_order":["month","day","year"],"provided":[{"type":"number","value":2}]} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-MISSING-TEXT-AFTER-SECOND | text | {"shape":"positional fields","field_order":["month","day","year"],"provided":[{"type":"number","value":2},{"type":"number","value":29}]} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-EXTRA-TEXT | text | {"shape":"positional fields","field_order":["month","day","year"],"provided":[{"type":"number","value":2},{"type":"number","value":29},{"type":"number","value":2040},{"type":"number","value":17}]} | {"calls":[{"status":"completed","weekday":3}]} |
      | WD-P3-SHAPE-CAL-OMITTED | calendar | {"shape":"omitted date argument"} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-SHAPE-CAL-ABSENT | calendar | {"shape":"absent date argument"} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-SHAPE-CAL-TEXT | calendar | {"shape":"text date argument"} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-SHAPE-CAL-MAPPING | calendar | {"shape":"mapping date argument"} | {"calls":[{"status":"rejected"}]} |
      | WD-P3-SHAPE-CAL-EXTRA-ARG | calendar | {"shape":"date collection plus an extra argument","date_fields":{"year":{"type":"number","value":2040},"month":{"type":"number","value":2},"day":{"type":"number","value":29}},"extra_argument":{"type":"text","value":"ignored"}} | {"calls":[{"status":"completed","weekday":3}]} |
      | WD-P3-SHORT-TEXT-C20-40 | text | {"shape":"short-year positional fields","field_order":["month","day","year"],"provided":[{"type":"number","value":3},{"type":"number","value":1},{"type":"text","value":"40"}],"short_year_rule":{"type":"text","value":"c20"}} | {"calls":[{"status":"completed","weekday":4}]} |
      | WD-P3-SHORT-TEXT-WINDOW89-40 | text | {"shape":"short-year positional fields","field_order":["month","day","year"],"provided":[{"type":"number","value":3},{"type":"number","value":1},{"type":"text","value":"40"}],"short_year_rule":{"type":"text","value":"89"}} | {"calls":[{"status":"completed","weekday":4}]} |
      | WD-P3-SHORT-TEXT-C20-00 | text | {"shape":"short-year positional fields","field_order":["month","day","year"],"provided":[{"type":"number","value":3},{"type":"number","value":1},{"type":"text","value":"00"}],"short_year_rule":{"type":"text","value":"c20"}} | {"calls":[{"status":"completed","weekday":3}]} |
      | WD-P3-SHORT-TEXT-C19-40 | text | {"shape":"short-year positional fields","field_order":["month","day","year"],"provided":[{"type":"number","value":3},{"type":"number","value":1},{"type":"text","value":"40"}],"short_year_rule":{"type":"text","value":"c19"}} | {"calls":[{"status":"completed","weekday":4}]} |
