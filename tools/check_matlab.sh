#!/usr/bin/env bash
# Gate step of the MATLAB / GNU Octave package: builds the C library and the MEX gateway in a new
# folder, then runs the tests of matlab/tests/ in GNU Octave against that copy (they include the
# example of matlab/README.md). A missing tool is an error, never a skip.
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
for tool in python3 octave-cli mkoctfile; do
  command -v "$tool" >/dev/null || { echo "check_matlab: missing tool: $tool" >&2; exit 1; }
done
python3 tools/gen_matlab.py --check

cargo build --offline -p ricemath-datelogic-capi -p ricemath-datelogic
work="$root/target/matlab-check"
python3 -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$work"
mkdir -p "$work"
python3 -c 'import shutil, sys; shutil.copytree(sys.argv[1], sys.argv[2], ignore=shutil.ignore_patterns("tests"))' \
  matlab "$work/matlab"
(cd "$work/matlab" && mkoctfile --mex -I"$root/capi/include" -Igenerated -L"$root/target/debug" \
  -lricemath_datelogic_capi -Wl,-rpath,"$root/target/debug" -o ricemath_datelogic_mex src/ricemath_datelogic_mex.c)

# The tests run against the copy with the built gateway, and read the repository pages in place.
(cd "$work" && MATLAB_REPO="$root" MATLAB_PACKAGE="$work/matlab" \
  octave-cli --no-gui --norc --eval "addpath('$root/matlab/tests'); run_tests()")
echo "check_matlab: gateway built and tests passed"
