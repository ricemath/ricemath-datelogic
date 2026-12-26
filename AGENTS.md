# AGENTS.md: rules for every agent and person who works in this repository

Read this file first, then `spec/PROTOCOL.md`, then your task in `docs/ROWS.md`.

## 1. Sources (the most important rule)

1. Implement from `spec/` only. The scenarios and the protocol say what the library does.
2. Do not search for, open, run or copy the source code, the tests or the documentation of any other
   date library, in any language. This is also true for packages on your computer.
3. Do not try to find out which system the scenarios describe. If you know or suspect it, do not use
   that knowledge and do not write it in this repository.
4. If you read such source code in this session or before, do not write code here. Tell the person
   who gave you the task.
5. Time zone data comes only from the IANA time zone database, release 2026c. The files are in
   `data/tzdb-2026c/`. Do not use the zone files of the computer: they can have a different release.
   The file format is in RFC 9636, and the source format is in the `zic` manual of that release.
6. Words of languages (months, weekdays, relative words, number words) come only from independent
   public sources, first the Unicode CLDR, and from the text of the scenarios. Record each source and
   its licence in `docs/SOURCES.md`. The CLDR files of the 16 languages are in `data/cldr-49.1.0/`.
7. You can use public algorithms from books, papers and open source works, for example the known
   algorithms for the Gregorian calendar. Name them in a comment. Owner decision of 2026-12-25. Use
   only public academic papers, government publications, and open source works whose licence fits
   MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a
   copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and
   number to a source that was read; a number from memory is not a source. A free paper gives us the
   formula, not the right to copy its text, tables or figures. Write "the formula is published in
   ...", never that a paper makes a work public domain.
8. Work without the network. The data that a task needs is in `data/`. Do not change `data/`.

## 2. Specification

1. Do not change `spec/` in an implementation task. If a scenario looks wrong, or if two scenarios
   do not agree, stop and report it. Give the feature file and the case id.
   One exception: a task that has a patch in `tools/spec-changes/` applies exactly that patch.
2. Scenarios with the tag `@undecided` are also mandatory. `docs/DIFFERENCES.md` tells why they are
   open.
3. Do not write code that knows a case. No lookup from a test input to a test result.
4. When the scenarios do not define a behaviour, select the simple and strict one: reject the input.
   Write the decision in the documentation of the function.

## 3. Code

1. A new public function comes with its entry in `docs/bibliography/functions.toml` and its section
   in `docs/methods/`. `tools/bibliography.py --check` (run by the gate) fails without them.
1. The logic is in the library (`src/`). The adapter (`src/bin/`) only translates JSON to calls of
   public functions, and results to JSON.
2. No dependencies, no unsafe code, no global state. The clock and the environment are arguments.
3. No function panics on any input. An error has a type and a code (`spec/PROTOCOL.md`, section 1.6).
4. Use the Rust API Guidelines, `rustfmt` and `clippy`. Every public item has documentation.
5. Do not edit generated data files by hand. Change the generator and run it again.
6. Code and comments name no build box and no development branch.

## 4. Checks

| Command | Purpose |
| --- | --- |
| `tools/test.sh` | Rust tests, fast |
| `tools/gate.sh` | Format, lints, tests, documentation and the scenarios of all finished tasks. It must be green before you finish. |
| `tools/check_c_api.sh` | Gate step of the C library: it compiles `capi/tests/example.c` with `-Wall -Wextra -Werror`, runs it, and compares the code, the output and the function names with `docs/c-api.md`. |
| `tools/check_wasm.sh` | Gate step of the JavaScript and TypeScript package in `wasm/`: it builds the module, checks the declarations with `tsc` (strict) and runs the Node tests. After a change of the C header, run `python3 tools/gen_wasm.py`. |
| `tools/check_perl.sh` | Gate step of the Perl package in `perl/` (`Math::RiceMath::Datelogic`, `FFI::Platypus` over the C library): it runs `perlcritic` and `perltidy` with the files of `perl/`, and `prove` on `perl/t/`. The Perl tools are in `$HOME/perl5`; the gate sets `PERL5LIB` and `PATH` for them. A missing tool or module is an error. `perl/lib/Math/RiceMath/Datelogic/Functions.pm` and the function list of `perl/README.md` are written by `tools/gen_perl.py`; do not edit them by hand. |
| `tools/spec_enabled.sh DL-24` | The scenarios of one task, finished or not |
| `cargo build && spec/run.sh` | All scenarios with the adapter of this repository |
| `spec/run.sh test_calendar.py` | One family |
| `spec/run.sh --only 'parsing/edges.feature' -k holiday` | One feature file, and a part of it |

`BDD_JOBS` sets the number of parallel processes. `BDD_ADAPTER` selects a different adapter command.
An operation without an implementation answers `not-implemented`, and its scenarios fail. Do not
mark them as skipped.

### Finished tasks

The gate runs the scenarios of each task that has a file in `tools/spec-enabled/`. When all scenarios
of your task pass, add the file of your task, for example `tools/spec-enabled/DL-24.txt`, with one
line: the task number. Add only the file of your task, and do not remove or change the file of a
different task. Do not change `tools/spec-selections/`, `tools/spec_enabled.sh` or `tools/gate.sh`.

This repository has Python for the specification run, for data generators in `tools/`, and for the
package in `python/` (`pyrmathdatelogic`, over the C library). Do not write other Python tests or
feature files. Your own tests are Rust tests. The tests of `python/tests/` use `unittest`, run
against the built wheel (`tools/check_python.sh`), and need `ruff` and `mypy`: a missing tool is an
error. `python/src/pyrmathdatelogic/_functions.py` and the function list of `python/README.md` are
written by `tools/gen_python.py`; do not edit them by hand.

## 5. Where things are

| Path | Content |
| --- | --- |
| `spec/features/` | The scenarios, one folder for each family |
| `spec/PROTOCOL.md` | The adapter protocol: operations, requests and results |
| `spec/steps/`, `spec/support/` | The Python code that sends the requests and compares the results |
| `docs/ROWS.md` | The tasks and their order |
| `docs/DIFFERENCES.md` | Changed expectations and open decisions |
| `src/` | The library |
| `src/bin/datelogic-adapter.rs` | The adapter program |
| `data/` | Zone data and language data from public sources |
| `docs/SOURCES.md` | The sources and their licences |
| `tools/spec-selections/` | The scenarios of each task (fixed) |
| `tools/spec-enabled/` | One file for each finished task |
| `tools/` | Checks |

Do not publish the crate.
