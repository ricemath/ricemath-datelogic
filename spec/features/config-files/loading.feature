@configuration-files
Feature: Load configuration files into a date value
  File bodies below are original UTF-8 text represented as JSON strings so spaces and line endings are
  unambiguous.

  Background:
    Given the "value" configuration profile
    And a fresh English context with local zone "Etc/UTC"
    And numeric date order starts as "US" with omitted clock fields at midnight
    And the fixed date-time is "2040-02-28 10:20:30 Etc/UTC"
    And configuration files are resolved from an isolated working directory

  Scenario: An empty file leaves the date order unchanged [CF-EMPTY-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      ""
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
    Then configuration returns normally
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-04-05 00:00:00"
    And no later diagnostics are reported

  Scenario: Blank lines and whole-line comments are ignored [CF-COMMENTS-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "\n  # Original fixture comment\n\t\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
    Then configuration returns normally
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-04-05 00:00:00"
    And no later diagnostics are reported

  Scenario: A file changes numeric date order [CF-ORDER-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "NumericDateOrder=non-US\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
    Then configuration returns normally
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "non-US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-05-04 00:00:00"
    And no later diagnostics are reported

  Scenario: Names and surrounding whitespace accept mixed case and CRLF [CF-SPACE-CASE-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "  nUmErIcDaTeOrDeR  =  non-US \r\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
    Then configuration returns normally
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "non-US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-05-04 00:00:00"
    And no later diagnostics are reported

  Scenario: The last assignment in a file wins [CF-LAST-WINS-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "NumericDateOrder=non-US\nNumericDateOrder=US\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
    Then configuration returns normally
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-04-05 00:00:00"
    And no later diagnostics are reported

  Scenario: A later direct setting overrides the file [CF-CALL-OVERRIDE-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "NumericDateOrder=non-US\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
      | NumericDateOrder | US |
    Then configuration returns normally
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-04-05 00:00:00"
    And no later diagnostics are reported

  Scenario: A later file overrides a direct setting [CF-FILE-OVERRIDE-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "NumericDateOrder=non-US\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | NumericDateOrder | US |
      | SettingsFile | main.cnf |
    Then configuration returns normally
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "non-US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-05-04 00:00:00"
    And no later diagnostics are reported

  Scenario: An included file takes effect immediately [CF-NESTED-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "NumericDateOrder=US\nSettingsFile=child.cnf\n"
      """
    And file "child.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "NumericDateOrder=non-US\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
    Then configuration returns normally
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "non-US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-05-04 00:00:00"
    And no later diagnostics are reported

  Scenario: The including file resumes after an included file [CF-NESTED-RESUME-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "NumericDateOrder=US\nSettingsFile=child.cnf\nNumericDateOrder=US\n"
      """
    And file "child.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "NumericDateOrder=non-US\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
    Then configuration returns normally
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-04-05 00:00:00"
    And no later diagnostics are reported

  Scenario: Later files override earlier files [CF-TWO-FILES-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "NumericDateOrder=non-US\n"
      """
    And file "child.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "NumericDateOrder=US\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
      | SettingsFile | child.cnf |
    Then configuration returns normally
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-04-05 00:00:00"
    And no later diagnostics are reported

  Scenario: A missing file gives a diagnostic and leaves parsing available [CF-MISSING-VALUE]
    Given file "missing.cnf" does not exist
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | missing.cnf |
    Then configuration returns normally
    And one missing configuration file diagnostic is reported
    And the date-order query returns JSON string "US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-04-05 00:00:00"
    And no later diagnostics are reported

  Scenario: An empty file path leaves settings unchanged [CF-EMPTY-PATH-VALUE]
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | [empty text] |
    Then configuration returns normally
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-04-05 00:00:00"
    And no later diagnostics are reported

  @undecided
  Scenario: An invalid line stops loading after earlier settings took effect [CF-MALFORMED-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "NumericDateOrder=non-US\nnot an assignment\nNumericDateOrder=US\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
    Then configuration is rejected with an invalid line "not an assignment"
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "non-US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-05-04 00:00:00"
    And no later diagnostics are reported

  @undecided
  Scenario: Trailing hash text is retained as part of a setting value [CF-INLINE-COMMENT-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "NumericDateOrder=non-US # fixture comment\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
    Then configuration returns normally
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "non-US # fixture comment"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-05-04 00:00:00"
    And no later diagnostics are reported

  @undecided
  Scenario: Quotation marks are retained in a setting value [CF-QUOTED-VALUE-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "NumericDateOrder=\"non-US\"\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
    Then configuration returns normally
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "\"non-US\""
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-05-04 00:00:00"
    And no later diagnostics are reported

  Scenario: An unknown setting gives a diagnostic while later settings are read [CF-UNKNOWN-KEY-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "NotASetting=example\nNumericDateOrder=non-US\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
    Then configuration returns normally
    And one unknown configuration variable diagnostic is reported
    And the date-order query returns JSON string "non-US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-05-04 00:00:00"
    And no later diagnostics are reported

  Scenario: An unknown section gives a diagnostic and a later configuration section is read [CF-UNKNOWN-SECTION-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "*FixtureNotes\nNote=original text\n*Conf\nNumericDateOrder=non-US\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
    Then configuration returns normally
    And one unknown configuration section diagnostic is reported
    And the date-order query returns JSON string "non-US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-05-04 00:00:00"
    And no later diagnostics are reported

  Scenario: Configuration section names accept mixed case [CF-SECTION-CASE-VALUE]
    Given file "main.cnf" contains the UTF-8 text decoded from this JSON string:
      """
      "*cOnF\nNumericDateOrder=non-US\n"
      """
    When I apply these settings in the stated order:
      | setting | value |
      | SettingsFile | main.cnf |
    Then configuration returns normally
    And no configuration diagnostics are reported
    And the date-order query returns JSON string "non-US"
    When I parse "04/05/2040" after that configuration request
    Then the parsed civil date-time is "2040-05-04 00:00:00"
    And no later diagnostics are reported
