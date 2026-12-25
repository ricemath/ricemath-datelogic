@configuration
Feature: Every configuration setting on one reused context
  Each scenario starts a fresh context, applies the named settings in order and states what they change.

  Background:
    Given a configuration context with the fixed time 2040-02-28 10:20:30 UTC

  Scenario: The full list of setting names
    Then the list of setting names is ["businessdayallhours","businessdayend","businessdaystart","businessweekend","businessweekstart","clearevents","clearholidays","firstweekday","fixedclock","januaryfirstrule","language","monthyearorder","nearestpreferslater","numericdateorder","omittedtime","periodtimeseparator","posixdirectives","repeatrange","repeatsearchlimit","restoredefaults","runningclock","serializedform","shortyearrule","tz","weekonerule"]

  Scenario: Several settings are read at once and names ignore letter case
    Then reading settings ["FIRSTWEEKDAY","WeekOneRule","NumericDateOrder"] gives [1,"jan4","US"]

  Scenario Outline: A setting that was not changed reads its default
    Then setting "<name>" reads "<value>"

    Examples:
      | name                | value    |
      | OmittedTime         | midnight |
      | NumericDateOrder    | US       |
      | FirstWeekday        | 1        |
      | WeekOneRule         | jan4     |
      | BusinessWeekStart   | 1        |
      | BusinessWeekEnd     | 5        |
      | BusinessDayAllHours | 0        |
      | BusinessDayStart    | 08:00:00 |
      | BusinessDayEnd      | 17:00:00 |
      | ShortYearRule       | 89       |
      | SerializedForm      | 0        |
      | NearestPrefersLater | 1        |
      | RepeatRange         | none     |
      | RepeatSearchLimit   | 100      |
      | PeriodTimeSeparator | 0        |
      | MonthYearOrder      |          |
      | PosixDirectives     | 0        |

  Scenario: An unknown setting is reported and nothing else changes
    When I set "NoSuchSetting" to "1"
    Then the setting is rejected as "unknown-setting"
    And setting "NumericDateOrder" reads "US"

  Scenario: The placeholder setting is accepted
    When I set "ignore" to "anything"
    Then the setting is accepted

  @undecided
  Scenario Outline: Numeric date order is month first only for the exact value US
    When I set "NumericDateOrder" to "<value>"
    Then the setting is accepted
    And setting "NumericDateOrder" reads "<value>"
    And parsing "04/05/2040" gives "<parsed>"

    Examples:
      | value    | parsed              |
      | US       | 2040-04-05 00:00:00 |
      | non-US   | 2040-05-04 00:00:00 |
      | us       | 2040-05-04 00:00:00 |
      | nonsense | 2040-05-04 00:00:00 |
      |          | 2040-05-04 00:00:00 |

  Scenario: A setting changed twice keeps the latest value
    When I set "NumericDateOrder" to "non-US"
    And I set "NumericDateOrder" to "US"
    Then parsing "04/05/2040" gives "2040-04-05 00:00:00"

  Scenario: Resetting to defaults undoes earlier changes
    When I set "NumericDateOrder" to "non-US"
    And I set "FirstWeekday" to "7"
    And I set "RestoreDefaults" to "1"
    Then the setting is accepted
    And reading settings ["NumericDateOrder","FirstWeekday","Language"] gives ["US",1,"english"]
    And formatting "now" with "%Y-%m-%d %H:%M:%S" gives "2040-02-28 10:20:30"

  Scenario Outline: Selecting the text encoding
    When I set "Encoding" to "<value>"
    Then the setting is accepted

    Examples:
      | value       |
      |             |
      | UTF-8       |
      | iso-8859-1  |
      | UTF-8,UTF-8 |
      | UTF-8,      |
      | ,UTF-8      |
      | ,           |

  Scenario Outline: An unknown encoding on either side is rejected
    When I set "Encoding" to "iso-8859-1"
    And I set "Encoding" to "<value>"
    Then the setting is rejected as "invalid-setting"
    And setting "Encoding" reads "iso-8859-1"

    Examples:
      | value       |
      | bogus       |
      | bogus,UTF-8 |
      | UTF-8,bogus |

  Scenario: An unknown language leaves the current one active
    When I set "Language" to "klingon"
    Then the setting is rejected as "invalid-language"
    And setting "Language" reads "English"
    And parsing "3 March 2040" gives "2040-03-03 00:00:00"

  Scenario: Switching language and back
    When I set "Language" to "FR"
    Then setting "Language" reads "FR"
    And parsing "3 mars 2040" gives "2040-03-03 00:00:00"
    When I set "language" to "english"
    Then parsing "3 mars 2040" is rejected
    And parsing "3 March 2040" gives "2040-03-03 00:00:00"

  Scenario Outline: The first day of the week accepts 1 through 7
    When I set "FirstWeekday" to "<value>"
    Then the setting is accepted
    And setting "FirstWeekday" reads "<value>"

    Examples:
      | value |
      | 1     |
      | 2     |
      | 3     |
      | 4     |
      | 5     |
      | 6     |
      | 7     |

  Scenario Outline: A first day outside 1 through 7 is rejected
    When I set "FirstWeekday" to "<value>"
    Then the setting is rejected as "invalid-setting"
    And setting "FirstWeekday" reads "1"

    Examples:
      | value |
      | 0     |
      | 8     |
      | x     |

  Scenario Outline: The week-one rule accepts every supported form
    When I set "WeekOneRule" to "<value>"
    Then the setting is accepted
    And setting "WeekOneRule" reads "<value>"

    Examples:
      | value        |
      | jan1         |
      | JAN7         |
      | dow1         |
      | DOW4         |
      | dow7         |
      | firstweekday |
      | FirstWeekday |

  Scenario Outline: An unsupported week-one rule is rejected
    When I set "WeekOneRule" to "<value>"
    Then the setting is rejected as "invalid-setting"
    And setting "WeekOneRule" reads "jan4"

    Examples:
      | value |
      | jan   |
      | jan0  |
      | jan8  |
      | dow0  |
      | dow8  |
      | first |

  @undecided
  Scenario Outline: The deprecated January-first flag chooses a week-one rule
    When I set "JanuaryFirstRule" to "<value>"
    Then the setting is rejected as "deprecated-setting"
    And setting "WeekOneRule" reads "<rule>"
    And setting "JanuaryFirstRule" reads ""

    Examples:
      | value | rule |
      | 0     | jan4 |
      | 1     | jan1 |

  Scenario Outline: The stored value layout follows the SerializedForm setting
    When I set "SerializedForm" to "<value>"
    Then the stored value of "2040-04-05 06:07:08" is "<stored>"

    Examples:
      | value | stored              |
      | 0     | 2040040506:07:08    |
      | 1     | 20400405060708      |
      | 2     | 2040-04-05-06:07:08 |

  @undecided
  Scenario Outline: An unrecognised SerializedForm value is rejected and the old value stays
    When I set "SerializedForm" to "<value>"
    Then the setting is rejected as "invalid-value"
    And the stored value of "2040-04-05 06:07:08" is "2040040506:07:08"

    Examples:
      | value |
      | x     |
      |       |

  Scenario Outline: Work week limits accept integers in range
    When I set "BusinessWeekEnd" to "<end>"
    And I set "BusinessWeekStart" to "<begin>"
    Then the setting is accepted
    And setting "BusinessWeekStart" reads "<begin>"
    And setting "BusinessWeekEnd" reads "<end>"

    Examples:
      | begin | end |
      | 1     | 7   |
      | 6     | 7   |
      | +2    | 6   |

  Scenario Outline: A work week limit outside 1 through 7 is rejected
    When I set "<name>" to "<value>"
    Then the setting is rejected as "invalid-setting"
    And reading settings ["BusinessWeekStart","BusinessWeekEnd"] gives [1,5]

    Examples:
      | name              | value |
      | BusinessWeekStart | 0     |
      | BusinessWeekStart | 8     |
      | BusinessWeekStart | 1.5   |
      | BusinessWeekStart | x     |
      | BusinessWeekStart | 5     |
      | BusinessWeekEnd   | 0     |
      | BusinessWeekEnd   | 8     |
      | BusinessWeekEnd   | 1     |
      | BusinessWeekEnd   | x     |

  Scenario: The work week decides which days are business days
    When I set "BusinessWeekEnd" to "7"
    And I set "BusinessWeekStart" to "6"
    Then "2040-03-03" is a business day
    And "2040-03-02" is not a business day

  Scenario Outline: Work day limits accept several time forms
    When I set "BusinessDayStart" to "<begin>"
    And I set "BusinessDayEnd" to "<end>"
    Then the setting is accepted
    And reading settings ["BusinessDayStart","BusinessDayEnd"] gives ["<read begin>","<read end>"]

    Examples:
      | begin    | end    | read begin | read end |
      | 8        | 173000 | 08:00:00   | 17:30:00 |
      | 09:30    | 1630   | 09:30:00   | 16:30:00 |
      | 07:15:30 | 18     | 07:15:30   | 18:00:00 |

  Scenario Outline: An unusable work day limit is rejected
    When I set "<name>" to "<value>"
    Then the setting is rejected as "invalid-setting"
    And reading settings ["BusinessDayStart","BusinessDayEnd"] gives ["08:00:00","17:00:00"]

    Examples:
      | name             | value |
      | BusinessDayStart | 25:00 |
      | BusinessDayStart | noon  |
      | BusinessDayEnd   | 7:00  |
      | BusinessDayEnd   | later |

  Scenario: Work day limits decide the business hours
    When I set "BusinessDayStart" to "09:30"
    And I set "BusinessDayEnd" to "1630"
    Then "2040-03-01 12:00:00" is inside business hours
    And "2040-03-01 09:00:00" is not inside business hours
    And "2040-03-01 16:45:00" is not inside business hours

  @undecided
  Scenario: Turning the 24-hour work day off keeps the widened limits
    When I set "BusinessDayAllHours" to "1"
    Then reading settings ["BusinessDayAllHours","BusinessDayStart","BusinessDayEnd"] gives ["1","00:00:00","24:00:00"]
    When I set "BusinessDayAllHours" to "0"
    Then reading settings ["BusinessDayAllHours","BusinessDayStart","BusinessDayEnd"] gives ["0","00:00:00","24:00:00"]
    When I set "BusinessDayStart" to "10:00"
    Then reading settings ["BusinessDayAllHours","BusinessDayStart","BusinessDayEnd"] gives [0,"10:00:00","24:00:00"]

  Scenario Outline: Two-digit years follow the ShortYearRule setting
    When I set "ShortYearRule" to "<value>"
    Then the setting is accepted
    And parsing "1/1/39" gives "<y39>-01-01 00:00:00"
    And parsing "1/1/41" gives "<y41>-01-01 00:00:00"
    And parsing "1/1/90" gives "<y90>-01-01 00:00:00"

    Examples:
      | value | y39  | y41  | y90  |
      | 0     | 2139 | 2041 | 2090 |
      | 50    | 2039 | 2041 | 1990 |
      | 89    | 2039 | 2041 | 1990 |
      | 99    | 2039 | 1941 | 1990 |
      | c     | 2039 | 2041 | 2090 |
      | C     | 2039 | 2041 | 2090 |
      | c19   | 1939 | 1941 | 1990 |
      | C20   | 2039 | 2041 | 2090 |
      | c1950 | 2039 | 2041 | 1990 |

  Scenario Outline: A malformed ShortYearRule value is rejected
    When I set "ShortYearRule" to "<value>"
    Then the setting is rejected as "invalid-setting"
    And setting "ShortYearRule" reads "89"

    Examples:
      | value |
      | x     |
      | -1    |
      | c1    |
      | c123  |

  Scenario Outline: A month and year are completed according to MonthYearOrder
    When I set "MonthYearOrder" to "<value>"
    Then the setting is accepted
    And parsing "Jun 2040" gives "<parsed>"

    Examples:
      | value | parsed              |
      |       | 2040-06-20 00:00:00 |
      | first | 2040-06-01 00:00:00 |
      | last  | 2040-06-30 23:59:59 |
      | LAST  | 2040-06-30 23:59:59 |

  Scenario: The month-slash-year form needs MonthYearOrder
    Then parsing "June/2040" is rejected
    When I set "MonthYearOrder" to "first"
    Then parsing "June/2040" gives "2040-06-01 00:00:00"

  Scenario: An unsupported MonthYearOrder value is rejected
    When I set "MonthYearOrder" to "middle"
    Then the setting is rejected as "invalid-setting"
    And setting "MonthYearOrder" reads ""

  Scenario Outline: The default time fills a date written without a clock
    When I set "OmittedTime" to "<value>"
    Then the setting is accepted
    And parsing "May 7 2040" gives "2040-05-07 <time>"
    And parsing "tomorrow" gives "2040-02-29 <time>"
    And parsing "2040-05-06" gives "2040-05-06 00:00:00"

    Examples:
      | value    | time     |
      | curr     | 10:20:30 |
      | CURR     | 10:20:30 |
      | midnight | 00:00:00 |

  Scenario: An unsupported default time is rejected
    When I set "OmittedTime" to "noon"
    Then the setting is rejected as "invalid-setting"
    And setting "OmittedTime" reads "midnight"

  Scenario: A period is a time separator only when enabled
    Then parsing "2040-05-06 13.14.15" is rejected
    When I set "PeriodTimeSeparator" to "1"
    Then parsing "2040-05-06 13.14.15" gives "2040-05-06 13:14:15"
    And parsing "2040-05-06 13:14:15" gives "2040-05-06 13:14:15"

  Scenario Outline: The formatting directive family follows PosixDirectives
    When I set "PosixDirectives" to "<value>"
    Then formatting "2040-01-01 00:00:00" with "%g/%y/%C/%U/%W/%l/%P" gives "<text>"

    Examples:
      | value | text                                                                                              |
      | 0     | Sun, 01 Jan 2040 00:00:00 UTC/40/Sun Jan  1 00:00:00 UTC 2040/01/52/Jan  1 00:00/2040010100:00:00 |
      | 1     | 39/40/20/01/00/12/am                                                                              |

  Scenario Outline: Choosing which neighbour wins when both are equally near
    When I set "BusinessWeekEnd" to "4"
    And I set "NearestPrefersLater" to "<value>"
    Then the business day nearest to "2040-03-03 12:00:00" is "<nearest>"

    Examples:
      | value | nearest             |
      | 1     | 2040-03-05 12:00:00 |
      | 0     | 2040-03-01 12:00:00 |

  Scenario Outline: The recurrence range supplies missing limits
    When I set "RepeatRange" to "<value>"
    Then the setting is accepted
    And the recurrence "0:0:0:1*0:0:0" from "" to "" lists <dates>

    Examples:
      | value | dates |
      | day | ["2040-02-28 00:00:00"] |
      | week | ["2040-02-27 00:00:00","2040-02-28 00:00:00","2040-02-29 00:00:00","2040-03-01 00:00:00","2040-03-02 00:00:00","2040-03-03 00:00:00","2040-03-04 00:00:00"] |
      | none | [] |

  @undecided
  Scenario: A capitalised recurrence range is accepted but supplies no limits
    When I set "RepeatRange" to "WEEK"
    Then the setting is accepted
    And the recurrence "0:0:0:1*0:0:0" from "" to "" lists []

  Scenario: An unsupported recurrence range is rejected
    When I set "RepeatRange" to "decade"
    Then the setting is rejected as "invalid-setting"
    And setting "RepeatRange" reads "none"

  Scenario: The recurrence attempt limit is stored
    When I set "RepeatSearchLimit" to "3"
    Then the setting is accepted
    And setting "RepeatSearchLimit" reads "3"

  Scenario Outline: Fixing the current moment
    When I set "FixedClock" to "<value>"
    Then the setting is accepted
    And reading settings ["FixedClock","RunningClock"] gives [1,0]
    And formatting "now" with "%Y-%m-%d %H:%M:%S %Z %z" gives "<now>"

    Examples:
      | value                                        | now                           |
      | 2041-06-15-08:09:10                          | 2041-06-15 08:09:10 UTC +0000 |
      | 2041061508:09:10                             | 2041-06-15 08:09:10 UTC +0000 |
      | 2041-06-15-08:09:10,America/New_York         | 2041-06-15 08:09:10 EDT -0400 |
      | 2041061508:09:10,std,Europe/London           | 2041-06-15 08:09:10 BST +0100 |
      | 2041-06-15-08:09:10,dst,America/New_York     | 2041-06-15 08:09:10 EDT -0400 |
      | 2041-06-15-08:09:10,dstonly,America/New_York | 2041-06-15 08:09:10 EDT -0400 |

  Scenario: Returning to the system clock is accepted
    When I set "FixedClock" to "now"
    Then the setting is accepted

  Scenario Outline: An impossible fixed moment is rejected and the old one stays
    When I set "FixedClock" to "<value>"
    Then the setting is rejected as "<kind>"
    And formatting "now" with "%Y-%m-%d %H:%M:%S %Z" gives "2040-02-28 10:20:30 UTC"

    Examples:
      | value                                        | kind            |
      | garbage                                      | invalid-setting |
      | 2041-06-15-08:09:10,Nowhere/Land             | invalid-zone    |
      | 2041-03-10-02:30:00,America/New_York         | invalid-zone    |
      | 2041-06-15-08:09:10,stdonly,America/New_York | invalid-zone    |

  Scenario Outline: Setting a running clock in a chosen zone
    When I set "RunningClock" to "<value>"
    Then the setting is accepted
    And reading settings ["FixedClock","RunningClock"] gives [1,1]
    And formatting "now" with "%Z" gives "<zone>"

    Examples:
      | value                                | zone |
      | 2041-06-15-08:09:10,America/New_York | EDT  |
      | zone,Asia/Tokyo                      | JST  |
      | zone,std,Europe/Paris                | CET  |
      | now,Asia/Tokyo                       | JST  |

  Scenario: A malformed running clock value is rejected
    When I set "RunningClock" to "bogus"
    Then the setting is rejected as "invalid-setting"
    And formatting "now" with "%Z" gives "UTC"

  @undecided
  Scenario: The older zone setting selects a zone
    When I set "TZ" to "America/Chicago"
    Then the setting is rejected as "deprecated-setting"
    And formatting "now" with "%Z" gives "CST"

  Scenario: Holidays and events can be erased separately
    Given the file "extra.cnf" holds the lines:
      """
      *Holidays
      01/02/2040 = Founders Day
      *Events
      2040-04-10 = Picnic
      """
    When I set "SettingsFile" to "extra.cnf"
    Then the holiday names on "2040-01-02" are ["Founders Day"]
    And the event names on "2040-04-10" are ["Picnic"]
    When I set "ClearHolidays" to "1"
    Then the holiday names on "2040-01-02" are []
    And the event names on "2040-04-10" are ["Picnic"]
    When I set "ClearEvents" to "1"
    Then the event names on "2040-04-10" are []

  Scenario Outline: A running clock in a zone with a chosen daylight rule
    When I set "RunningClock" to "<value>"
    Then the setting is accepted
    And setting "RunningClock" reads "1"

    Examples:
      | value                                        |
      | 2041-01-15-08:09:10,stdonly,America/New_York |
      | 2041-06-15-08:09:10,dst,Europe/Paris         |

  Scenario Outline: A running clock that cannot exist in its zone is rejected
    When I set "RunningClock" to "<value>"
    Then the setting is rejected as "invalid-zone"

    Examples:
      | value                                        |
      | 2041-06-15-08:09:10,stdonly,Europe/Paris     |
      | 2041-01-15-08:09:10,dstonly,America/New_York |
      | 2041-03-10-02:30:00,America/New_York         |
      | zone,Nowhere/Land                            |
      | now,Nowhere/Land                             |
