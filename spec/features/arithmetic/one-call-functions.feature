@arithmetic @delta @undecided
Feature: Calculate, read and format intervals with one-call functions
  The text profile takes date and interval text and gives text back.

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

  @CALL-READ-TEXT
  Scenario Outline: The text profile reads interval text for <case>
    When the text profile reads interval text "<text>"
    Then the function value is "<value>"

    Examples:
      | case              | text           | value          |
      | CALL-CUR-DAYS     | 2 days         | 0:0:0:2:0:0:0  |
      | CALL-CUR-COMPACT  | 1:2:3:4:5:6:7  | 1:2:3:4:5:6:7  |
      | CALL-CUR-BUSINESS | 1 business day | 0:0:0:1:0:0:0  |
      | CALL-CUR-HOURS    | 25 hours       | 0:0:0:0:25:0:0 |
      | CALL-CUR-FRACTION | 1.5 hours      | 0:0:0:0:1:30:0 |
      | CALL-CUR-UNKNOWN  | junk           |                |
      | CALL-CUR-TRAILING | 2 days junk    |                |
      | CALL-CUR-EMPTY    |                |                |

  @CALL-READ-TEXT-TYPE
  Scenario Outline: The text profile converts what it reads for <case>
    When the text profile reads interval text "40 days 30 hours" converted to "<kind>"
    Then the function value is "<value>"

    Examples:
      | case                | kind   | value           |
      | CALL-CUR-TO-EXACT   | exact  | 0:0:0:0:990:0:0 |
      | CALL-CUR-TO-SEMI    | semi   | 0:0:5:6:6:0:0   |
      | CALL-CUR-TO-APPROX  | approx | 0:0:5:6:6:0:0   |
      | CALL-CUR-TO-UPPER   | Approx | 0:0:5:6:6:0:0   |
      | CALL-CUR-TO-NOTHING |        | 0:0:5:6:6:0:0   |
      | CALL-CUR-TO-UNKNOWN | bogus  |                 |

  @CALL-READ-WORDS
  Scenario Outline: Reading a word list leaves the words it could not use for <case>
    When the text profile reads interval text "2 weeks ago please" given as a word list
    Then the function value is "<value>"
    And the unused words are "please"

    Examples:
      | case               | value          |
      | CALL-CUR-WORD-LIST | 0:0:-2:0:0:0:0 |

  @CALL-READ-HELD
  Scenario Outline: Reading held text for <case>
    When the text profile reads interval text "1 day" given as held text
    Then the function value is "<value>"

    Examples:
      | case          | value         |
      | CALL-CUR-HELD | 0:0:0:1:0:0:0 |

  @CALL-CALC-TEXT-MODES
  Scenario Outline: The text profile selects a calculation mode for <case>
    When the text profile calculates "02/28/2040 10:20:30" and "03/01/2040 10:20:30" using "<mode>"
    Then the function value is "<value>"

    Examples:
      | case               | mode     | value          |
      | CALL-MODE-DEFAULT  | omitted  | 0:0:0:0:48:0:0 |
      | CALL-MODE-ZERO     | 0        | 0:0:0:0:48:0:0 |
      | CALL-MODE-ONE      | 1        | 0:1:-3:6:0:0:0 |
      | CALL-MODE-TWO      | 2        | 0:1:-3:4:0:0:0 |
      | CALL-MODE-THREE    | 3        | 0:0:0:2:0:0:0  |
      | CALL-MODE-EXACT    | exact    | 0:0:0:0:48:0:0 |
      | CALL-MODE-SEMI     | semi     | 0:0:0:2:0:0:0  |
      | CALL-MODE-APPROX   | approx   | 0:1:-3:6:0:0:0 |
      | CALL-MODE-BUSINESS | business | 0:0:0:2:0:0:0  |
      | CALL-MODE-BSEMI    | bsemi    | 0:0:0:2:0:0:0  |
      | CALL-MODE-BAPPROX  | bapprox  | 0:1:-3:4:0:0:0 |
      | CALL-MODE-NINE     | 9        |                |
      | CALL-MODE-UNKNOWN  | odd      |                |
      | CALL-MODE-EXTRA    | 0,7      |                |

  @CALL-CALC-PAIRINGS
  Scenario Outline: The text profile pairs dates and intervals for <case>
    When the text profile calculates "<left>" and "<right>"
    Then the function value is "<value>"

    Examples:
      | case                | left                | right               | value               |
      | CALL-CUR-DATE-DELTA | 02/28/2040 10:20:30 | 2 days              | 2040-03-01 10:20:30 |
      | CALL-CUR-DELTA-DATE | 2 days              | 02/28/2040 10:20:30 | 2040-03-01 10:20:30 |
      | CALL-CUR-DELTAS     | 2 days              | 3 hours             | 0:0:0:2:3:0:0       |

  @CALL-CALC-INTERVAL-MODES
  Scenario Outline: A numeric mode must agree with the mode of an interval for <case>
    When the text profile calculates "<left>" and "<right>" using "<mode>"
    Then the function value is "<value>"

    Examples:
      | case                 | left                | right               | mode | value               |
      | CALL-IM-DATE-STD-0   | 02/28/2040 10:20:30 | 2 days              | 0    | 2040-03-01 10:20:30 |
      | CALL-IM-DATE-STD-1   | 02/28/2040 10:20:30 | 2 days              | 1    | 2040-03-01 10:20:30 |
      | CALL-IM-DATE-STD-2   | 02/28/2040 10:20:30 | 2 days              | 2    |                     |
      | CALL-IM-DATE-STD-3   | 02/28/2040 10:20:30 | 2 days              | 3    |                     |
      | CALL-IM-BUS-DATE-0   | 2 business days     | 02/28/2040 10:20:30 | 0    |                     |
      | CALL-IM-BUS-DATE-2   | 2 business days     | 02/28/2040 10:20:30 | 2    | 2040-03-01 10:20:30 |
      | CALL-IM-BUS-DATE-3   | 2 business days     | 02/28/2040 10:20:30 | 3    | 2040-03-01 10:20:30 |
      | CALL-IM-DELTAS-0     | 2 days              | 3 hours             | 0    | 0:0:0:2:3:0:0       |
      | CALL-IM-DELTAS-2     | 2 days              | 3 hours             | 2    |                     |
      | CALL-IM-BUS-DELTAS-0 | 2 business days     | 3 business hours    | 0    |                     |
      | CALL-IM-BUS-DELTAS-2 | 2 business days     | 3 business hours    | 2    | 0:0:0:2:3:0:0       |

  @CALL-CALC-STATUS
  Scenario Outline: The text profile reports which operand it could not use for <case>
    When the text profile calculates "<left>" and "<right>" using "<args>" and reports a status
    Then the function value is ""
    And the reported status is "<status>"

    Examples:
      | case               | left                | right               | args    | status |
      | CALL-STATUS-FIRST  | junk                | 03/01/2040 10:20:30 | omitted | 1      |
      | CALL-STATUS-SECOND | 02/28/2040 10:20:30 | junk                | omitted | 2      |
      | CALL-STATUS-MODE   | 02/28/2040 10:20:30 | 03/01/2040 10:20:30 | odd     | 3      |
      | CALL-STATUS-EXTRA  | 02/28/2040 10:20:30 | 03/01/2040 10:20:30 | 0,7     | 3      |

  @CALL-FORMAT-RANGES
  Scenario Outline: The text profile formats old-style range patterns for <case>
    When the text profile formats interval "1:2:3:4:5:6:7" using "<kind>,0" with patterns:
      | pattern               |
      | <patterns>            |
    Then the rendered texts are:
      | text     |
      | <result> |

    Examples:
      | case              | kind   | patterns                    | result                            |
      | CALL-FMT-EXACT-D  | exact  | %yd %Md %wd %dd %hd %md %sd | 1 2 4 4 5 6 7                     |
      | CALL-FMT-SEMI-D   | semi   | %yd %Md %wd %dd %hd %md %sd | 1 2 4 4 5 6 7                     |
      | CALL-FMT-APPROX-D | approx | %yd %Md %wd %dd %hd %md %sd | 1 3 4 4 5 6 7                     |
      | CALL-FMT-EXACT-H  | exact  | %yh %Mh %wh %dh %hh %mh %sh | 1 14 3 25 5 306 18367             |
      | CALL-FMT-SEMI-H   | semi   | %yh %Mh %wh %dh %hh %mh %sh | 1 14 3 25 605 36306 2178367       |
      | CALL-FMT-APPROX-H | approx | %yh %Mh %wh %dh %hh %mh %sh | 1 14 64 451 10832 649913 38994811 |
      | CALL-FMT-EXACT-T  | exact  | %yt %Mt %wt %dt %ht %mt %st | 1 14 4 25 5 306 18367             |
      | CALL-FMT-SEMI-T   | semi   | %yt %Mt %wt %dt %ht %mt %st | 1 14 4 25 605 36306 2178367       |
      | CALL-FMT-APPROX-T | approx | %yt %Mt %wt %dt %ht %mt %st | 1 15 64 451 10832 649914 38994811 |
      | CALL-FMT-LITERALS | exact  | %yMw x %% %q %5 end%        | 0.224162713813425 x % %q %5 end%  |

  @CALL-FORMAT-BUSINESS
  Scenario: The text profile formats a business interval with range patterns
    When the text profile formats interval "3 business weeks 2 days 5 hours" using "exact,1" with patterns:
      | pattern     |
      | %wd %dd %hd |
      | %wh %dh %hh |
      | %wt %dt %ht |
    Then the rendered texts are:
      | text          |
      | 3.0 2.6 5.0   |
      | 3.0 2.0 21.0  |
      | 3.0 2.6 21.0  |

  @CALL-FORMAT-ARGUMENTS
  Scenario Outline: Optional type and precision arguments for <case>
    When the text profile formats interval "1:2:3:4:5:6:7" using "<args>" with patterns:
      | pattern   |
      | <first>   |
      | <second>  |
    Then the joined text is "<joined>"

    Examples:
      | case                 | args | first | second | joined |
      | CALL-FMT-PLACES-ONLY | 2    | %yv   | %hd    | 1 5.10 |
      | CALL-FMT-NULL-TYPE   | null | %yv   | %dh    | 1 25   |

  @CALL-FORMAT-SWALLOWED
  Scenario: A type word without precision takes the first pattern as precision
    When the text profile formats interval "1:2:3:4:5:6:7" using "exact" with patterns:
      | pattern |
      | %hd     |
    Then there are no rendered texts

  @CALL-FORMAT-BARE
  Scenario: A pattern needs no type or precision
    When the text profile formats interval "1:2:3:4:5:6:7" using "omitted" with patterns:
      | pattern |
      | %hd     |
    Then the joined text is "5"

  @CALL-FORMAT-BAD
  Scenario: Formatting text that is no interval gives nothing
    When the text profile formats interval "junk" using "exact,0" with patterns:
      | pattern |
      | %yv     |
    Then there are no rendered texts

  @CALL-TEXT-STATUS
  Scenario Outline: The text profile reports why it cannot calculate for <case>
    When the text profile calculates "<first>" and "<second>" using "<args>" and reports a status
    Then the reported status is "<status>"
    And the function value is ""

    Examples:
      | case                                    | first          | second          | args | status |
      | unreadable first                        | junk           | 1 day           |      | 1      |
      | unreadable second date                  | 2040-01-01     | junk            |      | 2      |
      | unreadable second interval              | 1 day          | junk            |      | 2      |
      | estimated second                        | 2040-01-01     | estimated 1 day | 2    | 2      |
      | subtract mode on a plain interval       | 2040-01-01     | 1 day           | 2    | 3      |
      | business mode on a plain interval       | 2040-01-01     | 1 day           | 3    | 3      |
      | extra argument                          | 2040-01-01     | 1 day           | 1,x  | 3      |
      | exact mode on a business interval       | 2040-01-01     | 1 business day  | 0    | 3      |
      | approximate mode on a business interval | 2040-01-01     | 1 business day  | 1    | 3      |
      | business mode on two plain intervals    | 1 day          | 1 day           | 2    | 3      |
      | exact mode on a business first interval | 1 business day | 1 business day  | 0    | 3      |
      | business first with plain second        | 1 business day | 1 day           | 2    | 3      |
      | approximate mode with a business second | 1 day          | 1 business day  | 1    | 3      |
