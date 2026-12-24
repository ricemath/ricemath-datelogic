@rendering
Feature: Render with the text profile
  English, Etc/UTC, fixed clock 2040-02-28 10:20:30, month-first numeric dates.

  Scenario: RENDER-TEXT-BASICS The text profile renders like the value profile
    Given the text rendering profile
    And the date to render is "2040-02-29 16:05:09"
    Then rendering each pattern gives:
      | pattern | text |
      | "%Y" | "2040" |
      | "%m" | "02" |
      | "%d" | "29" |
      | "%J" | "2040-W09-3" |
      | "%l" | "Feb 29 16:05" |
      | "%N" | "+00:00:00" |
