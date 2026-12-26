#!/usr/bin/env bash
# Gate step of the COBOL package: builds the C library, compiles the programs of cobol/tests/ with
# cobc -Wall -fstatic-call, runs them (the scenario replay, the known values, one rejected input for
# each function) and compares the example and its output with cobol/README.md.
# A missing tool is an error, never a skip.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
for tool in cobc cc python3; do
  command -v "$tool" >/dev/null || { echo "check_cobol: missing tool: $tool" >&2; exit 1; }
done
python3 -I tools/gen_cobol.py --check

cargo build --offline -q -p ricemath-datelogic-capi -p ricemath-datelogic
dir="${CARGO_TARGET_DIR:-target}"
work="$dir/cobol-check"
mkdir -p "$work"
PAGE=cobol/README.md

for src in cobol/tests/*.cob; do
  name="$(basename "$src" .cob)"
  cobc -x -Wall -Werror -fstatic-call -I cobol/copy -o "$work/$name" "$src" \
    "$dir/debug/libricemath_datelogic_capi.a" -lpthread -ldl -lm
done

python3 -I tools/cobol_replay_data.py "$work/replay.dat"
"$work/t_replay" "$work/replay.dat"
"$work/t_functions"
"$work/t_invalid"
"$work/example" > "$work/example.out"

# The first fenced block after a heading.
block() { awk -v h="## $1" '$0==h{f=1;next} f&&/^```/{if(n++){exit} next} f&&n' "$PAGE"; }
block Example > "$work/page.cob"
block Output > "$work/page.out"
cmp -s "$work/page.cob" cobol/tests/example.cob \
  || { echo "check_cobol: the example block of $PAGE differs from cobol/tests/example.cob" >&2; exit 1; }
cmp -s "$work/page.out" "$work/example.out" \
  || { echo "check_cobol: the output block of $PAGE differs from the program output" >&2; diff "$work/page.out" "$work/example.out" >&2 || true; exit 1; }
echo "check_cobol: programs, scenario replay and page example passed"
