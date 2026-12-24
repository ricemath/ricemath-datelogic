@parsing @languages
Feature: Interpret date text in every supported language
  Every row uses a fresh context with the fixed clock 2040-02-28 10:20:30
  in Etc/UTC, month-day numeric order and midnight as the omitted time.

  Scenario Outline: Accept date words for <language> in <profile>
    Given date-parsing profile "<profile>"
    And the parsing setting "language" is "<language>"
    And the parsing setting "encoding" is "utf-8"
    When I interpret the complete text "<text>" as a date
    Then parsing succeeds with local date-time "<result>" in "Etc/UTC"

    Examples:
      | language   | profile | text                           | result              |
      | Catalan    | value   | 29 Febrer 2040                 | 2040-02-29 00:00:00 |
      | Catalan    | value   | Dimecres 29 Febrer 2040        | 2040-02-29 00:00:00 |
      | Catalan    | value   | demà                           | 2040-02-29 00:00:00 |
      | Catalan    | text    | 29 Febrer 2040                 | 2040-02-29 00:00:00 |
      | Catalan    | text    | Dimecres 29 Febrer 2040        | 2040-02-29 00:00:00 |
      | Catalan    | text    | demà                           | 2040-02-29 00:00:00 |
      | Danish     | value   | 29 Februar 2040                | 2040-02-29 00:00:00 |
      | Danish     | value   | Onsdag 29 Februar 2040         | 2040-02-29 00:00:00 |
      | Danish     | value   | imorgen                        | 2040-02-29 00:00:00 |
      | Danish     | text    | 29 Februar 2040                | 2040-02-29 00:00:00 |
      | Danish     | text    | Onsdag 29 Februar 2040         | 2040-02-29 00:00:00 |
      | Danish     | text    | imorgen                        | 2040-02-29 00:00:00 |
      | Dutch      | value   | 29 februari 2040               | 2040-02-29 00:00:00 |
      | Dutch      | value   | woensdag 29 februari 2040      | 2040-02-29 00:00:00 |
      | Dutch      | value   | morgen                         | 2040-02-29 00:00:00 |
      | Dutch      | text    | 29 februari 2040               | 2040-02-29 00:00:00 |
      | Dutch      | text    | woensdag 29 februari 2040      | 2040-02-29 00:00:00 |
      | Dutch      | text    | morgen                         | 2040-02-29 00:00:00 |
      | English    | value   | 29 February 2040               | 2040-02-29 00:00:00 |
      | English    | value   | Wednesday 29 February 2040     | 2040-02-29 00:00:00 |
      | English    | value   | tomorrow                       | 2040-02-29 00:00:00 |
      | English    | text    | 29 February 2040               | 2040-02-29 00:00:00 |
      | English    | text    | Wednesday 29 February 2040     | 2040-02-29 00:00:00 |
      | English    | text    | tomorrow                       | 2040-02-29 00:00:00 |
      | Finnish    | value   | 29 helmikuuta 2040             | 2040-02-29 00:00:00 |
      | Finnish    | value   | keskiviikko 29 helmikuuta 2040 | 2040-02-29 00:00:00 |
      | Finnish    | value   | huomenna                       | 2040-02-29 00:00:00 |
      | Finnish    | text    | 29 helmikuuta 2040             | 2040-02-29 00:00:00 |
      | Finnish    | text    | keskiviikko 29 helmikuuta 2040 | 2040-02-29 00:00:00 |
      | Finnish    | text    | huomenna                       | 2040-02-29 00:00:00 |
      | French     | value   | 29 février 2040                | 2040-02-29 00:00:00 |
      | French     | value   | mercredi 29 février 2040       | 2040-02-29 00:00:00 |
      | French     | value   | demain                         | 2040-02-29 00:00:00 |
      | French     | text    | 29 février 2040                | 2040-02-29 00:00:00 |
      | French     | text    | mercredi 29 février 2040       | 2040-02-29 00:00:00 |
      | French     | text    | demain                         | 2040-02-29 00:00:00 |
      | German     | value   | 29 Februar 2040                | 2040-02-29 00:00:00 |
      | German     | value   | Mittwoch 29 Februar 2040       | 2040-02-29 00:00:00 |
      | German     | value   | morgen                         | 2040-02-29 00:00:00 |
      | German     | value   | Mi. 29. Feb. 2040              | 2040-02-29 00:00:00 |
      | German     | text    | 29 Februar 2040                | 2040-02-29 00:00:00 |
      | German     | text    | Mittwoch 29 Februar 2040       | 2040-02-29 00:00:00 |
      | German     | text    | morgen                         | 2040-02-29 00:00:00 |
      | German     | text    | Mi. 29. Feb. 2040              | 2040-02-29 00:00:00 |
      | Italian    | value   | 29 Febbraio 2040               | 2040-02-29 00:00:00 |
      | Italian    | value   | Mercoledì 29 Febbraio 2040     | 2040-02-29 00:00:00 |
      | Italian    | value   | domani                         | 2040-02-29 00:00:00 |
      | Italian    | text    | 29 Febbraio 2040               | 2040-02-29 00:00:00 |
      | Italian    | text    | Mercoledì 29 Febbraio 2040     | 2040-02-29 00:00:00 |
      | Italian    | text    | domani                         | 2040-02-29 00:00:00 |
      | Norwegian  | value   | 29 februar 2040                | 2040-02-29 00:00:00 |
      | Norwegian  | value   | onsdag 29 februar 2040         | 2040-02-29 00:00:00 |
      | Norwegian  | value   | i morgen                       | 2040-02-29 00:00:00 |
      | Norwegian  | value   | on. 29. feb. 2040              | 2040-02-29 00:00:00 |
      | Norwegian  | text    | 29 februar 2040                | 2040-02-29 00:00:00 |
      | Norwegian  | text    | onsdag 29 februar 2040         | 2040-02-29 00:00:00 |
      | Norwegian  | text    | i morgen                       | 2040-02-29 00:00:00 |
      | Norwegian  | text    | on. 29. feb. 2040              | 2040-02-29 00:00:00 |
      | Polish     | value   | 29 lutego 2040                 | 2040-02-29 00:00:00 |
      | Polish     | value   | środa 29 lutego 2040           | 2040-02-29 00:00:00 |
      | Polish     | value   | jutro                          | 2040-02-29 00:00:00 |
      | Polish     | text    | 29 lutego 2040                 | 2040-02-29 00:00:00 |
      | Polish     | text    | środa 29 lutego 2040           | 2040-02-29 00:00:00 |
      | Polish     | text    | jutro                          | 2040-02-29 00:00:00 |
      | Portuguese | value   | 29 Fevereiro 2040              | 2040-02-29 00:00:00 |
      | Portuguese | value   | quarta 29 Fevereiro 2040       | 2040-02-29 00:00:00 |
      | Portuguese | value   | amanhã                         | 2040-02-29 00:00:00 |
      | Portuguese | text    | 29 Fevereiro 2040              | 2040-02-29 00:00:00 |
      | Portuguese | text    | quarta 29 Fevereiro 2040       | 2040-02-29 00:00:00 |
      | Portuguese | text    | amanhã                         | 2040-02-29 00:00:00 |
      | Romanian   | value   | 29 februarie 2040              | 2040-02-29 00:00:00 |
      | Romanian   | value   | miercuri 29 februarie 2040     | 2040-02-29 00:00:00 |
      | Romanian   | value   | mîine                          | 2040-02-29 00:00:00 |
      | Romanian   | text    | 29 februarie 2040              | 2040-02-29 00:00:00 |
      | Romanian   | text    | miercuri 29 februarie 2040     | 2040-02-29 00:00:00 |
      | Romanian   | text    | mîine                          | 2040-02-29 00:00:00 |
      | Russian    | value   | 29 февраля 2040                | 2040-02-29 00:00:00 |
      | Russian    | value   | среда 29 февраля 2040          | 2040-02-29 00:00:00 |
      | Russian    | value   | завтра                         | 2040-02-29 00:00:00 |
      | Russian    | value   | (среда) 29 февраля 2040 г.     | 2040-02-29 00:00:00 |
      | Russian    | text    | 29 февраля 2040                | 2040-02-29 00:00:00 |
      | Russian    | text    | среда 29 февраля 2040          | 2040-02-29 00:00:00 |
      | Russian    | text    | завтра                         | 2040-02-29 00:00:00 |
      | Russian    | text    | (среда) 29 февраля 2040 г.     | 2040-02-29 00:00:00 |
      | Spanish    | value   | 29 Febrero 2040                | 2040-02-29 00:00:00 |
      | Spanish    | value   | Miércoles 29 Febrero 2040      | 2040-02-29 00:00:00 |
      | Spanish    | value   | mañana                         | 2040-02-29 00:00:00 |
      | Spanish    | text    | 29 Febrero 2040                | 2040-02-29 00:00:00 |
      | Spanish    | text    | Miércoles 29 Febrero 2040      | 2040-02-29 00:00:00 |
      | Spanish    | text    | mañana                         | 2040-02-29 00:00:00 |
      | Swedish    | value   | 29 Februari 2040               | 2040-02-29 00:00:00 |
      | Swedish    | value   | Onsdag 29 Februari 2040        | 2040-02-29 00:00:00 |
      | Swedish    | value   | i morgon                       | 2040-02-29 00:00:00 |
      | Swedish    | text    | 29 Februari 2040               | 2040-02-29 00:00:00 |
      | Swedish    | text    | Onsdag 29 Februari 2040        | 2040-02-29 00:00:00 |
      | Swedish    | text    | i morgon                       | 2040-02-29 00:00:00 |
      | Turkish    | value   | 29 şubat 2040                  | 2040-02-29 00:00:00 |
      | Turkish    | value   | çarşamba 29 şubat 2040         | 2040-02-29 00:00:00 |
      | Turkish    | value   | yarın                          | 2040-02-29 00:00:00 |
      | Turkish    | value   | çar. 29. şub. 2040             | 2040-02-29 00:00:00 |
      | Turkish    | text    | 29 şubat 2040                  | 2040-02-29 00:00:00 |
      | Turkish    | text    | çarşamba 29 şubat 2040         | 2040-02-29 00:00:00 |
      | Turkish    | text    | yarın                          | 2040-02-29 00:00:00 |
      | Turkish    | text    | çar. 29. şub. 2040             | 2040-02-29 00:00:00 |

  Scenario Outline: Accept plain-letter date words for <language> with the ASCII encoding
    Given date-parsing profile "value"
    And the parsing setting "language" is "<language>"
    When I interpret the complete text "<text>" as a date
    Then parsing succeeds with local date-time "2040-02-29 00:00:00" in "Etc/UTC"

    Examples:
      | language   | text                           |
      | Catalan    | 29 Febrer 2040                 |
      | Catalan    | Dimecres 29 Febrer 2040        |
      | Catalan    | dema                           |
      | Danish     | 29 Februar 2040                |
      | Danish     | Onsdag 29 Februar 2040         |
      | Danish     | imorgen                        |
      | Dutch      | 29 februari 2040               |
      | Dutch      | woensdag 29 februari 2040      |
      | Dutch      | morgen                         |
      | English    | 29 February 2040               |
      | English    | Wednesday 29 February 2040     |
      | English    | tomorrow                       |
      | Finnish    | 29 helmikuuta 2040             |
      | Finnish    | keskiviikko 29 helmikuuta 2040 |
      | Finnish    | huomenna                       |
      | French     | 29 fevrier 2040                |
      | French     | mercredi 29 fevrier 2040       |
      | French     | demain                         |
      | German     | 29 Februar 2040                |
      | German     | Mittwoch 29 Februar 2040       |
      | German     | morgen                         |
      | Italian    | 29 Febbraio 2040               |
      | Italian    | Mercoledi 29 Febbraio 2040     |
      | Italian    | domani                         |
      | Norwegian  | 29 februar 2040                |
      | Norwegian  | onsdag 29 februar 2040         |
      | Norwegian  | i morgen                       |
      | Polish     | 29 lutego 2040                 |
      | Polish     | sroda 29 lutego 2040           |
      | Polish     | jutro                          |
      | Portuguese | 29 Fevereiro 2040              |
      | Portuguese | quarta 29 Fevereiro 2040       |
      | Portuguese | amanha                         |
      | Romanian   | 29 februarie 2040              |
      | Romanian   | miercuri 29 februarie 2040     |
      | Romanian   | miine                          |
      | Spanish    | 29 Febrero 2040                |
      | Spanish    | Miercoles 29 Febrero 2040      |
      | Spanish    | manana                         |
      | Swedish    | 29 Februari 2040               |
      | Swedish    | Onsdag 29 Februari 2040        |
      | Swedish    | i morgon                       |
      | Turkish    | 29 subat 2040                  |
      | Turkish    | carsamba 29 subat 2040         |
      | Turkish    | yarin                          |

  Scenario Outline: Reject a <problem> in <language> then accept a numeric date
    Given date-parsing profile "value"
    And the parsing setting "language" is "<language>"
    And the parsing setting "encoding" is "utf-8"
    When I interpret the complete text "<text>" as a date
    Then parsing rejects the text with error "<error>"
    When I interpret the complete text "2040-02-29" as a date
    Then parsing succeeds with local date-time "2040-02-29 00:00:00" in "Etc/UTC"

    Examples:
      | language   | problem             | text                           | error               |
      | Catalan    | wrong weekday       | Dimecres 28 Febrer 2040        | parse/wrong-weekday |
      | Catalan    | impossible leap day | 29 Febrer 2039                 | parse/invalid-date  |
      | Catalan    | foreign word        | tomorrow                       | parse/unrecognized  |
      | Danish     | wrong weekday       | Onsdag 28 Februar 2040         | parse/wrong-weekday |
      | Danish     | impossible leap day | 29 Februar 2039                | parse/invalid-date  |
      | Danish     | foreign word        | tomorrow                       | parse/unrecognized  |
      | Dutch      | wrong weekday       | woensdag 28 februari 2040      | parse/wrong-weekday |
      | Dutch      | impossible leap day | 29 februari 2039               | parse/invalid-date  |
      | Dutch      | foreign word        | tomorrow                       | parse/unrecognized  |
      | English    | wrong weekday       | Wednesday 28 February 2040     | parse/wrong-weekday |
      | English    | impossible leap day | 29 February 2039               | parse/invalid-date  |
      | Finnish    | wrong weekday       | keskiviikko 28 helmikuuta 2040 | parse/wrong-weekday |
      | Finnish    | impossible leap day | 29 helmikuuta 2039             | parse/invalid-date  |
      | Finnish    | foreign word        | tomorrow                       | parse/unrecognized  |
      | French     | wrong weekday       | mercredi 28 février 2040       | parse/wrong-weekday |
      | French     | impossible leap day | 29 février 2039                | parse/invalid-date  |
      | French     | foreign word        | tomorrow                       | parse/unrecognized  |
      | German     | wrong weekday       | Mittwoch 28 Februar 2040       | parse/wrong-weekday |
      | German     | impossible leap day | 29 Februar 2039                | parse/invalid-date  |
      | German     | foreign word        | tomorrow                       | parse/unrecognized  |
      | Italian    | wrong weekday       | Mercoledì 28 Febbraio 2040     | parse/wrong-weekday |
      | Italian    | impossible leap day | 29 Febbraio 2039               | parse/invalid-date  |
      | Italian    | foreign word        | tomorrow                       | parse/unrecognized  |
      | Norwegian  | wrong weekday       | onsdag 28 februar 2040         | parse/wrong-weekday |
      | Norwegian  | impossible leap day | 29 februar 2039                | parse/invalid-date  |
      | Norwegian  | foreign word        | tomorrow                       | parse/unrecognized  |
      | Polish     | wrong weekday       | środa 28 lutego 2040           | parse/wrong-weekday |
      | Polish     | impossible leap day | 29 lutego 2039                 | parse/invalid-date  |
      | Polish     | foreign word        | tomorrow                       | parse/unrecognized  |
      | Portuguese | wrong weekday       | quarta 28 Fevereiro 2040       | parse/wrong-weekday |
      | Portuguese | impossible leap day | 29 Fevereiro 2039              | parse/invalid-date  |
      | Portuguese | foreign word        | tomorrow                       | parse/unrecognized  |
      | Romanian   | wrong weekday       | miercuri 28 februarie 2040     | parse/wrong-weekday |
      | Romanian   | impossible leap day | 29 februarie 2039              | parse/invalid-date  |
      | Romanian   | foreign word        | tomorrow                       | parse/unrecognized  |
      | Russian    | wrong weekday       | среда 28 февраля 2040          | parse/wrong-weekday |
      | Russian    | impossible leap day | 29 февраля 2039                | parse/invalid-date  |
      | Russian    | foreign word        | tomorrow                       | parse/unrecognized  |
      | Spanish    | wrong weekday       | Miércoles 28 Febrero 2040      | parse/wrong-weekday |
      | Spanish    | impossible leap day | 29 Febrero 2039                | parse/invalid-date  |
      | Spanish    | foreign word        | tomorrow                       | parse/unrecognized  |
      | Swedish    | wrong weekday       | Onsdag 28 Februari 2040        | parse/wrong-weekday |
      | Swedish    | impossible leap day | 29 Februari 2039               | parse/invalid-date  |
      | Swedish    | foreign word        | tomorrow                       | parse/unrecognized  |
      | Turkish    | wrong weekday       | çarşamba 28 şubat 2040         | parse/wrong-weekday |
      | Turkish    | impossible leap day | 29 şubat 2039                  | parse/invalid-date  |
      | Turkish    | foreign word        | tomorrow                       | parse/unrecognized  |
