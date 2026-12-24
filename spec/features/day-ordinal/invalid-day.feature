@invalid-input @localized-day-ordinal
Feature: Out-of-range day ordinal requests
  Days from 1 to 31 have an ordinal text.

  Background:
    Given the text ordinal profile uses ASCII encoding
    And its zone is "Etc/UTC" and its fixed clock is "2040-02-28 10:20:30"
    And its date order is US

  Scenario Outline: Days above the civil month range have no ordinal result
    Given the text ordinal profile is configured in English
    When I request localized ordinal text with arguments <arguments>
    Then the date.localized-day-ordinal result is <literal result>

    Examples:
      | request       | arguments | literal result  |
      | DO-TEXT-OUT32 | [32]      | an absent value |
      | DO-TEXT-LARGE | [100]     | an absent value |

  @undecided
  Scenario Outline: Unusual numeric values have the stated outcome
    Given the text ordinal profile is configured in English
    When I request localized ordinal text with arguments <arguments>
    Then the date.localized-day-ordinal result is <literal result>

    Examples:
      | request          | arguments | literal result |
      | DO-TEXT-ZERO     | [0]       | rejected       |
      | DO-TEXT-NEGATIVE | [-1]      | rejected       |
      | DO-TEXT-FRACTION | [1.5]     | text "1st"     |
