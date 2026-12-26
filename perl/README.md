# Math::RiceMath::Datelogic

`Math::RiceMath::Datelogic` is a Perl distribution for date logic. It reads dates written in many
forms and languages, adds and subtracts intervals, finds the weekday of a date, counts business
days, and lists dates that repeat. It calls the C library of ricemath-datelogic through
`FFI::Platypus`. The package has no date logic of its own.

## Install from the source folder

You need Perl 5.16 or newer, the modules `FFI::Platypus` (version 2.00 or newer) and `Math::BigInt`,
a Rust toolchain, and `make`. Run these commands in the repository.

```sh
cargo build --release -p ricemath-datelogic-capi
cd perl
perl Makefile.PL
make
make test
make install
```

`Makefile.PL` copies the C library from `target/release` to the folder of the module. To use
another copy of the C library, set the variable `RM_DATELOGIC_LIBRARY` to its path before you run
`perl Makefile.PL` or your program. On macOS the library is `libricemath_datelogic_capi.dylib`. On
Windows it is `ricemath_datelogic_capi.dll`.

## Example

```perl
use strict;
use warnings;
use Math::RiceMath::Datelogic qw(:all);

my $today    = '2040-02-29T12:00:00Z';
my $settings = Math::RiceMath::Datelogic::Settings->new( language => 'en' );
my $date     = parse_parse_date_text( $settings, 'March 7 2040', $today );
print "$date\n";
print arithmetic_add_interval( $date, { months => 1 }, 2, 0 ), "\n";
print arithmetic_add_interval( $date, { days => 30 }, 0, 0 ), "\n";
print calendar_weekday( 2040, 2, 29 ), "\n";
eval { calendar_days_in_month( 2040, 13 ); 1 } or do {
    my $error = $@;
    print join( q{ }, $error->kind, $error->argument // 'none', $error->reason ), "\n";
};
```

## Output

```text
2040-03-07T00:00:00Z
2040-04-07T00:00:00Z
2040-04-06T00:00:00Z
3
error none set/invalid-arguments
```

## Values

- A date-time is an object of `Math::RiceMath::Datelogic::DateTime`. It has the accessors `year`,
  `month`, `day`, `hour`, `minute`, `second`, `offset_seconds` and `zone_index`. Make one with
  `Math::RiceMath::Datelogic::DateTime->new(year => 2040, month => 3, day => 7)`, or read ISO text
  with `Math::RiceMath::Datelogic::DateTime->parse('2040-03-07T16:05:09Z')`. The method `iso` gives
  the ISO text, and the object in a string is the ISO text. The library works in whole seconds.
- A function that takes a date-time also takes ISO text, for example `2040-03-07T16:05:09+02:00`.
- An interval is a hash reference with the keys `years`, `months`, `weeks`, `days`, `hours`,
  `minutes` and `seconds`. A key that you leave out is 0.
- A true or false result is 1 or 0. A list of integers goes in as an array reference.
- A function that needs the present time has the argument `now` or `today`. When you leave it out,
  or give `undef`, the package reads the clock of the system and uses it in UTC with whole seconds.
  Give the argument when you need the same result at each run.
- The argument `kind` of an interval is a number: 0 exact, 1 semi, 2 approximate, 3 estimated. The
  argument `subtract` is 0 to add and 1 to subtract. Use `interval_kind_from_name` and
  `arithmetic_calcmode_from_name` to get a number from a name.
- A function with more than one output gives a list.

## Settings

`Math::RiceMath::Datelogic::Settings->new(language => 'de', us_order => 1, holidays => {...},
working_day => [...])` makes the settings. Each key is optional. `language` is a language name.
`us_order` is true for month before day in a number date. `holidays` is a hash reference from an
ISO date to the name of the holiday. `working_day` is a pair of times as `HH:MM` text or as seconds
after midnight. Call `close` to free the settings at once. The end of the life of the object frees
them too. The objects that `recurrence_recurrence_new`, `date_set_datevalue_from_utc` and
`business_calendar_new` give work the same way.

## Errors

A call that the library rejects dies with an object of `Math::RiceMath::Datelogic::Error`. The
object has three methods, and the object in a string is a short text:

- `kind`: `error` when the library gives a typed error, `invalid-argument` when Perl cannot give
  the value to the library, and also `null-pointer`, `invalid-utf8`, `buffer-too-small`, `panic`,
  `closed` (a handle that you freed) and `library-not-found`.
- `argument`: the name of the argument that caused the error, or `undef` when no one argument did.
- `reason`: the code of the typed error, for example `parse/empty`, or a short word.

The process does not stop. Use `eval` to catch the error and call the next function.

## Functions

Each function has the name of its C function without the prefix `rm_datelogic_`. Import a function
by name, or import all of them with `:all`. The inputs are given in order; the outputs are the
result.

<!-- functions:start -->
<!-- functions:end -->

## Functions that this package does not have

Each of these Rust functions has no Perl function. The reason is given for each one.

<!-- unavailable:start -->
<!-- unavailable:end -->

## Release notes

- 0.1.0: first version. It has one Perl function for each function of the C library, the classes
  `Settings`, `DateTime` and `Error`, and the handles above.
