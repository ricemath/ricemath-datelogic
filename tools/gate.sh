#!/usr/bin/env bash
# The gate: every check of the repository, with the scenarios of all finished tasks
# (tools/spec_enabled.sh).
# Run from anywhere: tools/gate.sh
# Offline on purpose: nothing here may reach the network. One exception: the first specification run
# on a computer installs pytest (spec/run.sh).
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$PATH"
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j ${GATE_JOBS:-2}"

step() { printf '\n== %s\n' "$*"; }

step "cargo fmt --check"
cargo fmt --all --check

step "language surface table, C header, and workflow lines"
python3 tools/check_language_surface.py
python3 tools/gen_capi.py --check
python3 tools/check_workflow_lines.py

step "sources and methods register"
python3 -I tools/bibliography.py --check

step "cargo clippy -D warnings"
cargo clippy --offline $J --workspace --all-targets -- -D warnings

step "cargo test"
cargo test --offline $J --workspace

step "C library: example program and page docs/c-api.md"
bash tools/check_c_api.sh

step "Python package: wheel, ruff, mypy --strict, scenarios, page example"
bash tools/check_python.sh

step "JavaScript and TypeScript package: module, declarations, scenario replay, user page example"
bash tools/check_wasm.sh

step "Excel (Office.js) package: generated files, strict TypeScript, eslint, scenario replay, user page example"
bash tools/check_excel.sh

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline $J --workspace --no-deps

step "scenarios of the finished tasks"
tools/spec_enabled.sh

step "Ada crate: tables, warnings as errors, AUnit tests"
bash ada/gate.sh

printf '\nGATE GREEN\n'
