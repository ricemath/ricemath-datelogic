#!/usr/bin/env bash
# Gate step of the C# package: builds the C library and the assembly (warnings are errors, no
# package source), checks the format with `dotnet format`, runs the test program of csharp/tests/
# and builds and runs the example of csharp/README.md against the assembly.
# A missing tool is an error, never a skip.
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
export PATH="$PATH:$HOME/.dotnet:$HOME/.local/bin"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
for tool in dotnet python3; do
  command -v "$tool" >/dev/null || { echo "check_csharp: missing tool: $tool" >&2; exit 1; }
done
python3 tools/gen_csharp.py --check

cargo build --offline -p ricemath-datelogic-capi -p ricemath-datelogic
native="$root/target/debug"
work="$root/target/csharp-check"
python3 -c 'import shutil, sys; shutil.rmtree(sys.argv[1], ignore_errors=True)' "$work"
mkdir -p "$work/example"

dotnet format csharp/src/Ricemath.Datelogic.csproj --verify-no-changes
dotnet format csharp/tests/Ricemath.Datelogic.Tests.csproj --verify-no-changes
dotnet build csharp/src/Ricemath.Datelogic.csproj -c Release --nologo -v q -p:DatelogicNativeDir="$native"

# The test program runs against the assembly that it references.
DATELOGIC_REPO="$root" dotnet run --project csharp/tests -c Release -p:DatelogicNativeDir="$native"

# The example of the user page: extract it, build it as a program, compare its output.
python3 -I - "$root/csharp" "$work/example" <<'PY'
import pathlib
import re
import sys

csharp = pathlib.Path(sys.argv[1])
readme = (csharp / "README.md").read_text(encoding="utf-8")
out = pathlib.Path(sys.argv[2])


def block(title):
    m = re.search(rf"## {title}\n\n```[a-z]*\n(.*?)```", readme, re.DOTALL)
    assert m, title
    return m.group(1)


(out / "Program.cs").write_text(block("Example"), encoding="utf-8")
(out / "expected.txt").write_text(block("Output"), encoding="utf-8")
(out / "Example.csproj").write_text(
    '<Project Sdk="Microsoft.NET.Sdk"><PropertyGroup><OutputType>Exe</OutputType>'
    "<TargetFramework>net10.0</TargetFramework><Nullable>enable</Nullable>"
    "<TreatWarningsAsErrors>true</TreatWarningsAsErrors><UseAppHost>false</UseAppHost></PropertyGroup>"
    f'<ItemGroup><ProjectReference Include="{csharp}/src/Ricemath.Datelogic.csproj" /></ItemGroup></Project>',
    encoding="utf-8",
)
(out / "nuget.config").write_text(
    "<configuration><packageSources><clear /></packageSources></configuration>", encoding="utf-8"
)
PY
dotnet run --project "$work/example" -c Release -p:DatelogicNativeDir="$native" >"$work/example/actual.txt"
diff -u "$work/example/expected.txt" "$work/example/actual.txt"
echo "check_csharp: build, format, tests and page example passed"
