@calendar @week-rules-edges @undecided
Feature: Week numbers with a first-weekday argument
  An omitted, absent or invalid first weekday still gives a number.

  Background:
    Given the proleptic Gregorian civil calendar in UTC
    And the language is English with the fixed time 2040-02-28 10:20:30
    And weekday numbers 1 through 7 mean Monday through Sunday
    And rule janN makes week one the week containing January N
    And profile value means the interface with a stored date value
    And profile text means the text interface

  Scenario Outline: Give a week number with a first-weekday argument
    Given <profile> uses rule <rule> and configured first weekday <configured first>
    When I request the <request>
    Then the week number is <outcome>

    Examples:
      | case                       | profile | rule | configured first | request                                                    | outcome |
      | WRE-VALUE-JAN4-F1-OMITTED  | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday omitted      | 0       |
      | WRE-VALUE-JAN4-F1-ABSENT   | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday absent value | 0       |
      | WRE-VALUE-JAN4-F1-1        | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday 1            | 0       |
      | WRE-VALUE-JAN4-F1-2        | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday 2            | 0       |
      | WRE-VALUE-JAN4-F1-3        | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday 3            | 0       |
      | WRE-VALUE-JAN4-F1-4        | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday 4            | 1       |
      | WRE-VALUE-JAN4-F1-5        | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday 5            | 1       |
      | WRE-VALUE-JAN4-F1-6        | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday 6            | 1       |
      | WRE-VALUE-JAN4-F1-7        | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday 7            | 1       |
      | WRE-VALUE-JAN4-F1-0        | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday 0            | 0       |
      | WRE-VALUE-JAN4-F1-8        | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday 8            | 0       |
      | WRE-VALUE-JAN4-F1-NEG1     | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday -1           | 0       |
      | WRE-VALUE-JAN4-F1-EMPTY    | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday ""           | 0       |
      | WRE-VALUE-JAN4-F1-NAME     | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday "Monday"     | 0       |
      | WRE-VALUE-JAN4-F1-FRACTION | value   | jan4 | 1                | week number for 2040-01-01 with first-weekday 1.5          | 0       |
      | WRE-VALUE-JAN4-F7-OMITTED  | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday omitted      | 1       |
      | WRE-VALUE-JAN4-F7-ABSENT   | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday absent value | 1       |
      | WRE-VALUE-JAN4-F7-1        | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday 1            | 0       |
      | WRE-VALUE-JAN4-F7-2        | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday 2            | 0       |
      | WRE-VALUE-JAN4-F7-3        | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday 3            | 0       |
      | WRE-VALUE-JAN4-F7-4        | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday 4            | 1       |
      | WRE-VALUE-JAN4-F7-5        | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday 5            | 1       |
      | WRE-VALUE-JAN4-F7-6        | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday 6            | 1       |
      | WRE-VALUE-JAN4-F7-7        | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday 7            | 1       |
      | WRE-VALUE-JAN4-F7-0        | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday 0            | 1       |
      | WRE-VALUE-JAN4-F7-8        | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday 8            | 1       |
      | WRE-VALUE-JAN4-F7-NEG1     | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday -1           | 1       |
      | WRE-VALUE-JAN4-F7-EMPTY    | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday ""           | 1       |
      | WRE-VALUE-JAN4-F7-NAME     | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday "Monday"     | 1       |
      | WRE-VALUE-JAN4-F7-FRACTION | value   | jan4 | 7                | week number for 2040-01-01 with first-weekday 1.5          | 1       |
      | WRE-VALUE-JAN1-F1-OMITTED  | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday omitted      | 1       |
      | WRE-VALUE-JAN1-F1-ABSENT   | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday absent value | 1       |
      | WRE-VALUE-JAN1-F1-1        | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday 1            | 1       |
      | WRE-VALUE-JAN1-F1-2        | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday 2            | 1       |
      | WRE-VALUE-JAN1-F1-3        | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday 3            | 1       |
      | WRE-VALUE-JAN1-F1-4        | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday 4            | 1       |
      | WRE-VALUE-JAN1-F1-5        | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday 5            | 1       |
      | WRE-VALUE-JAN1-F1-6        | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday 6            | 1       |
      | WRE-VALUE-JAN1-F1-7        | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday 7            | 1       |
      | WRE-VALUE-JAN1-F1-0        | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday 0            | 1       |
      | WRE-VALUE-JAN1-F1-8        | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday 8            | 1       |
      | WRE-VALUE-JAN1-F1-NEG1     | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday -1           | 1       |
      | WRE-VALUE-JAN1-F1-EMPTY    | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday ""           | 1       |
      | WRE-VALUE-JAN1-F1-NAME     | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday "Monday"     | 1       |
      | WRE-VALUE-JAN1-F1-FRACTION | value   | jan1 | 1                | week number for 2040-01-01 with first-weekday 1.5          | 1       |
      | WRE-VALUE-JAN1-F7-OMITTED  | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday omitted      | 1       |
      | WRE-VALUE-JAN1-F7-ABSENT   | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday absent value | 1       |
      | WRE-VALUE-JAN1-F7-1        | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday 1            | 1       |
      | WRE-VALUE-JAN1-F7-2        | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday 2            | 1       |
      | WRE-VALUE-JAN1-F7-3        | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday 3            | 1       |
      | WRE-VALUE-JAN1-F7-4        | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday 4            | 1       |
      | WRE-VALUE-JAN1-F7-5        | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday 5            | 1       |
      | WRE-VALUE-JAN1-F7-6        | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday 6            | 1       |
      | WRE-VALUE-JAN1-F7-7        | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday 7            | 1       |
      | WRE-VALUE-JAN1-F7-0        | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday 0            | 1       |
      | WRE-VALUE-JAN1-F7-8        | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday 8            | 1       |
      | WRE-VALUE-JAN1-F7-NEG1     | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday -1           | 1       |
      | WRE-VALUE-JAN1-F7-EMPTY    | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday ""           | 1       |
      | WRE-VALUE-JAN1-F7-NAME     | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday "Monday"     | 1       |
      | WRE-VALUE-JAN1-F7-FRACTION | value   | jan1 | 7                | week number for 2040-01-01 with first-weekday 1.5          | 1       |
      | WRE-TEXT-JAN4-F1-OMITTED   | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday omitted      | 0       |
      | WRE-TEXT-JAN4-F1-ABSENT    | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday absent value | 0       |
      | WRE-TEXT-JAN4-F1-1         | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday 1            | 0       |
      | WRE-TEXT-JAN4-F1-2         | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday 2            | 0       |
      | WRE-TEXT-JAN4-F1-3         | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday 3            | 0       |
      | WRE-TEXT-JAN4-F1-4         | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday 4            | 1       |
      | WRE-TEXT-JAN4-F1-5         | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday 5            | 1       |
      | WRE-TEXT-JAN4-F1-6         | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday 6            | 1       |
      | WRE-TEXT-JAN4-F1-7         | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday 7            | 1       |
      | WRE-TEXT-JAN4-F1-0         | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday 0            | 0       |
      | WRE-TEXT-JAN4-F1-8         | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday 8            | 0       |
      | WRE-TEXT-JAN4-F1-NEG1      | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday -1           | 0       |
      | WRE-TEXT-JAN4-F1-EMPTY     | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday ""           | 0       |
      | WRE-TEXT-JAN4-F1-NAME      | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday "Monday"     | 0       |
      | WRE-TEXT-JAN4-F1-FRACTION  | text    | jan4 | 1                | week number for 2040-01-01 with first-weekday 1.5          | 0       |
      | WRE-TEXT-JAN4-F7-OMITTED   | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday omitted      | 1       |
      | WRE-TEXT-JAN4-F7-ABSENT    | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday absent value | 1       |
      | WRE-TEXT-JAN4-F7-1         | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday 1            | 0       |
      | WRE-TEXT-JAN4-F7-2         | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday 2            | 0       |
      | WRE-TEXT-JAN4-F7-3         | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday 3            | 0       |
      | WRE-TEXT-JAN4-F7-4         | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday 4            | 1       |
      | WRE-TEXT-JAN4-F7-5         | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday 5            | 1       |
      | WRE-TEXT-JAN4-F7-6         | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday 6            | 1       |
      | WRE-TEXT-JAN4-F7-7         | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday 7            | 1       |
      | WRE-TEXT-JAN4-F7-0         | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday 0            | 1       |
      | WRE-TEXT-JAN4-F7-8         | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday 8            | 1       |
      | WRE-TEXT-JAN4-F7-NEG1      | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday -1           | 1       |
      | WRE-TEXT-JAN4-F7-EMPTY     | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday ""           | 1       |
      | WRE-TEXT-JAN4-F7-NAME      | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday "Monday"     | 1       |
      | WRE-TEXT-JAN4-F7-FRACTION  | text    | jan4 | 7                | week number for 2040-01-01 with first-weekday 1.5          | 1       |
      | WRE-TEXT-JAN1-F1-OMITTED   | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday omitted      | 1       |
      | WRE-TEXT-JAN1-F1-ABSENT    | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday absent value | 1       |
      | WRE-TEXT-JAN1-F1-1         | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday 1            | 1       |
      | WRE-TEXT-JAN1-F1-2         | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday 2            | 1       |
      | WRE-TEXT-JAN1-F1-3         | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday 3            | 1       |
      | WRE-TEXT-JAN1-F1-4         | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday 4            | 1       |
      | WRE-TEXT-JAN1-F1-5         | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday 5            | 1       |
      | WRE-TEXT-JAN1-F1-6         | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday 6            | 1       |
      | WRE-TEXT-JAN1-F1-7         | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday 7            | 1       |
      | WRE-TEXT-JAN1-F1-0         | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday 0            | 1       |
      | WRE-TEXT-JAN1-F1-8         | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday 8            | 1       |
      | WRE-TEXT-JAN1-F1-NEG1      | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday -1           | 1       |
      | WRE-TEXT-JAN1-F1-EMPTY     | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday ""           | 1       |
      | WRE-TEXT-JAN1-F1-NAME      | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday "Monday"     | 1       |
      | WRE-TEXT-JAN1-F1-FRACTION  | text    | jan1 | 1                | week number for 2040-01-01 with first-weekday 1.5          | 1       |
      | WRE-TEXT-JAN1-F7-OMITTED   | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday omitted      | 1       |
      | WRE-TEXT-JAN1-F7-ABSENT    | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday absent value | 1       |
      | WRE-TEXT-JAN1-F7-1         | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday 1            | 1       |
      | WRE-TEXT-JAN1-F7-2         | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday 2            | 1       |
      | WRE-TEXT-JAN1-F7-3         | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday 3            | 1       |
      | WRE-TEXT-JAN1-F7-4         | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday 4            | 1       |
      | WRE-TEXT-JAN1-F7-5         | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday 5            | 1       |
      | WRE-TEXT-JAN1-F7-6         | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday 6            | 1       |
      | WRE-TEXT-JAN1-F7-7         | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday 7            | 1       |
      | WRE-TEXT-JAN1-F7-0         | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday 0            | 1       |
      | WRE-TEXT-JAN1-F7-8         | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday 8            | 1       |
      | WRE-TEXT-JAN1-F7-NEG1      | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday -1           | 1       |
      | WRE-TEXT-JAN1-F7-EMPTY     | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday ""           | 1       |
      | WRE-TEXT-JAN1-F7-NAME      | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday "Monday"     | 1       |
      | WRE-TEXT-JAN1-F7-FRACTION  | text    | jan1 | 7                | week number for 2040-01-01 with first-weekday 1.5          | 1       |
