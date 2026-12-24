@week-year-start @configuration-state
Feature: Week-year starts after configuration changes
  Every row is one reused calendar service and gives its complete ordered request sequence.
  Rejected configuration requests retain the preceding valid week settings.

  Background:
    Given the fixed calendar profile is
      | property | value |
      | calendar | proleptic Gregorian |
      | first weekday | Monday, numbered 1 where Monday=1 through Sunday=7 |
      | week-one rule | jan4, meaning week one contains January 4 |
      | language | English |
      | timezone | Etc/UTC |
      | fixed clock | no clock input is used by this operation |

  Scenario Outline: Read starts across a configuration sequence
    When I execute the request sequence <request sequence>
    Then the returned start-date trace is <start-date trace>
    And the configuration outcome trace is <configuration outcome trace>
    And the request uses profile fixed calendar

    Examples:
      | case | request sequence | start-date trace | configuration outcome trace |
      | WYS-CONFIG-ABA | [{"request":"read configured week-year start","typed arguments":[{"kind":"integer","value":2021}]},{"request":"apply calendar settings","settings":[{"name":"WeekOneRule","value":"jan1"}]},{"request":"read configured week-year start","typed arguments":[{"kind":"integer","value":2021}]},{"request":"apply calendar settings","settings":[{"name":"WeekOneRule","value":"jan4"}]},{"request":"read configured week-year start","typed arguments":[{"kind":"integer","value":2021}]}] | [{"year":2021,"month":1,"day":4},{"year":2020,"month":12,"day":28},{"year":2021,"month":1,"day":4}] | ["accepted","accepted"] |
      | WYS-BAD-FIRSTWEEKDAY | [{"request":"read configured week-year start","typed arguments":[{"kind":"integer","value":2021}]},{"request":"apply calendar settings","settings":[{"name":"FirstWeekday","value":9}]},{"request":"read configured week-year start","typed arguments":[{"kind":"integer","value":2021}]}] | [{"year":2021,"month":1,"day":4},{"year":2021,"month":1,"day":4}] | ["rejected"] |
      | WYS-BAD-WEEKRULE | [{"request":"read configured week-year start","typed arguments":[{"kind":"integer","value":2021}]},{"request":"apply calendar settings","settings":[{"name":"WeekOneRule","value":"dow9"}]},{"request":"read configured week-year start","typed arguments":[{"kind":"integer","value":2021}]}] | [{"year":2021,"month":1,"day":4},{"year":2021,"month":1,"day":4}] | ["rejected"] |
