#!/usr/bin/env bash
# Gate of the Ada crate: needed tools must exist (a missing tool is an error, never a skip),
# the tables must be current, all warnings are errors, and the AUnit tests must pass.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
cd "$(dirname "$0")"

need() { command -v "$1" >/dev/null 2>&1 || { echo "ada/gate.sh: required tool missing: $1" >&2; exit 1; }; }
need alr
need gnat
need gprbuild
need python3
gpr_path="${GPR_PROJECT_PATH:-}:/usr/share/gpr"
# AUnit may sit in the Alire cache of the user (found by search, nothing stored in a file).
for d in "$HOME"/.local/share/alire/builds/aunit_*/*/lib/gnat; do
  [ -f "$d/aunit.gpr" ] && gpr_path="$gpr_path:$d"
done
have_aunit=0
IFS=: read -ra dirs <<<"$gpr_path"
for d in "${dirs[@]}"; do [ -n "$d" ] && [ -f "$d/aunit.gpr" ] && have_aunit=1; done
if [ "$have_aunit" != 1 ]; then
  echo "ada/gate.sh: required library missing: AUnit (aunit.gpr)" >&2
  exit 1
fi
export GPR_PROJECT_PATH="$gpr_path"

python3 -I ../tools/gen_ada_tables.py --check

gprbuild -q -P tests/tests.gpr -p -j2
tests/bin/test_runner | tee /tmp/ada-test-$$.txt
if grep -q "FAIL\|ERROR" /tmp/ada-test-$$.txt; then rm -f /tmp/ada-test-$$.txt; echo "ada tests failed" >&2; exit 1; fi
rm -f /tmp/ada-test-$$.txt
echo "ADA GREEN"
