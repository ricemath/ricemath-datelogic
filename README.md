# ricemath-datelogic

Date logic in Rust. The library reads dates that people write, and it does calculations with them.

- **Read dates.** It reads ISO dates, dates with month names, and phrases such as `tomorrow` or
  `last day of February 2040`. It reads them in 16 languages.
- **Write dates.** It writes a date with a pattern, for example `%A %d %B %Y`.
- **Calculate.** It adds an interval to a date, and it finds the interval between two dates.
- **Repeat.** It lists dates that repeat, for example the fourth Thursday of each November.
- **Time zones.** It converts a time from one zone to another. It knows the hours that a zone skips
  or repeats.
- **Business days.** It counts business days with your work week, your work hours and your holidays.

The library has no dependencies and no unsafe code. It is also available from C (`capi/`, see
[`docs/c-api.md`](docs/c-api.md)) and from Python (`python/`, see [`python/README.md`](python/README.md)).

## Status

Version 0.1.0 is in preparation, and the crate is not on crates.io. These functions are available
now: reading dates (ISO forms, patterns, text phrases in 16 languages), writing dates, adding and
comparing intervals, business days and daylight saving, recurrences, time zone conversion, events,
and the one-call functions. The scenario families of tasks up to DL-39 pass.

```rust
use ricemath_datelogic::parse::parse_iso_date;
use ricemath_datelogic::settings::ShortYearRule;

let date = parse_iso_date("2040-W09-3", [2040, 2, 28], ShortYearRule::Window(89));
assert_eq!(date, Ok([2040, 2, 29]));
```

The test `tests/readme_example.rs` runs this example.

## What you can expect

The folder [`spec/`](spec/) describes the behaviour in examples. Each example has an input and the
correct result:

```text
Scenario: Move a civil date by calendar days
  2040-02-28 plus 2 days is 2040-03-01
```

There are 5496 examples. Known limits and open decisions are in
[`docs/DIFFERENCES.md`](docs/DIFFERENCES.md).

- Dates are in the Gregorian calendar, from year 0001 to year 9999.
- The time zone rules come from the IANA time zone database.
- A date that does not exist, such as February 30, is an error. The library does not change it to a
  different date.

## Run the examples

You need Rust 1.85 or later, Python 3.10 or later, and [`uv`](https://docs.astral.sh/uv/).

```sh
cargo build
spec/run.sh
```

The examples fail until the functions are available.

## JavaScript and TypeScript

The workspace crate `ricemath-datelogic-wasm` in `wasm/` compiles the C library to WebAssembly. The
package `@ricemath/datelogic` in `wasm/js/` carries all its functions to JavaScript and TypeScript
(Node 22). The user page is [wasm/js/README.md](wasm/js/README.md).

## Excel add-in

The folder `excel-xll/` has an Excel add-in (XLL) over the static C library. It has the scalar functions
of the library as sheet functions `DATELOGIC.*`. A date is an Excel date number. The user page is
[excel-xll/README.md](excel-xll/README.md). The step `tools/check_xll.sh` builds it for Windows with the
mingw cross compiler.

## C library

The workspace crate `ricemath-datelogic-capi` in `capi/` is a C library. Its header is
`capi/include/ricemath_datelogic.h`. [docs/c-api.md](docs/c-api.md) has the build steps, one
complete example with its output, how to read an error, and each function.

## Licence

You can use this library under the MIT licence ([LICENSE-MIT](LICENSE-MIT)) or the Apache License 2.0
([LICENSE-APACHE](LICENSE-APACHE)). You choose.

<!-- bibliography:start -->
Sources and methods: 215 of 310 public functions are complete in the register; 95 are in the gap list. See [docs/pages/bibliography.md](docs/pages/bibliography.md).
<!-- bibliography:end -->
