#!/usr/bin/env bash
# Quick check while working: the Rust tests only (no clippy, no doc).
set -euo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
cargo test --offline -j 4 --workspace
