#!/usr/bin/env bash
# Gate step of the JavaScript and TypeScript package: the generated files are current, the module
# builds, TypeScript (strict) checks the declarations, and the Node tests pass (scenario replay,
# an invalid input for each function, the coverage test, the example of the user page).
# A missing required tool is an error, never a skip.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
for tool in node tsc; do
  command -v "$tool" >/dev/null || { echo "check_wasm: required tool '$tool' is missing" >&2; exit 1; }
done
node -e 'if (Number(process.versions.node.split(".")[0]) < 22) { console.error("check_wasm: Node 22 is needed"); process.exit(1); }'
python3 tools/gen_wasm.py --check
bash tools/build_wasm.sh
cargo build --offline -q --bin datelogic-adapter
(cd wasm/js && tsc -p tsconfig.json)
node --test wasm/js/test/*.test.mjs
