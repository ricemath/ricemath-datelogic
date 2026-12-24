@leap-year @undecided
Feature: Leap-year requests with short years

  Background:
    Given the leap-year profile "gregorian-2040" has:
      | setting                   | value                              |
      | calendar                  | proleptic Gregorian                |
      | supported year interval   | 0001 through 9999                  |
      | fixed clock     | 2040-02-28 10:20:30 in Etc/UTC     |
      | input language            | English                            |
      | default short-year window | current year minus 89 through plus 10 |

  Scenario Outline: Use the default short-year rule for <case>
    Given leap-year profile "<profile>" with its default short-year setting
    When it classifies year text "<year>"
    Then the returned flag is <flag>

    Examples:
      | case                     | profile  | year | flag |
      | LY-SHORT-DEFAULT-00-BASE | calendar | 00   | 1    |
      | LY-SHORT-DEFAULT-00-TEXT | text     | 00   | 1    |
      | LY-SHORT-DEFAULT-40-BASE | calendar | 40   | 1    |
      | LY-SHORT-DEFAULT-40-TEXT | text     | 40   | 1    |

  Scenario Outline: Apply an explicit short-year setting for <case>
    Given leap-year profile "<profile>" has short-year setting "<setting>"
    When it classifies year text "00"
    Then the returned flag is <flag>

    Examples:
      | case                | profile  | setting | flag |
      | LY-SHORT-c-BASE     | calendar | C       | 1    |
      | LY-SHORT-c-TEXT     | text     | C       | 1    |
      | LY-SHORT-c19-BASE   | calendar | C19     | 1    |
      | LY-SHORT-c19-TEXT   | text     | C19     | 1    |
      | LY-SHORT-c20-BASE   | calendar | C20     | 1    |
      | LY-SHORT-c20-TEXT   | text     | C20     | 1    |
      | LY-SHORT-c2000-BASE | calendar | C2000   | 1    |
      | LY-SHORT-c2000-TEXT | text     | C2000   | 1    |
      | LY-SHORT-0-BASE     | calendar | 0       | 1    |
      | LY-SHORT-0-TEXT     | text     | 0       | 1    |
      | LY-SHORT-99-BASE    | calendar | 99      | 1    |
      | LY-SHORT-99-TEXT    | text     | 99      | 1    |
