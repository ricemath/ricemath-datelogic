@undecided @calendar-lengths
Feature: Calendar lengths for unusual and invalid arguments
  These rows cover short years, years outside 0001 to 9999, and missing or invalid arguments.

  Background:
    Given the calendar zone is "Etc/UTC" and the fixed clock is "2040-02-28 10:20:30"

  Scenario Outline: Answer each unusual request
    Given I use the <profile> profile with short-year setting <configuration>
    When I perform <operation> with arguments <arguments>
    Then the result is <result>
    But the request class is <partition>

    Examples:
      | case | profile | configuration | operation | arguments | result | partition |
      | CL-CAL-M0-2039-SCALAR | calendar | default setting | calendar.days-in-month | [2039,0] | the request is rejected | month-zero-scalar |
      | CL-CAL-M0-2040-SCALAR | calendar | default setting | calendar.days-in-month | [2040,0] | the request is rejected | month-zero-scalar |
      | CL-CAL-SHORT-M-DEFAULT | calendar | default setting | calendar.days-in-month | ["00",2] | number 29 | short-year |
      | CL-CAL-SHORT-Y-DEFAULT | calendar | default setting | calendar.days-in-year | ["00"] | number 366 | short-year |
      | CL-CAL-SHORT-M-C19 | calendar | C19 | calendar.days-in-month | ["00",2] | number 28 | short-year |
      | CL-CAL-SHORT-Y-C19 | calendar | C19 | calendar.days-in-year | ["00"] | number 365 | short-year |
      | CL-CAL-SHORT-M-C20 | calendar | C20 | calendar.days-in-month | ["00",2] | number 29 | short-year |
      | CL-CAL-SHORT-Y-C20 | calendar | C20 | calendar.days-in-year | ["00"] | number 366 | short-year |
      | CL-CAL-INVALID-M-OMITTED | calendar | default setting | calendar.days-in-month | [] | the request is rejected | invalid-month |
      | CL-CAL-INVALID-M-ABSENT | calendar | default setting | calendar.days-in-month | [2040,null] | the request is rejected | invalid-month |
      | CL-CAL-INVALID-M-TEXT | calendar | default setting | calendar.days-in-month | [2040,"x"] | the request is rejected | invalid-month |
      | CL-CAL-INVALID-M-FRACTION | calendar | default setting | calendar.days-in-month | [2040,2.5] | the request is rejected | invalid-month |
      | CL-CAL-INVALID-M-NEGATIVE | calendar | default setting | calendar.days-in-month | [2040,-1] | the request is rejected | invalid-month |
      | CL-CAL-INVALID-M-HIGH | calendar | default setting | calendar.days-in-month | [2040,13] | the request is rejected | invalid-month |
      | CL-CAL-INVALID-M-YEAR-OMITTED | calendar | default setting | calendar.days-in-month | [2040] | the request is rejected | invalid-year-for-month |
      | CL-CAL-INVALID-M-YEAR-ABSENT | calendar | default setting | calendar.days-in-month | [null,2] | the request is rejected | invalid-year-for-month |
      | CL-CAL-INVALID-M-YEAR-TEXT | calendar | default setting | calendar.days-in-month | ["x",2] | the request is rejected | invalid-year-for-month |
      | CL-CAL-INVALID-M-YEAR-NEGATIVE | calendar | default setting | calendar.days-in-month | [-1,2] | number 28 | invalid-year-for-month |
      | CL-CAL-INVALID-M-YEAR-HIGH | calendar | default setting | calendar.days-in-month | [10000,2] | number 29 | invalid-year-for-month |
      | CL-CAL-INVALID-Y-OMITTED | calendar | default setting | calendar.days-in-year | [] | the request is rejected | invalid-year |
      | CL-CAL-INVALID-Y-ABSENT | calendar | default setting | calendar.days-in-year | [null] | the request is rejected | invalid-year |
      | CL-CAL-INVALID-Y-TEXT | calendar | default setting | calendar.days-in-year | ["x"] | the request is rejected | invalid-year |
      | CL-CAL-INVALID-Y-FRACTION | calendar | default setting | calendar.days-in-year | [2040.5] | the request is rejected | invalid-year |
      | CL-CAL-INVALID-Y-ZERO | calendar | default setting | calendar.days-in-year | [0] | number 366 | invalid-year |
      | CL-CAL-INVALID-Y-NEGATIVE | calendar | default setting | calendar.days-in-year | [-1] | number 365 | invalid-year |
      | CL-CAL-INVALID-Y-HIGH | calendar | default setting | calendar.days-in-year | [10000] | number 366 | invalid-year |
      | CL-TEXT-M0-2039-LIST | text | default setting | calendar.days-in-month-all | [0,2039] | ordered numbers [31,28,31,30,31,30,31,31,30,31,30,31] | month-zero-list |
      | CL-TEXT-M0-2039-SCALAR | text | default setting | calendar.days-in-month | [0,2039] | the request is rejected | month-zero-scalar |
      | CL-TEXT-M0-2040-LIST | text | default setting | calendar.days-in-month-all | [0,2040] | ordered numbers [31,29,31,30,31,30,31,31,30,31,30,31] | month-zero-list |
      | CL-TEXT-M0-2040-SCALAR | text | default setting | calendar.days-in-month | [0,2040] | the request is rejected | month-zero-scalar |
      | CL-TEXT-SHORT-M-DEFAULT | text | default setting | calendar.days-in-month | [2,"00"] | number 29 | short-year |
      | CL-TEXT-SHORT-Y-DEFAULT | text | default setting | calendar.days-in-year | ["00"] | number 366 | short-year |
      | CL-TEXT-SHORT-M-C19 | text | C19 | calendar.days-in-month | [2,"00"] | number 28 | short-year |
      | CL-TEXT-SHORT-Y-C19 | text | C19 | calendar.days-in-year | ["00"] | number 365 | short-year |
      | CL-TEXT-SHORT-M-C20 | text | C20 | calendar.days-in-month | [2,"00"] | number 29 | short-year |
      | CL-TEXT-SHORT-Y-C20 | text | C20 | calendar.days-in-year | ["00"] | number 366 | short-year |
      | CL-TEXT-INVALID-M-OMITTED | text | default setting | calendar.days-in-month | [] | the request is rejected | invalid-month |
      | CL-TEXT-INVALID-M-ABSENT | text | default setting | calendar.days-in-month | [null,2040] | the request is rejected | invalid-month |
      | CL-TEXT-INVALID-M-TEXT | text | default setting | calendar.days-in-month | ["x",2040] | the request is rejected | invalid-month |
      | CL-TEXT-INVALID-M-FRACTION | text | default setting | calendar.days-in-month | [2.5,2040] | the request is rejected | invalid-month |
      | CL-TEXT-INVALID-M-NEGATIVE | text | default setting | calendar.days-in-month | [-1,2040] | the request is rejected | invalid-month |
      | CL-TEXT-INVALID-M-HIGH | text | default setting | calendar.days-in-month | [13,2040] | the request is rejected | invalid-month |
      | CL-TEXT-INVALID-M-YEAR-OMITTED | text | default setting | calendar.days-in-month | [2] | the request is rejected | invalid-year-for-month |
      | CL-TEXT-INVALID-M-YEAR-ABSENT | text | default setting | calendar.days-in-month | [2,null] | the request is rejected | invalid-year-for-month |
      | CL-TEXT-INVALID-M-YEAR-TEXT | text | default setting | calendar.days-in-month | [2,"x"] | the request is rejected | invalid-year-for-month |
      | CL-TEXT-INVALID-M-YEAR-NEGATIVE | text | default setting | calendar.days-in-month | [2,-1] | number 28 | invalid-year-for-month |
      | CL-TEXT-INVALID-M-YEAR-HIGH | text | default setting | calendar.days-in-month | [2,10000] | number 29 | invalid-year-for-month |
      | CL-TEXT-INVALID-Y-OMITTED | text | default setting | calendar.days-in-year | [] | the request is rejected | invalid-year |
      | CL-TEXT-INVALID-Y-ABSENT | text | default setting | calendar.days-in-year | [null] | the request is rejected | invalid-year |
      | CL-TEXT-INVALID-Y-TEXT | text | default setting | calendar.days-in-year | ["x"] | the request is rejected | invalid-year |
      | CL-TEXT-INVALID-Y-FRACTION | text | default setting | calendar.days-in-year | [2040.5] | the request is rejected | invalid-year |
      | CL-TEXT-INVALID-Y-ZERO | text | default setting | calendar.days-in-year | [0] | number 366 | invalid-year |
      | CL-TEXT-INVALID-Y-NEGATIVE | text | default setting | calendar.days-in-year | [-1] | number 365 | invalid-year |
      | CL-TEXT-INVALID-Y-HIGH | text | default setting | calendar.days-in-year | [10000] | number 366 | invalid-year |
