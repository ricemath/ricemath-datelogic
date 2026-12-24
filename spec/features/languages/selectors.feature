@languages
Feature: Language selectors choose localized parsing and rendering

  Background:
    Given a fresh date context with local zone "Etc/UTC"
    And the fixed date-time is "2040-02-28 10:20:30 Etc/UTC"
    And the encoding is "UTF-8" and numeric dates use non-US order

  Scenario Outline: Select a language by a canonical name or alias for <case>
    When I configure language selector "<selector>"
    Then the selected language setting is exactly "<selector>"
    When I parse the localized full date "<input>"
    Then parsing succeeds with an empty error
    And the parsed civil date-time is "2040-02-29 00:00:00"
    When I render that date with pattern "%A|%B"
    Then the weekday text is "<weekday>" and the month text is "<month>"

    Examples:
      | case           | selector   | input              | weekday     | month     |
      | LANG-SELECT-01 | Catalan    | 29 Febrer 2040     | Dimecres    | Febrer    |
      | LANG-SELECT-02 | ca         | 29 Febrer 2040     | Dimecres    | Febrer    |
      | LANG-SELECT-03 | Danish     | 29 Februar 2040    | Onsdag      | Februar   |
      | LANG-SELECT-04 | da         | 29 Februar 2040    | Onsdag      | Februar   |
      | LANG-SELECT-05 | Dutch      | 29 februari 2040   | woensdag    | februari  |
      | LANG-SELECT-06 | Nederlands | 29 februari 2040   | woensdag    | februari  |
      | LANG-SELECT-07 | nl         | 29 februari 2040   | woensdag    | februari  |
      | LANG-SELECT-08 | English    | 29 February 2040   | Wednesday   | February  |
      | LANG-SELECT-09 | en         | 29 February 2040   | Wednesday   | February  |
      | LANG-SELECT-10 | en_us      | 29 February 2040   | Wednesday   | February  |
      | LANG-SELECT-11 | Finnish    | 29 helmikuuta 2040 | keskiviikko | helmikuu  |
      | LANG-SELECT-12 | fi         | 29 helmikuuta 2040 | keskiviikko | helmikuu  |
      | LANG-SELECT-13 | fi_fi      | 29 helmikuuta 2040 | keskiviikko | helmikuu  |
      | LANG-SELECT-14 | French     | 29 février 2040    | mercredi    | février   |
      | LANG-SELECT-15 | fr         | 29 février 2040    | mercredi    | février   |
      | LANG-SELECT-16 | fr_fr      | 29 février 2040    | mercredi    | février   |
      | LANG-SELECT-17 | German     | 29 Februar 2040    | Mittwoch    | Februar   |
      | LANG-SELECT-18 | de         | 29 Februar 2040    | Mittwoch    | Februar   |
      | LANG-SELECT-19 | de_de      | 29 Februar 2040    | Mittwoch    | Februar   |
      | LANG-SELECT-20 | Italian    | 29 Febbraio 2040   | Mercoledì   | Febbraio  |
      | LANG-SELECT-21 | it         | 29 Febbraio 2040   | Mercoledì   | Febbraio  |
      | LANG-SELECT-22 | it_it      | 29 Febbraio 2040   | Mercoledì   | Febbraio  |
      | LANG-SELECT-23 | Norwegian  | 29 februar 2040    | onsdag      | februar   |
      | LANG-SELECT-24 | nb         | 29 februar 2040    | onsdag      | februar   |
      | LANG-SELECT-25 | nb_no      | 29 februar 2040    | onsdag      | februar   |
      | LANG-SELECT-26 | Polish     | 29 lutego 2040     | środa       | luty      |
      | LANG-SELECT-27 | pl         | 29 lutego 2040     | środa       | luty      |
      | LANG-SELECT-28 | pl_pl      | 29 lutego 2040     | środa       | luty      |
      | LANG-SELECT-29 | Portuguese | 29 Fevereiro 2040  | quarta      | Fevereiro |
      | LANG-SELECT-30 | pt         | 29 Fevereiro 2040  | quarta      | Fevereiro |
      | LANG-SELECT-31 | pt_pt      | 29 Fevereiro 2040  | quarta      | Fevereiro |
      | LANG-SELECT-32 | Romanian   | 29 februarie 2040  | miercuri    | februarie |
      | LANG-SELECT-33 | ro         | 29 februarie 2040  | miercuri    | februarie |
      | LANG-SELECT-34 | ro_ro      | 29 februarie 2040  | miercuri    | februarie |
      | LANG-SELECT-35 | Russian    | 29 февраля 2040    | среда       | февраля   |
      | LANG-SELECT-36 | ru         | 29 февраля 2040    | среда       | февраля   |
      | LANG-SELECT-37 | ru_ru      | 29 февраля 2040    | среда       | февраля   |
      | LANG-SELECT-38 | Spanish    | 29 Febrero 2040    | Miércoles   | Febrero   |
      | LANG-SELECT-39 | es         | 29 Febrero 2040    | Miércoles   | Febrero   |
      | LANG-SELECT-40 | es_es      | 29 Febrero 2040    | Miércoles   | Febrero   |
      | LANG-SELECT-41 | Swedish    | 29 Februari 2040   | Onsdag      | Februari  |
      | LANG-SELECT-42 | sv         | 29 Februari 2040   | Onsdag      | Februari  |
      | LANG-SELECT-43 | Turkish    | 29 şubat 2040      | çarşamba    | şubat     |
      | LANG-SELECT-44 | tr         | 29 şubat 2040      | çarşamba    | şubat     |
      | LANG-SELECT-45 | tr_tr      | 29 şubat 2040      | çarşamba    | şubat     |
