#!/usr/bin/env bash
# Gate step: build the C library, compile capi/tests/example.c with -Wall -Wextra -Werror, run it,
# and compare the code and the output with docs/c-api.md. Every function of the header must be on the page.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
PAGE=docs/c-api.md
HEADER=capi/include/ricemath_datelogic.h
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

cargo build --offline -q -p ricemath-datelogic-capi
dir="${CARGO_TARGET_DIR:-target}"
cc -Wall -Wextra -Werror -Icapi/include capi/tests/example.c "$dir/debug/libricemath_datelogic_capi.a" \
  -lpthread -ldl -lm -o "$tmp/example"
"$tmp/example" > "$tmp/out.txt"

# The first fenced block after a heading.
block() { awk -v h="## $1" '$0==h{f=1;next} f&&/^```/{if(n++){exit} next} f&&n' "$PAGE"; }
block Example > "$tmp/page.c"
block Output > "$tmp/page.out"
if ! cmp -s "$tmp/page.c" capi/tests/example.c; then
  echo "check_c_api: the example block of $PAGE differs from capi/tests/example.c" >&2
  diff "$tmp/page.c" capi/tests/example.c | head >&2 || true
  exit 1
fi
if ! cmp -s "$tmp/page.out" "$tmp/out.txt"; then
  echo "check_c_api: the output block of $PAGE differs from the program output" >&2
  diff "$tmp/page.out" "$tmp/out.txt" | head >&2 || true
  exit 1
fi

missing=0
for name in $(grep -o '^int32_t rm_datelogic_[a-z0-9_]*' "$HEADER" | cut -d' ' -f2); do
  if ! grep -q "\`$name\`" "$PAGE"; then
    echo "check_c_api: missing on $PAGE: $name" >&2
    missing=1
  fi
done
[ "$missing" = 0 ] || exit 1
echo "C API page: example, output and $(grep -c '^int32_t rm_datelogic_' "$HEADER") functions match"
