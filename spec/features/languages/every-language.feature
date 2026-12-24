@languages
Feature: Parse and render dates in every supported language
  The clock is 2040-02-28 10:20:30 in UTC and an accepted date without a clock uses midnight.

  Scenario Outline: A localized leap date, its weekday, tomorrow, and localized names agree
    Given the text profile language is "<language>" and the encoding is "UTF-8"
    And named numeric dates use non-US date order
    And each parse or render request starts with a fresh configured date value
    When I parse the full date "<full date>"
    Then the current date-time is "2040-02-29 00:00:00"
    When I parse the weekday-bearing date "<weekday date>"
    Then the current date-time is "2040-02-29 00:00:00"
    When I parse the relative date "<tomorrow>"
    Then the current date-time is "2040-02-29 00:00:00"
    When I render "2040-02-29 16:05:09" with pattern "%A|%B"
    Then the weekday text is "<weekday rendering>"
    And the month text is "<month rendering>"
    And this is case "<case>"

    Examples:
      | case                      | language   | full date          | weekday date                   | tomorrow | weekday rendering | month rendering |
      | LANG-TEXT-UTF8-catalan    | Catalan    | 29 Febrer 2040     | Dimecres 29 Febrer 2040        | demà     | Dimecres          | Febrer          |
      | LANG-TEXT-UTF8-danish     | Danish     | 29 Februar 2040    | Onsdag 29 Februar 2040         | imorgen  | Onsdag            | Februar         |
      | LANG-TEXT-UTF8-dutch      | Dutch      | 29 februari 2040   | woensdag 29 februari 2040      | morgen   | woensdag          | februari        |
      | LANG-TEXT-UTF8-english    | English    | 29 February 2040   | Wednesday 29 February 2040     | tomorrow | Wednesday         | February        |
      | LANG-TEXT-UTF8-finnish    | Finnish    | 29 helmikuuta 2040 | keskiviikko 29 helmikuuta 2040 | huomenna | keskiviikko       | helmikuu        |
      | LANG-TEXT-UTF8-french     | French     | 29 février 2040    | mercredi 29 février 2040       | demain   | mercredi          | février         |
      | LANG-TEXT-UTF8-german     | German     | 29 Februar 2040    | Mittwoch 29 Februar 2040       | morgen   | Mittwoch          | Februar         |
      | LANG-TEXT-UTF8-italian    | Italian    | 29 Febbraio 2040   | Mercoledì 29 Febbraio 2040     | domani   | Mercoledì         | Febbraio        |
      | LANG-TEXT-UTF8-norwegian  | Norwegian  | 29 februar 2040    | onsdag 29 februar 2040         | i morgen | onsdag            | februar         |
      | LANG-TEXT-UTF8-polish     | Polish     | 29 lutego 2040     | środa 29 lutego 2040           | jutro    | środa             | luty            |
      | LANG-TEXT-UTF8-portuguese | Portuguese | 29 Fevereiro 2040  | quarta 29 Fevereiro 2040       | amanhã   | quarta            | Fevereiro       |
      | LANG-TEXT-UTF8-romanian   | Romanian   | 29 februarie 2040  | miercuri 29 februarie 2040     | mîine    | miercuri          | februarie       |
      | LANG-TEXT-UTF8-russian    | Russian    | 29 февраля 2040    | среда 29 февраля 2040          | завтра   | среда             | февраля         |
      | LANG-TEXT-UTF8-spanish    | Spanish    | 29 Febrero 2040    | Miércoles 29 Febrero 2040      | mañana   | Miércoles         | Febrero         |
      | LANG-TEXT-UTF8-swedish    | Swedish    | 29 Februari 2040   | Onsdag 29 Februari 2040        | i morgon | Onsdag            | Februari        |
      | LANG-TEXT-UTF8-turkish    | Turkish    | 29 şubat 2040      | çarşamba 29 şubat 2040         | yarın    | çarşamba          | şubat           |

  Scenario Outline: Forced ASCII uses the selected ASCII phrase with its result
    Given the text profile language is "<language>" and the encoding is "ASCII"
    And named numeric dates use non-US date order
    And each parse or render request starts with a fresh configured date value
    When I parse the full date "<full date>"
    And I parse the weekday-bearing date "<weekday date>"
    And I parse the relative date "<tomorrow>"
    Then the three literal parse results are "<full result>", "<weekday result>", and "<tomorrow result>"
    And their parse outcome is "<error>"
    When I render "2040-02-29 16:05:09" with pattern "%A|%B"
    Then the weekday text is "<weekday rendering>"
    And the month text is "<month rendering>"
    And this is case "<case>"

    Examples:
      | case | language | full date | weekday date | tomorrow | full result | weekday result | tomorrow result | error | weekday rendering | month rendering |
      | LANG-TEXT-ASCII-catalan | Catalan | 29 Febrer 2040 | Dimecres 29 Febrer 2040 | dema | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | Dimecres | Febrer |
      | LANG-TEXT-ASCII-danish | Danish | 29 Februar 2040 | Onsdag 29 Februar 2040 | imorgen | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | Onsdag | Februar |
      | LANG-TEXT-ASCII-dutch | Dutch | 29 februari 2040 | woensdag 29 februari 2040 | morgen | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | woensdag | februari |
      | LANG-TEXT-ASCII-english | English | 29 February 2040 | Wednesday 29 February 2040 | tomorrow | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | Wednesday | February |
      | LANG-TEXT-ASCII-finnish | Finnish | 29 helmikuuta 2040 | keskiviikko 29 helmikuuta 2040 | huomenna | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | keskiviikko | helmikuu |
      | LANG-TEXT-ASCII-french | French | 29 fevrier 2040 | mercredi 29 fevrier 2040 | demain | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | mercredi | février |
      | LANG-TEXT-ASCII-german | German | 29 Februar 2040 | Mittwoch 29 Februar 2040 | morgen | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | Mittwoch | Februar |
      | LANG-TEXT-ASCII-italian | Italian | 29 Febbraio 2040 | Mercoledi 29 Febbraio 2040 | domani | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | Mercoledì | Febbraio |
      | LANG-TEXT-ASCII-norwegian | Norwegian | 29 februar 2040 | onsdag 29 februar 2040 | i morgen | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | onsdag | februar |
      | LANG-TEXT-ASCII-polish | Polish | 29 lutego 2040 | sroda 29 lutego 2040 | jutro | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | środa | luty |
      | LANG-TEXT-ASCII-portuguese | Portuguese | 29 Fevereiro 2040 | quarta 29 Fevereiro 2040 | amanha | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | quarta | Fevereiro |
      | LANG-TEXT-ASCII-romanian | Romanian | 29 februarie 2040 | miercuri 29 februarie 2040 | miine | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | miercuri | februarie |
      | LANG-TEXT-ASCII-russian | Russian | 29 февраля 2040 | среда 29 февраля 2040 | завтра | no date-time result | no date-time result | no date-time result | rejected | среда | февраля |
      | LANG-TEXT-ASCII-spanish | Spanish | 29 Febrero 2040 | Miercoles 29 Febrero 2040 | manana | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | Miércoles | Febrero |
      | LANG-TEXT-ASCII-swedish | Swedish | 29 Februari 2040 | Onsdag 29 Februari 2040 | i morgon | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | Onsdag | Februari |
      | LANG-TEXT-ASCII-turkish | Turkish | 29 subat 2040 | carsamba 29 subat 2040 | yarin | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | 2040-02-29 00:00:00 | accepted | çarşamba | şubat |

  Scenario Outline: Declared language preprocessing accepts one concrete phrase
    Given the text profile language is "<language>" and the encoding is "UTF-8"
    And named numeric dates use non-US date order
    And each parse or render request starts with a fresh configured date value
    When I parse the language-preprocessing phrase "<input>"
    Then the current date-time is "2040-02-29 00:00:00"
    And this is case "<case>"

    Examples:
      | case                                | language  | input                      |
      | LANG-TEXT-UTF8-german-PREPROCESS    | German    | Mi. 29. Feb. 2040          |
      | LANG-TEXT-UTF8-norwegian-PREPROCESS | Norwegian | on. 29. feb. 2040          |
      | LANG-TEXT-UTF8-russian-PREPROCESS   | Russian   | (среда) 29 февраля 2040 г. |
      | LANG-TEXT-UTF8-turkish-PREPROCESS   | Turkish   | çar. 29. şub. 2040         |
