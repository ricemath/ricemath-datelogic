#!/usr/bin/env bash
# Run the scenarios of the finished tasks. The gate calls this program.
# Usage: tools/spec_enabled.sh             every task that has a file in tools/spec-enabled/
#        tools/spec_enabled.sh DL-02 ...   only these tasks, finished or not
#
# tools/spec-selections/TASK.txt holds the number of scenarios and the arguments of spec/run.sh,
# one argument on each line. A task passes when exactly that number of scenarios passes, so a
# scenario that is skipped or not selected is a failure.
set -euo pipefail
cd "$(dirname "$0")/.."
export BDD_JOBS="${BDD_JOBS:-4}"

if [ "$#" -eq 0 ]; then
  for file in tools/spec-enabled/DL-*.txt; do
    [ -e "$file" ] && set -- "$@" "$(basename "$file" .txt)"
  done
fi
if [ "$#" -eq 0 ]; then
  echo "no finished task has scenarios"
  exit 0
fi

# Scenarios that the owner marked @undecided in docs/DIFFERENCES.md and that the gate does not
# run yet: one pytest node id for each task. The expected number falls by the number of ids.
declare -A undecided=(
  [DL-19]='test_arithmetic.py::test_convert_every_field_of_text_to_kind[estimated-1:2:3:4:5:6:7 business-1:2:3:4:5:6:6-business]'
  [DL-39]='test_scripted_cases.py::test_scrari007_business_month_and_week_found_after_several_steps'
  [DL-63]='test_reading_more.py::test_dg2par004_reading_20410101_0400_est'
)

log="$(mktemp)"
trap 'rm -f "$log"' EXIT
failed=()
for task in "$@"; do
  selection="tools/spec-selections/$task.txt"
  if [ ! -f "$selection" ]; then
    echo "$task: no file $selection" >&2
    exit 1
  fi
  expected="$(sed -n 's/^# scenarios: //p' "$selection")"
  mapfile -t arguments < <(sed '/^#/d' "$selection")
  status=0
  if [ -n "${undecided[$task]:-}" ]; then
    expected=$((expected - 1))
    arguments+=(--deselect "${undecided[$task]}")
  fi
  timeout 600 spec/run.sh -q --disable-warnings --tb=short --durations=5 "${arguments[@]}" >"$log" 2>&1 || status=$?
  if [ "$status" -eq 124 ]; then
    tail -n 20 "$log"
    echo "$task: time limit of 600 seconds passed"
  fi
  if [ "$status" -eq 127 ]; then
    cat "$log" >&2
    exit 127
  fi
  passed="$(tail -n 1 "$log" | grep -oE '[0-9]+ passed' | cut -d' ' -f1 || true)"
  if [ "$status" -eq 0 ] && [ "${passed:-0}" = "$expected" ]; then
    echo "$task: $passed scenarios pass"
  else
    tail -n 60 "$log"
    echo "$task: ${passed:-0} of $expected scenarios pass (exit $status)"
    failed+=("$task")
  fi
done
if [ "${#failed[@]}" -ne 0 ]; then
  echo "FAILED tasks: ${failed[*]}" >&2
  exit 1
fi
