@calendar @edge
Feature: Calendar boundaries of the supported years
  Day number 1 is 0001-01-01.

  Scenario Outline: Convert between civil dates and day numbers [<case>]
    When the <profile> profile computes <function> of <arguments>
    Then the computed value is <value>

    Examples:
      | case                  | profile  | function   | arguments        | value          |
      | DAY-NUMBER-1          | calendar | day-number | [[1, 1, 1]]      | 1              |
      | DAY-NUMBER-2          | calendar | day-number | [[1970, 1, 1]]   | 719163         |
      | DAY-NUMBER-3          | calendar | day-number | [[9999, 12, 31]] | 3652059        |
      | DAY-NUMBER-INVERSE-1  | calendar | day-number | [1]              | [1, 1, 1]      |
      | DAY-NUMBER-INVERSE-2  | calendar | day-number | [366]            | [2, 1, 1]      |
      | DAY-NUMBER-INVERSE-3  | calendar | day-number | [1461]           | [4, 12, 31]    |
      | DAY-NUMBER-INVERSE-4  | calendar | day-number | [36524]          | [100, 12, 31]  |
      | DAY-NUMBER-INVERSE-5  | calendar | day-number | [146097]         | [400, 12, 31]  |
      | DAY-NUMBER-INVERSE-6  | calendar | day-number | [719163]         | [1970, 1, 1]   |
      | DAY-NUMBER-INVERSE-7  | calendar | day-number | [730485]         | [2000, 12, 31] |
      | DAY-NUMBER-INVERSE-8  | calendar | day-number | [730486]         | [2001, 1, 1]   |
      | DAY-NUMBER-INVERSE-9  | calendar | day-number | [3652059]        | [9999, 12, 31] |
      | DAY-NUMBER-TEXT-FIRST | text     | day-number | [1, 1, 1]        | 1              |
      | DAY-NUMBER-TEXT-LAST  | text     | day-number | [12, 31, 9999]   | 3652059        |

  Scenario Outline: Weekday, ordinal and year length at the limits [<case>]
    When the <profile> profile computes <function> of <arguments>
    Then the computed value is <value>

    Examples:
      | case                 | profile  | function     | arguments        | value |
      | WEEKDAY-FIRST-CAL    | calendar | weekday      | [[1, 1, 1]]      | 1     |
      | WEEKDAY-LAST-CAL     | calendar | weekday      | [[9999, 12, 31]] | 5     |
      | ORDINAL-CENTURY-CAL  | calendar | day-of-year  | [[1900, 3, 1]]   | 60    |
      | ORDINAL-400-SERVICE  | calendar | day-of-year  | [[2000, 3, 1]]   | 61    |
      | ORDINAL-LAST-CAL     | calendar | day-of-year  | [[9999, 12, 31]] | 365   |
      | DAYS-1600-SERVICE    | calendar | days-in-year | [1600]           | 366   |
      | DAYS-1700-SERVICE    | calendar | days-in-year | [1700]           | 365   |
      | DAYS-9999-SERVICE    | calendar | days-in-year | [9999]           | 365   |
      | DAYS-0001-SERVICE    | calendar | days-in-year | ["0001"]         | 365   |
      | WEEKDAY-FIRST-TEXT   | text     | weekday      | [1, 1, 1]        | 1     |
      | WEEKDAY-LAST-TEXT    | text     | weekday      | [12, 31, 9999]   | 5     |
      | ORDINAL-CENTURY-TEXT | text     | day-of-year  | [3, 1, 1900]     | 60    |
      | ORDINAL-400-CURRENT  | text     | day-of-year  | [3, 1, 2000]     | 61    |
      | ORDINAL-LAST-TEXT    | text     | day-of-year  | [12, 31, 9999]   | 365   |
      | DAYS-1600-CURRENT    | text     | days-in-year | [1600]           | 366   |
      | DAYS-1700-CURRENT    | text     | days-in-year | [1700]           | 365   |
      | DAYS-9999-CURRENT    | text     | days-in-year | [9999]           | 365   |
      | DAYS-0001-CURRENT    | text     | days-in-year | ["0001"]         | 365   |

  Scenario Outline: Week-year starts and week counts at the limits [<case>]
    When the calendar profile computes <function> of <arguments>
    Then the computed value is <value>

    Examples:
      | case            | function        | arguments | value        |
      | WEEK-START-1    | week-year-start | [1]       | [1, 1, 1]    |
      | WEEK-START-2    | week-year-start | [2]       | [1, 12, 31]  |
      | WEEK-START-1900 | week-year-start | [1900]    | [1900, 1, 1] |
      | WEEK-START-2000 | week-year-start | [2000]    | [2000, 1, 3] |
      | WEEK-START-9999 | week-year-start | [9999]    | [9999, 1, 4] |
      | WEEK-COUNT-1    | weeks-in-year   | [1]       | 52           |
      | WEEK-COUNT-4    | weeks-in-year   | [4]       | 53           |
      | WEEK-COUNT-1900 | weeks-in-year   | [1900]    | 52           |
      | WEEK-COUNT-2004 | weeks-in-year   | [2004]    | 53           |
      | WEEK-COUNT-9998 | weeks-in-year   | [9998]    | 53           |
