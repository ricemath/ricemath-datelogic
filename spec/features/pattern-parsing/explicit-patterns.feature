@pattern-parsing
Feature: Parse date and time text with an explicit pattern
  A pattern is a regular expression in which percent directives recognize date or time fields.
  In the tables, {TAB} denotes one tab character and {LF} denotes one line-feed character.

  Background:
    Given the explicit-pattern profile uses English names and ASCII text
    And its local zone is "Etc/UTC"
    And its numeric date order is "US month/day/year"
    And its fixed current date-time is "2040-02-28 10:20:30 Etc/UTC"
    And omitted clock fields default to midnight
    And weeks start on Monday and the week containing January 4 is week one

  @PTN-DIRECTIVE-SUCCESS
  Scenario Outline: Parse one accepted directive through both routes for <case>
    When I parse text "<text>" with explicit pattern "<pattern>"
    Then the value request succeeds
    And the value result is local date-time "<result>"
    And the text request returns local date-time "<result>"

    Examples:
      | case   | pattern           | text                          | result                  |
      | PTN-01 | %Y-%m-%d %H:%M    | 2040-02-29 16:05              | 2040-02-29 16:05:00 UTC |
      | PTN-02 | %y-%m-%d %H:%M    | 40-02-29 16:05                | 2040-02-29 16:05:00 UTC |
      | PTN-03 | %Y-%m-%d %H:%M    | 2040-02-29 16:05              | 2040-02-29 16:05:00 UTC |
      | PTN-04 | %Y-%f-%d %H:%M    | 2040- 2-29 16:05              | 2040-02-29 16:05:00 UTC |
      | PTN-05 | %Y-%b-%d %H:%M    | 2040-Feb-29 16:05             | 2040-02-29 16:05:00 UTC |
      | PTN-06 | %Y-%h-%d %H:%M    | 2040-Feb-29 16:05             | 2040-02-29 16:05:00 UTC |
      | PTN-07 | %Y-%B-%d %H:%M    | 2040-February-29 16:05        | 2040-02-29 16:05:00 UTC |
      | PTN-08 | %Y-%j %H:%M       | 2040-060 16:05                | 2040-02-29 16:05:00 UTC |
      | PTN-09 | %Y-%m-%d %H:%M    | 2040-02-29 16:05              | 2040-02-29 16:05:00 UTC |
      | PTN-10 | %Y-%m-%e %H:%M    | 2040-02-29 16:05              | 2040-02-29 16:05:00 UTC |
      | PTN-11 | %Y-%m-%d %v %H:%M | 2040-02-29 W 16:05            | 2040-02-29 16:05:00 UTC |
      | PTN-12 | %Y-%m-%d %a %H:%M | 2040-02-29 Wed 16:05          | 2040-02-29 16:05:00 UTC |
      | PTN-13 | %Y-%m-%d %A %H:%M | 2040-02-29 Wednesday 16:05    | 2040-02-29 16:05:00 UTC |
      | PTN-14 | %Y-%m-%d %w %H:%M | 2040-02-29 3 16:05            | 2040-02-29 16:05:00 UTC |
      | PTN-15 | %Y-%m-%E %H:%M    | 2040-02-29th 16:05            | 2040-02-29 16:05:00 UTC |
      | PTN-16 | %Y-%m-%d %H:%M    | 2040-02-29 16:05              | 2040-02-29 16:05:00 UTC |
      | PTN-17 | %Y-%m-%d %k:%M    | 2040-02-29 16:05              | 2040-02-29 16:05:00 UTC |
      | PTN-18 | %Y-%m-%d %i:%M %p | 2040-02-29  4:05 PM           | 2040-02-29 16:05:00 UTC |
      | PTN-19 | %Y-%m-%d %I:%M %p | 2040-02-29 04:05 PM           | 2040-02-29 16:05:00 UTC |
      | PTN-20 | %Y-%m-%d %I:%M %p | 2040-02-29 04:05 PM           | 2040-02-29 16:05:00 UTC |
      | PTN-21 | %Y-%m-%d %H:%M    | 2040-02-29 16:05              | 2040-02-29 16:05:00 UTC |
      | PTN-22 | %Y-%m-%d %H:%M:%S | 2040-02-29 16:05:09           | 2040-02-29 16:05:09 UTC |
      | PTN-23 | %Y-%m-%d %H:%M %Z | 2040-02-29 16:05 UTC          | 2040-02-29 16:05:00 UTC |
      | PTN-24 | %Y-%m-%d %H:%M %z | 2040-02-29 16:05 +0000        | 2040-02-29 16:05:00 UTC |
      | PTN-25 | %Y-%m-%d %H:%M %N | 2040-02-29 16:05 +00:00:00    | 2040-02-29 16:05:00 UTC |
      | PTN-26 | %s                | 2214144309                    | 2040-02-29 16:05:09 UTC |
      | PTN-27 | %o                | 2214144309                    | 2040-02-29 16:05:09 UTC |
      | PTN-28 | %G-W%W-%w         | 2040-W09-1                    | 2040-02-27 00:00:00 UTC |
      | PTN-29 | %G-W%W-%w         | 2040-W09-1                    | 2040-02-27 00:00:00 UTC |
      | PTN-32 | %c                | Wed Feb 29 16:05:09 2040      | 2040-02-29 16:05:09 UTC |
      | PTN-33 | %C                | Wed Feb 29 16:05:09 UTC 2040  | 2040-02-29 16:05:09 UTC |
      | PTN-34 | %u                | Wed Feb 29 16:05:09 UTC 2040  | 2040-02-29 16:05:09 UTC |
      | PTN-35 | %g                | Wed, 29 Feb 2040 16:05:09 UTC | 2040-02-29 16:05:09 UTC |
      | PTN-36 | %D                | 02/29/40                      | 2040-02-29 00:00:00 UTC |
      | PTN-37 | %x                | 02/29/40                      | 2040-02-29 00:00:00 UTC |
      | PTN-38 | %r                | 04:05:09 PM                   | 2040-02-28 16:05:09 UTC |
      | PTN-39 | %R                | 16:05                         | 2040-02-28 16:05:00 UTC |
      | PTN-40 | %T                | 16:05:09                      | 2040-02-28 16:05:09 UTC |
      | PTN-41 | %X                | 16:05:09                      | 2040-02-28 16:05:09 UTC |
      | PTN-42 | %V                | 0229160540                    | 2040-02-29 16:05:00 UTC |
      | PTN-43 | %Q                | 20400229                      | 2040-02-29 00:00:00 UTC |
      | PTN-44 | %q                | 20400229160509                | 2040-02-29 16:05:09 UTC |
      | PTN-45 | %P                | 2040022916:05:09              | 2040-02-29 16:05:09 UTC |
      | PTN-46 | %O                | 2040-02-29T16:05:09           | 2040-02-29 16:05:09 UTC |
      | PTN-47 | %F                | Wednesday, February 29, 2040  | 2040-02-29 00:00:00 UTC |
      | PTN-48 | %K                | 2040-060                      | 2040-02-29 00:00:00 UTC |
      | PTN-49 | %J                | 2040-W09-1                    | 2040-02-27 00:00:00 UTC |
      | PTN-50 | %Y%t%m%t%d %H:%M  | 2040{TAB}02{TAB}29 16:05      | 2040-02-29 16:05:00 UTC |
      | PTN-51 | %Y%%%m%%%d %H:%M  | 2040%02%29 16:05              | 2040-02-29 16:05:00 UTC |
      | PTN-52 | %Y%+%m%+%d %H:%M  | 2040+02+29 16:05              | 2040-02-29 16:05:00 UTC |

  @PTN-30 @PTN-31 @undecided
  Scenario Outline: Keep the rejected Sunday-week composition visible for <case>
    When I parse text "2040-09-1" with explicit pattern "%L-%U-%w"
    Then the value status is the no-result status 1
    And the value error is "pattern/wrong-weekday"
    And no value date-time is read after the failed request
    And the text result is empty text

    Examples:
      | case   |
      | PTN-30 |
      | PTN-31 |

  @PTN-PATTERN-FAILURES
  Scenario Outline: Distinguish rejected patterns from a valid pattern that does not match for <case>
    When I parse text "<text>" with explicit pattern "<pattern>"
    Then the value outcome is "<value-outcome>"
    And no value date-time is read after the failed request
    And the text result is empty text

    Examples:
      | case   | pattern        | text            | value-outcome                                    |
      | PTN-55 | %Y-%m-%d %l:%M | 2040-02-29 4:05 | rejected pattern "pattern-error/time-incomplete" |
      | PTN-56 | %Y-%n%m-%d     | 2040-{LF}02-29  | valid pattern with no match, status 1            |
      | PTN-57 | %Y-%y-%m-%d    | 2040-40-02-29   | rejected pattern "pattern-error/year-twice"      |
      | PTN-58 | %Y-%m          | 2040-02         | rejected pattern "pattern-error/date-incomplete" |
      | PTN-60 | %Y-%m-%d       | 2040/02/29      | valid pattern with no match, status 1            |
      | PTN-63 | %<A=3>         | Wednesday       | valid pattern with no match, status 1            |

  @PTN-59 @invalid-regex @undecided
  Scenario: An invalid regular expression is rejected before a status is returned
    When I parse text "2040-02-29" with explicit pattern "(%Y-%m-%d"
    Then the value request is rejected as an invalid regular expression
    And no value status is returned and no value date-time is read
    And the text request is rejected as an invalid regular expression
    And the text request does not return a value

  @PTN-61 @cache @undecided
  Scenario: NumericDateOrder changes after the percent-x pattern is used
    Given explicit pattern "%x" has parsed "02/29/40" as local date-time "2040-02-29 00:00:00 UTC"
    When I change numeric date order to "non-US day/month/year"
    And I parse "02/29/40" again with the same explicit pattern "%x"
    Then the value status is the no-result status 1
    And the value error is "pattern/invalid-date"
    And no value date-time is read after the failed request
    And the text result is empty text

  @PTN-62 @posix-setting
  Scenario: The POSIX rendering setting does not change percent-x pattern parsing
    Given I enable the POSIX rendering setting
    When I parse text "02/29/40" with explicit pattern "%x" under that setting
    Then the value request succeeds with local date-time "2040-02-29 00:00:00 UTC"
    And the text request returns local date-time "2040-02-29 00:00:00 UTC"

  @PTN-64 @PTN-65 @undecided
  Scenario Outline: Accept the numeric prefix of epoch text in <case>
    When I parse text "221?" with explicit pattern "<pattern>"
    Then the value request succeeds with local date-time "1970-01-01 00:03:41 UTC"
    And the text request returns local date-time "1970-01-01 00:03:41 UTC"

    Examples:
      | case   | pattern |
      | PTN-64 | %s      |
      | PTN-65 | %o      |
