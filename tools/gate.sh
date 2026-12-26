#!/usr/bin/env bash
# The gate: every check of the repository, with the scenarios of all finished tasks
# (tools/spec_enabled.sh).
# Run from anywhere: tools/gate.sh
# Offline on purpose: nothing here may reach the network. One exception: the first specification run
# on a computer installs pytest (spec/run.sh).
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
# Perl modules and tools (FFI::Platypus, Perl::Critic, perltidy, Test2::V0) are in the home folder.
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export PATH="$HOME/perl5/bin:$PATH"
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

step "Perl package: perlcritic, perltidy, prove, scenarios, page example"
bash tools/check_perl.sh

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline $J --workspace --no-deps

step "scenarios of the finished tasks"
tools/spec_enabled.sh

printf '\nGATE GREEN\n'
