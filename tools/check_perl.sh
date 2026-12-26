#!/usr/bin/env bash
# Gate step of the Perl package in perl/: it builds the C library, checks the generated table,
# runs perlcritic and perltidy with the configuration files of perl/, and runs the tests with prove
# (scenario replay, errors, coverage of docs/language-surface.md, example of perl/README.md).
# A missing tool or module is an error, never a skip.
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export PATH="$HOME/perl5/bin:$PATH"
for tool in perl prove perlcritic perltidy python3; do
  command -v "$tool" >/dev/null || { echo "check_perl: missing tool: $tool" >&2; exit 1; }
done
for module in FFI::Platypus Test2::V0 Math::BigInt JSON::PP; do
  perl "-M$module" -e1 2>/dev/null || { echo "check_perl: missing Perl module: $module" >&2; exit 1; }
done
python3 tools/gen_perl.py --check

cargo build --offline -p ricemath-datelogic-capi -p ricemath-datelogic
case "$(uname -s)" in
  Darwin) lib=libricemath_datelogic_capi.dylib ;;
  MINGW*|MSYS*|CYGWIN*) lib=ricemath_datelogic_capi.dll ;;
  *) lib=libricemath_datelogic_capi.so ;;
esac
export RM_DATELOGIC_LIBRARY="$root/target/debug/$lib"

# The table written by tools/gen_perl.py is not formatted by hand, so perltidy skips it.
perlcritic --profile perl/.perlcriticrc perl/lib perl/t/lib perl/Makefile.PL
# A test script is not a module: it has no package and no final 1.
perlcritic --profile perl/.perlcriticrc --exclude RequireExplicitPackage --exclude RequireEndWithOne perl/t/*.t
for file in perl/Makefile.PL perl/lib/Math/RiceMath/Datelogic.pm perl/lib/Math/RiceMath/Datelogic/Error.pm \
  perl/lib/Math/RiceMath/Datelogic/DateTime.pm perl/lib/Math/RiceMath/Datelogic/Handle.pm \
  perl/lib/Math/RiceMath/Datelogic/Settings.pm perl/t/*.t perl/t/lib/Datelogic/Test.pm; do
  perltidy --profile=perl/.perltidyrc -st "$file" | cmp -s - "$file" \
    || { echo "check_perl: perltidy would change $file" >&2; exit 1; }
done

# The MANIFEST lists each file of the distribution.
for file in $(grep -v '^#' perl/MANIFEST | cut -d' ' -f1); do
  [ -f "perl/$file" ] || { echo "check_perl: MANIFEST names a missing file: $file" >&2; exit 1; }
done

(cd perl && prove -l t)
echo "check_perl: perlcritic, perltidy and tests passed"
