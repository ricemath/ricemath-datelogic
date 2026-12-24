@parsing
Feature: Interpret complete date text
  Each row starts with a fresh context. The value profile returns a stored date value; the text
  profile returns a date from a text request.

  Background:
    Given a fresh English date-parsing context with:
      | setting | value |
      | time zone | Etc/UTC |
      | fixed clock | 2040-02-28 10:20:30 |
      | numeric date order | month then day |
      | omitted time | midnight |
      | first weekday | Monday |
      | first week | week containing January 4 |
      | working days | Monday through Friday |
      | working hours | 09:00 through 17:00 |
      | holidays and events | none |
    And no grammar family is disabled

  Scenario Outline: Interpret date text for <case>
    Given date-parsing profile "<profile>"
    And the month-year interpretation setting is "<month-year mode>"
    When I interpret the complete text "<text>" as a date
    Then parsing succeeds with local date-time "<expected date-time>" in "Etc/UTC"

    Examples:
      | case                                          | profile | month-year mode | text        | expected date-time  |
      | PARSE-ISO-DATE-COMPLETE-01-DEFAULT-VALUE      | value   | default         | 20400229    | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-01-DEFAULT-TEXT       | text    | default         | 20400229    | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-02-DEFAULT-VALUE      | value   | default         | 2040-02-29  | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-02-DEFAULT-TEXT       | text    | default         | 2040-02-29  | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-03-DEFAULT-VALUE      | value   | default         | 400229      | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-03-DEFAULT-TEXT       | text    | default         | 400229      | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-04-DEFAULT-VALUE      | value   | default         | 40-02-29    | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-04-DEFAULT-TEXT       | text    | default         | 40-02-29    | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-05-DEFAULT-VALUE      | value   | default         | -400229     | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-05-DEFAULT-TEXT       | text    | default         | -400229     | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-06-DEFAULT-VALUE      | value   | default         | -40-02-29   | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-06-DEFAULT-TEXT       | text    | default         | -40-02-29   | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-07-DEFAULT-VALUE      | value   | default         | --0229      | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-07-DEFAULT-TEXT       | text    | default         | --0229      | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-08-DEFAULT-VALUE      | value   | default         | --02-29     | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-08-DEFAULT-TEXT       | text    | default         | --02-29     | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-09-DEFAULT-VALUE      | value   | default         | ---29       | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-09-DEFAULT-TEXT       | text    | default         | ---29       | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-10-DEFAULT-VALUE      | value   | default         | 2040060     | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-10-DEFAULT-TEXT       | text    | default         | 2040060     | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-11-DEFAULT-VALUE      | value   | default         | 2040-060    | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-11-DEFAULT-TEXT       | text    | default         | 2040-060    | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-12-DEFAULT-VALUE      | value   | default         | 40060       | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-12-DEFAULT-TEXT       | text    | default         | 40060       | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-13-DEFAULT-VALUE      | value   | default         | 40-060      | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-13-DEFAULT-TEXT       | text    | default         | 40-060      | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-14-DEFAULT-VALUE      | value   | default         | -40060      | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-14-DEFAULT-TEXT       | text    | default         | -40060      | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-15-DEFAULT-VALUE      | value   | default         | -40-060     | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-15-DEFAULT-TEXT       | text    | default         | -40-060     | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-16-DEFAULT-VALUE      | value   | default         | -060        | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-16-DEFAULT-TEXT       | text    | default         | -060        | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-17-DEFAULT-VALUE      | value   | default         | 2040W093    | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-17-DEFAULT-TEXT       | text    | default         | 2040W093    | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-18-DEFAULT-VALUE      | value   | default         | 2040-W09-3  | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-18-DEFAULT-TEXT       | text    | default         | 2040-W09-3  | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-19-DEFAULT-VALUE      | value   | default         | 40W093      | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-19-DEFAULT-TEXT       | text    | default         | 40W093      | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-20-DEFAULT-VALUE      | value   | default         | 40-W09-3    | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-20-DEFAULT-TEXT       | text    | default         | 40-W09-3    | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-21-DEFAULT-VALUE      | value   | default         | -40W093     | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-21-DEFAULT-TEXT       | text    | default         | -40W093     | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-22-DEFAULT-VALUE      | value   | default         | -40-W09-3   | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-22-DEFAULT-TEXT       | text    | default         | -40-W09-3   | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-23-DEFAULT-VALUE      | value   | default         | -0W093      | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-23-DEFAULT-TEXT       | text    | default         | -0W093      | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-24-DEFAULT-VALUE      | value   | default         | -0-W09-3    | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-24-DEFAULT-TEXT       | text    | default         | -0-W09-3    | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-25-DEFAULT-VALUE      | value   | default         | -W093       | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-25-DEFAULT-TEXT       | text    | default         | -W093       | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-26-DEFAULT-VALUE      | value   | default         | -W09-3      | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-26-DEFAULT-TEXT       | text    | default         | -W09-3      | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-27-DEFAULT-VALUE      | value   | default         | -W-3        | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-27-DEFAULT-TEXT       | text    | default         | -W-3        | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-28-DEFAULT-VALUE      | value   | default         | ---3        | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-COMPLETE-28-DEFAULT-TEXT       | text    | default         | ---3        | 2040-02-29 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-01-DEFAULT-VALUE     | value   | default         | 2040-02     | 2040-02-01 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-01-DEFAULT-TEXT      | text    | default         | 2040-02     | 2040-02-01 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-02-DEFAULT-VALUE     | value   | default         | 2040        | 2040-01-01 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-02-DEFAULT-TEXT      | text    | default         | 2040        | 2040-01-01 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-03-DEFAULT-VALUE     | value   | default         | 20          | 2000-01-01 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-03-DEFAULT-TEXT      | text    | default         | 20          | 2000-01-01 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-04-DEFAULT-VALUE     | value   | default         | -4002       | 2040-02-01 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-04-DEFAULT-TEXT      | text    | default         | -4002       | 2040-02-01 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-05-DEFAULT-VALUE     | value   | default         | -40-02      | 2040-02-01 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-05-DEFAULT-TEXT      | text    | default         | -40-02      | 2040-02-01 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-06-DEFAULT-VALUE     | value   | default         | -40         | 2040-01-01 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-06-DEFAULT-TEXT      | text    | default         | -40         | 2040-01-01 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-07-DEFAULT-VALUE     | value   | default         | --02        | 2040-02-01 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-07-DEFAULT-TEXT      | text    | default         | --02        | 2040-02-01 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-08-DEFAULT-VALUE     | value   | default         | 2040W09     | 2040-02-27 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-08-DEFAULT-TEXT      | text    | default         | 2040W09     | 2040-02-27 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-09-DEFAULT-VALUE     | value   | default         | 2040-W09    | 2040-02-27 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-09-DEFAULT-TEXT      | text    | default         | 2040-W09    | 2040-02-27 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-10-DEFAULT-VALUE     | value   | default         | 40W09       | 2040-02-27 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-10-DEFAULT-TEXT      | text    | default         | 40W09       | 2040-02-27 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-11-DEFAULT-VALUE     | value   | default         | 40-W09      | 2040-02-27 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-11-DEFAULT-TEXT      | text    | default         | 40-W09      | 2040-02-27 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-12-DEFAULT-VALUE     | value   | default         | -40W09      | 2040-02-27 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-12-DEFAULT-TEXT      | text    | default         | -40W09      | 2040-02-27 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-13-DEFAULT-VALUE     | value   | default         | -40-W09     | 2040-02-27 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-13-DEFAULT-TEXT      | text    | default         | -40-W09     | 2040-02-27 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-14-DEFAULT-VALUE     | value   | default         | -W09        | 2040-02-27 00:00:00 |
      | PARSE-ISO-DATE-TRUNCATED-14-DEFAULT-TEXT      | text    | default         | -W09        | 2040-02-27 00:00:00 |
      | PARSE-COMMON-NUMERIC-01-DEFAULT-VALUE         | value   | default         | 2/29        | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NUMERIC-01-DEFAULT-TEXT          | text    | default         | 2/29        | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NUMERIC-02-DEFAULT-VALUE         | value   | default         | 2/29/40     | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NUMERIC-02-DEFAULT-TEXT          | text    | default         | 2/29/40     | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NUMERIC-03-DEFAULT-VALUE         | value   | default         | 2/29/2040   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NUMERIC-03-DEFAULT-TEXT          | text    | default         | 2/29/2040   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NUMERIC-04-DEFAULT-VALUE         | value   | default         | 2040/2/29   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NUMERIC-04-DEFAULT-TEXT          | text    | default         | 2040/2/29   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NUMERIC-05-DEFAULT-VALUE         | value   | default         | 2040:02:29  | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NUMERIC-05-DEFAULT-TEXT          | text    | default         | 2040:02:29  | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-01-DEFAULT-VALUE | value   | default         | Feb/29      | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-01-DEFAULT-TEXT  | text    | default         | Feb/29      | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-02-DEFAULT-VALUE | value   | default         | Feb/29/40   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-02-DEFAULT-TEXT  | text    | default         | Feb/29/40   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-03-DEFAULT-VALUE | value   | default         | Feb/29/2040 | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-03-DEFAULT-TEXT  | text    | default         | Feb/29/2040 | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-04-DEFAULT-VALUE | value   | default         | 29/Feb      | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-04-DEFAULT-TEXT  | text    | default         | 29/Feb      | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-05-DEFAULT-VALUE | value   | default         | 29/Feb/40   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-05-DEFAULT-TEXT  | text    | default         | 29/Feb/40   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-06-DEFAULT-VALUE | value   | default         | 29/Feb/2040 | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-06-DEFAULT-TEXT  | text    | default         | 29/Feb/2040 | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-07-DEFAULT-VALUE | value   | default         | 2040/Feb/29 | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-07-DEFAULT-TEXT  | text    | default         | 2040/Feb/29 | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-08-DEFAULT-VALUE | value   | default         | Feb/29 40   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-08-DEFAULT-TEXT  | text    | default         | Feb/29 40   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-09-DEFAULT-VALUE | value   | default         | Feb/29 2040 | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-09-DEFAULT-TEXT  | text    | default         | Feb/29 2040 | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-10-DEFAULT-VALUE | value   | default         | 29/Feb 40   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-10-DEFAULT-TEXT  | text    | default         | 29/Feb 40   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-11-DEFAULT-VALUE | value   | default         | 29/Feb 2040 | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-11-DEFAULT-TEXT  | text    | default         | 29/Feb 2040 | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-12-DEFAULT-VALUE | value   | default         | 40 Feb/29   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-12-DEFAULT-TEXT  | text    | default         | 40 Feb/29   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-13-DEFAULT-VALUE | value   | default         | 2040 Feb/29 | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-13-DEFAULT-TEXT  | text    | default         | 2040 Feb/29 | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-14-DEFAULT-VALUE | value   | default         | 40 29/Feb   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-14-DEFAULT-TEXT  | text    | default         | 40 29/Feb   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-15-DEFAULT-VALUE | value   | default         | 2040 29/Feb | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-SEPARATED-15-DEFAULT-TEXT  | text    | default         | 2040 29/Feb | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-01-DEFAULT-VALUE    | value   | default         | Feb29       | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-01-DEFAULT-TEXT     | text    | default         | Feb29       | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-02-DEFAULT-VALUE    | value   | default         | Feb2940     | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-02-DEFAULT-TEXT     | text    | default         | Feb2940     | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-03-DEFAULT-VALUE    | value   | default         | Feb292040   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-03-DEFAULT-TEXT     | text    | default         | Feb292040   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-04-DEFAULT-VALUE    | value   | default         | 29Feb       | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-04-DEFAULT-TEXT     | text    | default         | 29Feb       | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-05-DEFAULT-VALUE    | value   | default         | 29Feb40     | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-05-DEFAULT-TEXT     | text    | default         | 29Feb40     | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-06-DEFAULT-VALUE    | value   | default         | 29Feb2040   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-06-DEFAULT-TEXT     | text    | default         | 29Feb2040   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-07-DEFAULT-VALUE    | value   | default         | 2040Feb29   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-07-DEFAULT-TEXT     | text    | default         | 2040Feb29   | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-08-DEFAULT-VALUE    | value   | default         | Feb29 40    | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-08-DEFAULT-TEXT     | text    | default         | Feb29 40    | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-09-DEFAULT-VALUE    | value   | default         | Feb29 2040  | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-09-DEFAULT-TEXT     | text    | default         | Feb29 2040  | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-10-DEFAULT-VALUE    | value   | default         | 29Feb 40    | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-10-DEFAULT-TEXT     | text    | default         | 29Feb 40    | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-11-DEFAULT-VALUE    | value   | default         | 29Feb 2040  | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-11-DEFAULT-TEXT     | text    | default         | 29Feb 2040  | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-13-DEFAULT-VALUE    | value   | default         | 2040 Feb29  | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-13-DEFAULT-TEXT     | text    | default         | 2040 Feb29  | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-14-DEFAULT-VALUE    | value   | default         | 40 29Feb    | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-14-DEFAULT-TEXT     | text    | default         | 40 29Feb    | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-15-DEFAULT-VALUE    | value   | default         | 2040 29Feb  | 2040-02-29 00:00:00 |
      | PARSE-COMMON-NAMED-JOINED-15-DEFAULT-TEXT     | text    | default         | 2040 29Feb  | 2040-02-29 00:00:00 |
      | PARSE-COMMON-MONTHYEAR-01-FIRST-VALUE         | value   | first           | Feb2040     | 2040-02-01 00:00:00 |
      | PARSE-COMMON-MONTHYEAR-01-FIRST-TEXT          | text    | first           | Feb2040     | 2040-02-01 00:00:00 |
      | PARSE-COMMON-MONTHYEAR-01-LAST-VALUE          | value   | last            | Feb2040     | 2040-02-29 23:59:59 |
      | PARSE-COMMON-MONTHYEAR-01-LAST-TEXT           | text    | last            | Feb2040     | 2040-02-29 23:59:59 |
      | PARSE-COMMON-MONTHYEAR-02-FIRST-VALUE         | value   | first           | 2040Feb     | 2040-02-01 00:00:00 |
      | PARSE-COMMON-MONTHYEAR-02-FIRST-TEXT          | text    | first           | 2040Feb     | 2040-02-01 00:00:00 |
      | PARSE-COMMON-MONTHYEAR-02-LAST-VALUE          | value   | last            | 2040Feb     | 2040-02-29 23:59:59 |
      | PARSE-COMMON-MONTHYEAR-02-LAST-TEXT           | text    | last            | 2040Feb     | 2040-02-29 23:59:59 |
      | PARSE-COMMON-MONTHYEAR-03-FIRST-VALUE         | value   | first           | Feb/2040    | 2040-02-01 00:00:00 |
      | PARSE-COMMON-MONTHYEAR-03-FIRST-TEXT          | text    | first           | Feb/2040    | 2040-02-01 00:00:00 |
      | PARSE-COMMON-MONTHYEAR-03-LAST-VALUE          | value   | last            | Feb/2040    | 2040-02-29 23:59:59 |
      | PARSE-COMMON-MONTHYEAR-03-LAST-TEXT           | text    | last            | Feb/2040    | 2040-02-29 23:59:59 |
      | PARSE-COMMON-MONTHYEAR-04-FIRST-VALUE         | value   | first           | 2040/Feb    | 2040-02-01 00:00:00 |
      | PARSE-COMMON-MONTHYEAR-04-FIRST-TEXT          | text    | first           | 2040/Feb    | 2040-02-01 00:00:00 |
      | PARSE-COMMON-MONTHYEAR-04-LAST-VALUE          | value   | last            | 2040/Feb    | 2040-02-29 23:59:59 |
      | PARSE-COMMON-MONTHYEAR-04-LAST-TEXT           | text    | last            | 2040/Feb    | 2040-02-29 23:59:59 |

  Scenario Outline: Reject date text for <case>
    Given date-parsing profile "<profile>"
    And the month-year interpretation setting is "<month-year mode>"
    When I interpret the complete text "<text>" as a date
    Then parsing rejects the text and returns no date value

    Examples:
      | case                                     | profile | month-year mode | text               |
      | PARSE-COMMON-MONTHYEAR-02-DISABLED-VALUE | value   | default         | 2040Feb            |
      | PARSE-COMMON-MONTHYEAR-02-DISABLED-TEXT  | text    | default         | 2040Feb            |
      | PARSE-COMMON-MONTHYEAR-03-DISABLED-VALUE | value   | default         | Feb/2040           |
      | PARSE-COMMON-MONTHYEAR-03-DISABLED-TEXT  | text    | default         | Feb/2040           |
      | PARSE-COMMON-MONTHYEAR-04-DISABLED-VALUE | value   | default         | 2040/Feb           |
      | PARSE-COMMON-MONTHYEAR-04-DISABLED-TEXT  | text    | default         | 2040/Feb           |
      | PARSE-INVALID-INVALID-LEAP-VALUE         | value   | default         | 2039-02-29         |
      | PARSE-INVALID-INVALID-LEAP-TEXT          | text    | default         | 2039-02-29         |
      | PARSE-INVALID-MONTH-ZERO-VALUE           | value   | default         | 2040-00-17         |
      | PARSE-INVALID-MONTH-ZERO-TEXT            | text    | default         | 2040-00-17         |
      | PARSE-INVALID-MONTH-HIGH-VALUE           | value   | default         | 2040-13-17         |
      | PARSE-INVALID-MONTH-HIGH-TEXT            | text    | default         | 2040-13-17         |
      | PARSE-INVALID-DAY-ZERO-VALUE             | value   | default         | 2040-02-00         |
      | PARSE-INVALID-DAY-ZERO-TEXT              | text    | default         | 2040-02-00         |
      | PARSE-INVALID-DAY-HIGH-VALUE             | value   | default         | 2040-02-30         |
      | PARSE-INVALID-DAY-HIGH-TEXT              | text    | default         | 2040-02-30         |
      | PARSE-INVALID-LEFTOVER-VALUE             | value   | default         | 2040-02-29 rubbish |
      | PARSE-INVALID-LEFTOVER-TEXT              | text    | default         | 2040-02-29 rubbish |
      | PARSE-INVALID-MIXED-DASHES-VALUE         | value   | default         | 2040-0229          |
      | PARSE-INVALID-MIXED-DASHES-TEXT          | text    | default         | 2040-0229          |

  Scenario Outline: Reject an explicitly empty text input for <case>
    Given date-parsing profile "<profile>"
    And the month-year interpretation setting is "<month-year mode>"
    When I interpret empty text as a date
    Then parsing rejects the text and returns no date value

    Examples:
      | case                      | profile | month-year mode |
      | PARSE-INVALID-EMPTY-VALUE | value   | default         |
      | PARSE-INVALID-EMPTY-TEXT  | text    | default         |
