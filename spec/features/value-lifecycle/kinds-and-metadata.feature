@value-lifecycle
Feature: Kind checks, context services and original text of typed values

  Scenario: VAL-024 A date value answers the three kind checks
    Given I construct a date "v" from "2040-02-29 16:05:09"
    Then reading the kind predicates of "v" gives [1, 0, 0]
    And reading the context services of "v" gives {"calendar": 1, "zones": 1}

  Scenario: VAL-024 A duration value answers the three kind checks
    Given I construct a duration "v" from "0:0:0:1:2:3:4"
    Then reading the kind predicates of "v" gives [0, 1, 0]
    And reading the context services of "v" gives {"calendar": 1, "zones": 1}

  Scenario: VAL-024 A recurrence value answers the three kind checks
    Given I construct a recurrence "v" from "0:0:1:0:0:0:0"
    Then reading the kind predicates of "v" gives [0, 0, 1]
    And reading the context services of "v" gives {"calendar": 1, "zones": 1}

  Scenario: VAL-022 The original input text is kept
    Given I construct a date "d" from "February 29, 2040"
    Then reading the original input of "d" gives "February 29, 2040"

  Scenario: VAL-026 A configuration read can return several values or every known name
    Given I construct a date "d" from "2040-02-29 16:05:09"
    And "d" sets numeric date order to "US"
    Then reading configuration names ["numericdateorder", "serializedform"] from "d" gives ["US", 0]
    And the configuration names known to "d" include ["numericdateorder", "language", "serializedform", "fixedclock"]
