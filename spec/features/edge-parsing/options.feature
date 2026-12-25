@edge-parsing
Feature: Reading with some routes switched off
  One option alone and options together.
  Cell notation: {U+00A0} is that character, {200 x ab} is "ab" 200 times (SPACE is a
  blank there) and {nothing} is empty text.

  Scenario Outline: EP-OPT Reading routes switched off, alone and together, case <case>
    Given the clock stands at "2040-02-28 10:20:30" in zone "Etc/UTC"
    When I read the text "<text>" with the options "<options>"
    Then the result is "<result>"

    Examples:
      | case | text | options | result |
      | EP-OPT-001 | 2041-10-17 | skip-iso | 2041-10-17 00:00:00 |
      | EP-OPT-005 | 2041/10/17 | skip-iso | 2041-10-17 00:00:00 |
      | EP-OPT-008 | October 17 2041 | skip-other | 2041-10-17 00:00:00 |
      | EP-OPT-018 | noon | skip-special | 2040-02-28 12:00:00 |
      | EP-OPT-024 | 05:06 | skip-iso skip-common skip-other skip-special skip-duration skip-weekday skip-holidays | 2040-02-28 05:06:00 |
      | EP-OPT-025 | 2041-10-17 | nosuchoption | 2041-10-17 00:00:00 |
      | EP-OPT-026 | in 1 day | SKIP-DURATION | 2040-02-29 10:20:30 |

  Scenario Outline: EP-OPT Reading routes switched off, alone and together, case <case> (refused)
    Given the clock stands at "2040-02-28 10:20:30" in zone "Etc/UTC"
    When I read the text "<text>" with the options "<options>"
    Then it is refused

    Examples:
      | case | text | options |
      | EP-OPT-002 | 20411017T050607 | skip-iso |
      | EP-OPT-003 | 2041-290 | skip-iso |
      | EP-OPT-004 | 2041-10-17 | skip-iso skip-common |
      | EP-OPT-006 | 2041/10/17 | skip-common |
      | EP-OPT-007 | October 17 2041 | skip-common |
      | EP-OPT-009 | Thursday October 17 2041 | skip-weekday |
      | EP-OPT-010 | Thursday | skip-weekday |
      | EP-OPT-011 | next Thursday | skip-weekday |
      | EP-OPT-012 | next Thursday | skip-other |
      | EP-OPT-013 | last Thursday in October 2041 | skip-other |
      | EP-OPT-014 | last Thursday in October 2041 | skip-weekday |
      | EP-OPT-015 | now | skip-special |
      | EP-OPT-016 | epoch 1 | skip-special |
      | EP-OPT-017 | today | skip-other |
      | EP-OPT-019 | in 1 day | skip-duration |
      | EP-OPT-020 | 1:2:3 | skip-duration |
      | EP-OPT-021 | 5 days | skip-duration |
      | EP-OPT-022 | 2041-10-17 | skip-iso skip-common skip-other skip-special skip-duration skip-weekday skip-holidays |
      | EP-OPT-023 | October 17 2041 | skip-iso skip-common skip-other skip-special skip-duration skip-weekday skip-holidays |
