#!/usr/bin/env bash
# Gate step of the Fortran package: builds the C library, checks that fortran/ is current, builds the
# module with `gfortran -std=f2018 -Wall -Wextra -Werror`, runs the tests of fortran/test/ (scenario replay,
# coverage of docs/language-surface.md, one invalid input for each function), and runs the example of
# fortran/README.md and compares its output with the page.
# A missing tool is an error, never a skip.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
cd "$(dirname "$0")/.."
root="$PWD"
for tool in gfortran fpm python3 cargo; do
  command -v "$tool" >/dev/null || { echo "check_fortran: missing tool: $tool" >&2; exit 1; }
done
python3 tools/gen_fortran.py --check

cargo build --offline -q -p ricemath-datelogic-capi -p ricemath-datelogic
dir="${CARGO_TARGET_DIR:-$root/target}/debug"
work="$root/target/fortran-check"
mkdir -p "$work"
python3 tools/fortran_scenarios.py "$work/scenarios.txt"

flags="-std=f2018 -Wall -Wextra -Werror"
link="-L$dir -Wl,-rpath,$dir"
cd fortran
RM_SCENARIOS="$work/scenarios.txt" fpm test --flag "$flags" --link-flag "$link"
fpm run --example example --flag "$flags" --link-flag "$link" > "$work/out.txt"

# The first fenced block after a heading.
block() { awk -v h="## $1" '$0==h{f=1;next} f&&/^```/{if(n++){exit} next} f&&n' README.md; }
block Example > "$work/page.f90"
block Output > "$work/page.out"
if ! cmp -s "$work/page.f90" example/example.f90; then
  echo "check_fortran: the example block of fortran/README.md differs from fortran/example/example.f90" >&2
  diff "$work/page.f90" example/example.f90 | head >&2 || true
  exit 1
fi
if ! cmp -s "$work/page.out" "$work/out.txt"; then
  echo "check_fortran: the output block of fortran/README.md differs from the program output" >&2
  diff "$work/page.out" "$work/out.txt" | head >&2 || true
  exit 1
fi
echo "check_fortran: module, tests and the example of the page passed"
