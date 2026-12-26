Feature: Go port of the finished modules

  Scenario: Each function outside the open modules is present or has a real reason
    Given the Go module in go/
    When the coverage test runs
    Then it passes

  Scenario: Scenarios of the finished modules replay equal to Rust
    Given the Go module in go/
    When the replay test runs
    Then it passes

  Scenario: Invalid input gives the error kind and the argument name
    Given the Go module in go/
    When the invalid input test runs
    Then it passes

  Scenario: Finished functions use a given setting or the Rust default
    Given the Go module in go/
    When the settings test runs
    Then it passes

  Scenario: Finished functions use the present time of the caller
    Given the Go module in go/
    When the clock test runs
    Then it passes
