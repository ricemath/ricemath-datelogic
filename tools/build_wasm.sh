#!/usr/bin/env bash
# Build the WebAssembly module and copy it to wasm/js/ (the folder of the package).
# A missing tool is an error, never a skip.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
if ! rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
  echo "build_wasm: the Rust target wasm32-unknown-unknown is missing" >&2
  exit 1
fi
cargo build --offline -q --release --target wasm32-unknown-unknown -p ricemath-datelogic-wasm
dir="${CARGO_TARGET_DIR:-target}"
cp "$dir/wasm32-unknown-unknown/release/ricemath_datelogic_wasm.wasm" wasm/js/ricemath_datelogic_wasm.wasm
