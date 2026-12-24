@recurrence @undecided
Feature: Recurrences with one-call functions

  Background:
    Given the configuration:
      | setting       | value               |
      | language      | English             |
      | zone          | Etc/UTC             |
      | now           | 2040-02-28 10:20:30 |
      | date order    | month-day           |
      | omitted time  | midnight            |
      | first weekday | Monday              |
      | work week     | Monday-Friday       |
      | work hours    | 09:00-17:00         |
      | all-day work  | no                  |

  Scenario Outline: Text recurrence requests keep their endpoint rule for <case>
    When the text recurrence function lists "0:0:0:1:0:0:0 ; 2040-04-13 12:34:56 ; 2040-04-13 12:34:56 ; 2040-04-15 12:34:56"
    Then the events are "<events>"

    Examples:
      | case                     | events                                                        |
      | RECUR-FUNC-TEXT-ENDPOINT | 2040-04-13 12:34:56, 2040-04-14 12:34:56, 2040-04-15 12:34:56 |

  Scenario Outline: Text description mode preserves the normalized recurrence text for <case>
    When the text recurrence function describes "0:0:0:1:0:0:0"
    Then the description is "0:0:0:1:0:0:0****"

    Examples:
      | case                        |
      | RECUR-FUNC-TEXT-DESCRIPTION |

  @RECUR-FUNC-TEXT-BOUNDED
  Scenario: The text function describes and lists a bounded recurrence
    When the text recurrence function describes "0:0:0:1:0:0:0 ; 2040-04-13 12:34:56 ; 2040-04-13 00:00:00 ; 2040-04-15 23:59:59"
    Then the description is "0:0:0:1:0:0:0**2040041312:34:56*2040041300:00:00*2040041523:59:59"
    When the text recurrence function lists "0:0:0:1:0:0:0 ; 2040-04-13 12:34:56 ; 2040-04-13 00:00:00 ; 2040-04-15 23:59:59"
    Then the events are "2040-04-13 12:34:56, 2040-04-14 12:34:56, 2040-04-15 12:34:56"

  @RECUR-FUNC-TEXT-WRITTEN
  Scenario: The text function lists written weekdays
    When the text recurrence function lists "every Tuesday in June 2040"
    Then the events are "2040-06-05 00:00:00, 2040-06-12 00:00:00, 2040-06-19 00:00:00, 2040-06-26 00:00:00"

  @RECUR-FUNC-TEXT-INVALID
  Scenario Outline: The text function returns no description for <case>
    When the text recurrence function describes "<text>"
    Then the description is ""
    When the text recurrence function lists "<text>"
    Then the function returns one empty item

    Examples:
      | case | text |
      | junk | junk |

  @RECUR-FUNC-TEXT-BAD-ANCHOR
  Scenario: The text function returns one empty item for an unreadable anchor
    When the text recurrence function lists "0:0:0:1:0:0:0 ; junk ; 2040-04-13 00:00:00 ; 2040-04-15 23:59:59"
    Then the function returns one empty item

  Scenario Outline: A yearly function call for <case>
    When the text recurrence function describes "every Tuesday in June 2040"
    Then the description is "<text>"

    Examples:
      | case                 | text                                                      |
      | current written text | 1*6:1,2,3,4,5:2:0:0:0***2040010100:00:00*2040123123:59:59 |

  Scenario Outline: A serialized recurrence with modifiers lists differently for <case>
    When the text recurrence function lists "0:0:0:1:0:0:0*FD1*2040-04-13 12:34:56*2040-04-13 00:00:00*2040-04-15 23:59:59"
    Then the events are "<events>"

    Examples:
      | case    | events                                                        |
      | current | 2040-04-13 12:34:56, 2040-04-14 12:34:56, 2040-04-15 12:34:56 |

  Scenario Outline: A monthly function call honours its limits for <case>
    When the text recurrence function lists "0:1*0:31:0:0:0 ; 2040-04-13 12:34:56 ; 2040-01-01 00:00:00 ; 2040-05-31 00:00:00"
    Then the events are "<events>"

    Examples:
      | case    | events                                                        |
      | current | 2040-01-31 00:00:00, 2040-03-31 00:00:00, 2040-05-31 00:00:00 |

  @RECUR-FUNC-TEXT-FLAGS
  Scenario Outline: The text recurrence function accepts a modifier argument <case>
    When the text recurrence function describes "0:0:0:1:0:0:0 ; 2040-04-13 12:34:56 ; 2040-04-13 00:00:00 ; 2040-04-15 23:59:59 ; <flags>"
    Then the description is "<text>"
    When the text recurrence function lists "0:0:0:1:0:0:0 ; 2040-04-13 12:34:56 ; 2040-04-13 00:00:00 ; 2040-04-15 23:59:59 ; <flags>"
    Then the events are "<events>"

    Examples:
      | case     | flags | text                                                                 | events                                                        |
      | empty    |       | 0:0:0:1:0:0:0**2040041312:34:56*2040041300:00:00*2040041523:59:59    | 2040-04-13 12:34:56, 2040-04-14 12:34:56, 2040-04-15 12:34:56 |
      | zero     | 0     | 0:0:0:1:0:0:0**2040041312:34:56*2040041300:00:00*2040041523:59:59    | 2040-04-13 12:34:56, 2040-04-14 12:34:56, 2040-04-15 12:34:56 |
      | modifier | fd1   | 0:0:0:1:0:0:0*fd1*2040041312:34:56*2040041300:00:00*2040041523:59:59 | 2040-04-13 12:34:56, 2040-04-14 12:34:56, 2040-04-15 12:34:56 |
