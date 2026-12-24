@configuration @value-lifecycle
Feature: Typed values expose their configuration and error state

  Background:
    Given each case starts in a fresh process and temporary working directory
    And no user, system, or prior-case configuration is inherited
    And the process timezone is UTC with the C UTF-8 locale
    And weekday numbers 1 through 7 mean Monday through Sunday
    And US numeric date order means month, day, then year
    And workweek endpoints 1 and 5 mean Monday through Friday
    And workday endpoints 09:00 and 17:00 bound the workday
    And value FirstWeekday 1 starts each week on Monday
    And value WeekOneRule jan4 means week one contains January 4
    And value OmittedTime midnight supplies 00:00:00 when a date omits its time
    And value ClearHolidays 1 and ClearEvents 1 start those collections empty
    And the selected profile has these ordered settings:
      | profile | setting | typed value |
      | value | RestoreDefaults | text "1" |
      | value | FixedClock | text "2040-02-28-10:20:30,Etc/UTC" |
      | value | Language | text "English" |
      | value | Encoding | text "ASCII" |
      | value | NumericDateOrder | text "US" |
      | value | SerializedForm | text "0" |
      | value | FirstWeekday | text "1" |
      | value | WeekOneRule | text "jan4" |
      | value | OmittedTime | text "midnight" |
      | value | BusinessWeekStart | text "1" |
      | value | BusinessWeekEnd | text "5" |
      | value | BusinessDayStart | text "09:00" |
      | value | BusinessDayEnd | text "17:00" |
      | value | BusinessDayAllHours | text "0" |
      | value | ClearHolidays | text "1" |
      | value | ClearEvents | text "1" |

  Scenario Outline: Use one typed value
    Given I select profile value
    When I perform typed request <request>
    Then its typed result is <result>

    Examples:
      | case | request | result |
      | CFG-READ-ARITIES | {"operation":"read ordered configuration collection","preload":[{"name":"NumericDateOrder","value":{"type":"text","value":"US"}}],"names":["numericdateorder","NumericDateOrder","no-such-key"]} | {"ordered_values":[{"type":"text","value":""}],"error":{"type":"text","value":""}} |
      | CFG-ERROR-CLEAR | {"operation":"parse then clear error","input":{"type":"text","value":"not a valid date phrase"},"clear_request":{"type":"number","value":1}} | {"initial_error":{"type":"text","value":""},"status":{"type":"number","value":1},"parse_error":{"type":"text","value":"present"},"clear_result":{"type":"absent"},"final_error":{"type":"text","value":""}} |
      | CFG-VALUE-KINDS | {"operation":"read value kinds","value_kinds":["date","duration","recurrence"],"predicate_order":["is date value","is duration value","is recurrence value"]} | {"date":{"is_date_value":true,"is_duration_value":false,"is_recurrence_value":false},"duration":{"is_date_value":false,"is_duration_value":true,"is_recurrence_value":false},"recurrence":{"is_date_value":false,"is_duration_value":false,"is_recurrence_value":true}} |
      | CFG-CONTEXT-DERIVE | {"operation":"derive configuration context","initial_text":{"type":"omitted"},"numeric_date_order":{"type":"text","value":"non-US"}} | {"source_numeric_date_order":{"type":"text","value":"US"},"derived_numeric_date_order":{"type":"text","value":"non-US"},"derived_kind":"date value"} |
      | CFG-CONTEXT-SERVICES | {"operation":"read calendar context service availability","value_kinds":["date","duration"]} | {"date_value":{"calendar_context_service_available":true},"duration_value":{"calendar_context_service_available":true}} |
