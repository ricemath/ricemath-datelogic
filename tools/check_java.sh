#!/usr/bin/env bash
# Gate step of the Java package: the generated files are current, javac (--release 22, -Xlint:all,
# -Werror) and javadoc (doclint) accept the sources, and the test programs of java/test/ pass
# (scenario replay, an invalid input for each function, the coverage test, four threads, the
# example of java/README.md).
# A missing required tool is an error, never a skip.
set -euo pipefail
export PATH="$HOME/.cargo/bin:$HOME/.local/bin:$PATH"
cd "$(dirname "$0")/.."
root="$PWD"
export CARGO_NET_OFFLINE=true
for tool in java javac javadoc python3; do
  command -v "$tool" >/dev/null || { echo "check_java: required tool '$tool' is missing" >&2; exit 1; }
done
version="$(javac -version 2>&1 | sed -E 's/[^0-9]*([0-9]+).*/\1/')"
[ "$version" -ge 22 ] || { echo "check_java: Java 22 or later is needed" >&2; exit 1; }
python3 tools/gen_java.py --check
cargo build --offline -q -p ricemath-datelogic-capi -p ricemath-datelogic --bin datelogic-adapter
case "$(uname -s)" in
  Darwin) lib=libricemath_datelogic_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) lib=ricemath_datelogic_capi.dll ;;
  *) lib=libricemath_datelogic_capi.so ;;
esac
work="$root/target/java-check"
python3 -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$work"
mkdir -p "$work/classes" "$work/test"
javac --release 22 -Xlint:all -Werror -d "$work/classes" java/src/com/ricemath/datelogic/*.java
javadoc -Xdoclint:all -Xwerror -quiet -d "$work/doc" -sourcepath java/src com.ricemath.datelogic
javac --release 22 -Xlint:all -Werror -cp "$work/classes" -d "$work/test" java/test/com/ricemath/datelogic/*.java
for t in ReplayTest CoverageTest ErrorsTest ThreadsTest ValuesTest ExampleTest; do
  java --enable-native-access=ALL-UNNAMED -Drepo="$root" -Dricemath.datelogic.library="$root/target/debug/$lib" \
    -cp "$work/classes:$work/test" "com.ricemath.datelogic.$t"
done
echo "check_java: sources, javadoc and tests passed"
