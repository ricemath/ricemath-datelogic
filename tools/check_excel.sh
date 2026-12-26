#!/usr/bin/env bash
# Gate step of the Excel (Office.js) package in excel/: the generated files are current, strict
# TypeScript compiles, eslint and prettier pass, and the Node tests pass (scenario replay, an invalid
# input for each function, the coverage test, the example of the user page).
# A missing required tool is an error, never a skip.
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
for tool in node tsc eslint prettier; do
  command -v "$tool" >/dev/null || { echo "check_excel: required tool '$tool' is missing" >&2; exit 1; }
done
node -e 'if (Number(process.versions.node.split(".")[0]) < 22) { console.error("check_excel: Node 22 is needed"); process.exit(1); }'
node tools/gen_excel.mjs --check
[ -f wasm/js/ricemath_datelogic_wasm.wasm ] || bash tools/build_wasm.sh
cargo build --offline -q --bin datelogic-adapter
(cd excel && tsc -p tsconfig.json)
(cd excel && eslint src)
(cd excel && prettier --check src package.json tsconfig.json eslint.config.mjs)
node --test excel/test/*.test.mjs
