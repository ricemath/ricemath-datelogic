@calendar @week-rules-edges
Feature: Calendar week-number edge requests
  These rows cover invalid, incomplete and year-limit requests.

  Background:
    Given the proleptic Gregorian civil calendar in UTC
    And the language context is English
    And these requests do not depend on the current clock
    And profile calendar means the route that returns week pairs and inverse dates
    And weekday numbers 1 through 7 mean Monday through Sunday
    And rule janN makes week one the week containing January N
    And civil date fields are ordered as [year, month, day]
    And an inverse date outcome is ordered as [year, month, day]
    And a forward week outcome is ordered as [week-year, week-number]
    And null in a request or outcome means an absent value

  Scenario Outline: Answer a calendar week request
    Given calendar uses week rule <rule> and first weekday <configured first>
    When I make <request>
    Then the outcome is <outcome>

    Examples:
      | case | rule | configured first | request | outcome |
      | WRE-CAL-INVERSE-WEEK-0 | jan4 | 1 | first date of configured week {"week_year":2040,"week":0} | the request is rejected |
      | WRE-CAL-INVERSE-WEEK-NEG1 | jan4 | 1 | first date of configured week {"week_year":2040,"week":-1} | the request is rejected |
      | WRE-CAL-INVERSE-WEEK-52 | jan4 | 1 | first date of configured week {"week_year":2040,"week":52} | [2040,12,24] |
      | WRE-CAL-INVERSE-WEEK-53 | jan4 | 1 | first date of configured week {"week_year":2040,"week":53} | [2040,12,31] |
      | WRE-CAL-INVERSE-WEEK-54 | jan4 | 1 | first date of configured week {"week_year":2040,"week":54} | the request is rejected |
      | WRE-CAL-INVERSE-WEEK-ABSENT | jan4 | 1 | first date of configured week {"week_year":2040,"week":null} | the request is rejected |
      | WRE-CAL-INVERSE-WEEK-TEXT | jan4 | 1 | first date of configured week {"week_year":2040,"week":"two"} | the request is rejected |
      | WRE-CAL-INVERSE-YEAR-ABSENT | jan4 | 1 | first date of configured week {"week_year":null,"week":1} | the request is rejected |
      | WRE-CAL-INVERSE-YEAR-NEG1 | jan4 | 1 | first date of configured week {"week_year":-1,"week":1} | [-1,1,3] |
      | WRE-CAL-INVERSE-YEAR-0 | jan4 | 1 | first date of configured week {"week_year":0,"week":1} | [0,1,2] |
      | WRE-CAL-INVERSE-YEAR-1 | jan4 | 1 | first date of configured week {"week_year":1,"week":1} | [1,1,1] |
      | WRE-CAL-INVERSE-YEAR-9999 | jan4 | 1 | first date of configured week {"week_year":9999,"week":1} | [9999,1,4] |
      | WRE-CAL-INVERSE-YEAR-10000 | jan4 | 1 | first date of configured week {"week_year":10000,"week":1} | [10000,1,3] |
      | WRE-CAL-INVERSE-YEAR-TEXT | jan4 | 1 | first date of configured week {"week_year":"year","week":1} | the request is rejected |
      | WRE-CAL-FORWARD-DATE-VALID | jan4 | 1 | week pair for civil fields [2040,1,1] | [2039,52] |
      | WRE-CAL-FORWARD-DATE-EMPTY | jan4 | 1 | week pair for civil fields [] | the request is rejected |
      | WRE-CAL-FORWARD-DATE-YEAR | jan4 | 1 | week pair for civil fields [2040] | the request is rejected |
      | WRE-CAL-FORWARD-DATE-YEAR-MONTH | jan4 | 1 | week pair for civil fields [2040,1] | the request is rejected |
      | WRE-CAL-FORWARD-DATE-EXTRA | jan4 | 1 | week pair for civil fields [2040,1,1,12] | [2039,52] |
      | WRE-CAL-FORWARD-DATE-MONTH-0 | jan4 | 1 | week pair for civil fields [2040,0,1] | the request is rejected |
      | WRE-CAL-FORWARD-DATE-MONTH-13 | jan4 | 1 | week pair for civil fields [2040,13,1] | the request is rejected |
      | WRE-CAL-FORWARD-DATE-DAY-0 | jan4 | 1 | week pair for civil fields [2040,1,0] | the request is rejected |
      | WRE-CAL-FORWARD-DATE-DAY-32 | jan4 | 1 | week pair for civil fields [2040,1,32] | the request is rejected |
      | WRE-CAL-FORWARD-DATE-FEB-30 | jan4 | 1 | week pair for civil fields [2040,2,30] | the request is rejected |
      | WRE-CAL-FORWARD-DATE-YEAR-NEG1 | jan4 | 1 | week pair for civil fields [-1,1,1] | [-2,52] |
      | WRE-CAL-FORWARD-DATE-YEAR-0 | jan4 | 1 | week pair for civil fields [0,1,1] | [-1,52] |
      | WRE-CAL-FORWARD-DATE-YEAR-1 | jan4 | 1 | week pair for civil fields [1,1,1] | [1,1] |
      | WRE-CAL-FORWARD-DATE-YEAR-9999 | jan4 | 1 | week pair for civil fields [9999,1,1] | [9998,53] |
      | WRE-CAL-FORWARD-DATE-YEAR-10000 | jan4 | 1 | week pair for civil fields [10000,1,1] | [9999,52] |
      | WRE-CAL-FORWARD-DATE-TEXT-YEAR | jan4 | 1 | week pair for civil fields ["year",1,1] | the request is rejected |
      | WRE-CAL-FORWARD-DATE-TEXT-MONTH | jan4 | 1 | week pair for civil fields [2040,"month",1] | the request is rejected |
      | WRE-CAL-FORWARD-DATE-TEXT-DAY | jan4 | 1 | week pair for civil fields [2040,1,"day"] | the request is rejected |
      | WRE-CAL-FORWARD-ARG-ABSENT | jan4 | 1 | week pair for an absent civil date | the request is rejected |
      | WRE-CAL-ARITY-NO-ARGUMENTS | jan4 | 1 | week pair with the civil date omitted | the request is rejected |
      | WRE-CAL-ARITY-ONE-SCALAR | jan4 | 1 | first date of configured week with the week field omitted | the request is rejected |
      | WRE-CAL-CONFIG-FIRSTWEEKDAY-0 | jan4 | 1 | set first weekday to 0 | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-FIRSTWEEKDAY-8 | jan4 | 1 | set first weekday to 8 | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-FIRSTWEEKDAY-NEG1 | jan4 | 1 | set first weekday to -1 | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-FIRSTWEEKDAY-EMPTY | jan4 | 1 | set first weekday to "" | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-FIRSTWEEKDAY-ABSENT | jan4 | 1 | set first weekday to "absent value" | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-FIRSTWEEKDAY-MISSING | jan4 | 1 | set first weekday to "omitted value" | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-FIRSTWEEKDAY-NAME | jan4 | 1 | set first weekday to "Monday" | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-FIRSTWEEKDAY-FRACTION | jan4 | 1 | set first weekday to 1.5 | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-WEEKRULE-JAN0 | jan4 | 1 | set first-week rule to "jan0" | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-WEEKRULE-JAN8 | jan4 | 1 | set first-week rule to "jan8" | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-WEEKRULE-DOW0 | jan4 | 1 | set first-week rule to "dow0" | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-WEEKRULE-DOW8 | jan4 | 1 | set first-week rule to "dow8" | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-WEEKRULE-EMPTY | jan4 | 1 | set first-week rule to "" | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-WEEKRULE-ABSENT | jan4 | 1 | set first-week rule to "absent value" | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-WEEKRULE-MISSING | jan4 | 1 | set first-week rule to "omitted value" | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-WEEKRULE-FIRST-DAY | jan4 | 1 | set first-week rule to "first-day" | {"configuration_after":{"first_weekday":1,"first_week_rule":"jan4"},"control_week_pair":[2039,52]} |
      | WRE-CAL-CONFIG-WEEKRULE-UPPERCASE | jan4 | 1 | set first-week rule to "JAN4" | {"configuration_after":{"first_weekday":1,"first_week_rule":"JAN4"},"control_week_pair":[2039,52]} |
