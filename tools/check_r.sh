#!/usr/bin/env bash
# Gate step of the R package: builds the C library, installs the package in a temporary library,
# and runs the testthat tests of r/tests/testthat/ against the installed package (they include the
# example of r/README.md). A missing tool is an error, never a skip.
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
for tool in Rscript R python3 cc; do
  command -v "$tool" >/dev/null || { echo "check_r: missing tool: $tool" >&2; exit 1; }
done
Rscript -e 'for (p in c("testthat", "jsonlite")) if (!requireNamespace(p, quietly = TRUE)) quit(status = 1)' \
  || { echo "check_r: missing R packages testthat and jsonlite" >&2; exit 1; }
python3 tools/gen_r.py --check

cargo build --offline -p ricemath-datelogic-capi -p ricemath-datelogic
work="$root/target/r-check"
python3 -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$work"
mkdir -p "$work/lib"
python3 -c 'import shutil, sys; shutil.copytree(sys.argv[1], sys.argv[2], ignore=shutil.ignore_patterns("tests", "*.o", "*.so", "*.a"))' r "$work/r"
dir="${CARGO_TARGET_DIR:-target}"
cp "$dir/debug/libricemath_datelogic_capi.a" capi/include/ricemath_datelogic.h "$work/r/src/"
R CMD INSTALL --no-docs --library="$work/lib" "$work/r" >"$work/install.log" 2>&1 \
  || { cat "$work/install.log" >&2; echo "check_r: install failed" >&2; exit 1; }

# The tests run against the installed package and not the source folder.
(cd "$work" && RMDL_REPO="$root" R_LIBS="$work/lib" Rscript -e '
  library(testthat); library(ricemathdatelogic)
  res <- test_dir(file.path(Sys.getenv("RMDL_REPO"), "r", "tests", "testthat"), reporter = "summary",
                  stop_on_failure = FALSE, env = new.env(parent = globalenv()))
  df <- as.data.frame(res)
  if (sum(df$failed) > 0 || any(df$error) || sum(df$nb) == 0) quit(status = 1)')
echo "check_r: package installed and tests passed"
