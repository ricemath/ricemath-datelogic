#!/usr/bin/env bash
# Gate step of the Excel add-in in excel-xll/: the generated files are current, the add-in builds for
# Windows with the mingw cross compiler, the exports and the registration text are checked, and the
# host test program (the same core code) runs the Node tests (scenario replay, an invalid input for
# each function, the coverage test, the example of the user page).
# A missing required tool is an error, never a skip.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
CC_WIN=x86_64-w64-mingw32-gcc
for tool in cc node python3 "$CC_WIN" x86_64-w64-mingw32-objdump strings; do
  command -v "$tool" >/dev/null || { echo "check_xll: required tool '$tool' is missing" >&2; exit 1; }
done
rustup target list --installed | grep -qx x86_64-pc-windows-gnu \
  || { echo "check_xll: the Rust target x86_64-pc-windows-gnu is missing" >&2; exit 1; }
python3 tools/gen_xll.py --check

dir="${CARGO_TARGET_DIR:-target}"
out="$dir/xll"
mkdir -p "$out"
cargo build --offline -q -p ricemath-datelogic-capi
cargo build --offline -q -p ricemath-datelogic-capi --target x86_64-pc-windows-gnu
cargo build --offline -q --bin datelogic-adapter

FLAGS="-Wall -Wextra -Werror -Icapi/include -Iexcel-xll/src"
cc $FLAGS excel-xll/src/xlcore.c excel-xll/src/udf_gen.c excel-xll/tests/host.c \
  "$dir/debug/libricemath_datelogic_capi.a" -lpthread -ldl -lm -o "$out/host"
"$CC_WIN" $FLAGS -shared -o "$out/datelogic.xll" excel-xll/src/xll.c excel-xll/src/xlcore.c \
  excel-xll/src/udf_gen.c excel-xll/src/udf_export.c \
  "$dir/x86_64-pc-windows-gnu/debug/libricemath_datelogic_capi.a" \
  -lsynchronization -lws2_32 -luserenv -lntdll -lbcrypt -ladvapi32 -lkernel32 -lole32 -static-libgcc

# Exports: the add-in entries and one function for each row of the list.
x86_64-w64-mingw32-objdump -p "$out/datelogic.xll" > "$out/exports.txt"
ids="$(sed -n 's/^UDF(\([a-z0-9_]*\),.*/\1/p' excel-xll/src/udf_list.h)"
for e in xlAutoOpen xlAutoClose xlAutoAdd xlAutoRemove xlAutoFree12 $(printf 'dl_%s\n' $ids); do
  grep -qw "$e" "$out/exports.txt" || { echo "check_xll: export missing in the DLL: $e" >&2; exit 1; }
done
# Registration text: the name of each function is in the DLL, with the type text of its arguments.
strings "$out/datelogic.xll" > "$out/strings.txt"
for id in $ids; do
  grep -q "DATELOGIC.$id" "$out/strings.txt" || { echo "check_xll: registration text missing: $id" >&2; exit 1; }
done

XLL_HOST="$PWD/$out/host" BDD_ADAPTER="$PWD/$dir/debug/datelogic-adapter" node --test excel-xll/tests/*.test.mjs
echo "check_xll: DLL, exports, registration text and tests passed"
