#!/usr/bin/env bash
# Gate step of the Python package: builds the C library and a wheel, installs the wheel in a new
# environment, and runs ruff, mypy --strict and the tests of python/tests/ against the installed
# wheel (they include the example of python/README.md).
# A missing tool is an error, never a skip.
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
# User-level installs (pip --user) are in this folder; it is not always in PATH.
PATH="$PATH:$HOME/.local/bin"
for tool in python3 ruff mypy; do
  command -v "$tool" >/dev/null || { echo "check_python: missing tool: $tool" >&2; exit 1; }
done
python3 -c "import setuptools, wheel, venv" 2>/dev/null \
  || { echo "check_python: missing python modules setuptools, wheel, venv" >&2; exit 1; }
python3 tools/gen_python.py --check

cargo build --offline -p ricemath-datelogic-capi -p ricemath-datelogic
work="$root/target/python-check"
python3 -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$work"
mkdir -p "$work"
python3 -c 'import shutil, sys; shutil.copytree(sys.argv[1], sys.argv[2], ignore=shutil.ignore_patterns("tests", "__pycache__"))' \
  python "$work/python"
case "$(uname -s)" in
  Darwin) lib=libricemath_datelogic_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) lib=ricemath_datelogic_capi.dll ;;
  *) lib=libricemath_datelogic_capi.so ;;
esac
cp "target/debug/$lib" "$work/python/src/pyrmathdatelogic/$lib"
(cd "$work/python" && python3 -m pip wheel --quiet --no-deps --no-build-isolation --wheel-dir "$work/wheel" .)
python3 -m venv "$work/venv"
"$work/venv/bin/python" -m pip install --quiet --no-index --no-deps "$work"/wheel/pyrmathdatelogic-*.whl

RUFF="ruff --isolated"; RUFF_ARGS="--line-length 110 --target-version py39"
$RUFF check $RUFF_ARGS --select E,F,I,W,B,UP --ignore E501 --extend-exclude python/src/pyrmathdatelogic/_functions.py python tools/gen_python.py
$RUFF format $RUFF_ARGS --check --extend-exclude python/src/pyrmathdatelogic/_functions.py python tools/gen_python.py
mypy --strict --python-executable "$work/venv/bin/python" -p pyrmathdatelogic

# The tests run in the new environment, against the installed wheel and not the source folder.
(cd "$work" && PYRM_REPO="$root" "$work/venv/bin/python" -I -m unittest discover -s "$root/python/tests" -t "$root/python/tests")
echo "check_python: wheel, ruff, mypy and tests passed"
