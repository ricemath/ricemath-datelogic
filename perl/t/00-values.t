use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Datelogic qw(:all);

my $DT = 'Math::RiceMath::Datelogic::DateTime';

# The value class: accessors and ISO text.
my $day = $DT->new(year => 2040, month => 3, day => 7, hour => 16, minute => 5, second => 9);
is([$day->year, $day->month, $day->day, $day->hour, $day->minute, $day->second], [2040, 3, 7, 16, 5, 9], 'accessors');
is($day->iso,                                                                    '2040-03-07T16:05:09Z', 'ISO text');
is("$day",                                                  $day->iso,              'text of the object is the ISO text');
is($DT->parse('2040-03-07T16:05:09+02:00')->offset_seconds, 7200,                   'parse an offset');
is($DT->parse('2040-03-07')->iso,                           '2040-03-07T00:00:00Z', 'parse a date');
ok(dies { $DT->parse('March') }, 'parse rejects text that is not ISO');

# Calls with values.
is(calendar_epoch_seconds($day),                          2214749109,             'epoch seconds of a value');
is(calendar_epoch_seconds('2040-03-07T16:05:09Z'),        2214749109,             'ISO text is a valid input');
is(calendar_civil_from_epoch(2214749109)->iso,            $day->iso,              'a value comes back');
is(arithmetic_add_interval($day, {days => 1}, 0, 0)->iso, '2040-03-08T16:05:09Z', 'add an interval');
ok(calendar_is_leap_year(2040) == 1, 'a true value is 1');
ok(calendar_is_leap_year(2041) == 0, 'a false value is 0');

# Settings in the way of Perl, and the clock of the system when the present time is left out.
my $settings = Math::RiceMath::Datelogic::Settings->new(
    language    => 'en',
    us_order    => 1,
    holidays    => {'2040-12-25' => 'Christmas'},
    working_day => ['08:00', '17:00'],
);
my $date = parse_parse_date_text($settings, 'March 7');
my $year = (gmtime)[5] + 1900;
is($date->year,                                                                   $year,                  'the year of the system clock');
is(parse_parse_date_text($settings, 'March 7 2040', '2040-02-29T12:00:00Z')->iso, '2040-03-07T00:00:00Z', 'the given time');
my $calendar = business_calendar_new($settings, '2040-02-29T12:00:00Z');
ok(business_calendar_is_working_day($calendar,  [2040, 3,  7]),  'a working day');
ok(!business_calendar_is_working_day($calendar, [2040, 12, 25]), 'the holiday is not a working day');
ok(dies { Math::RiceMath::Datelogic::Settings->new(working_day => ['x', 'y']) }, 'a bad working day');
done_testing;
