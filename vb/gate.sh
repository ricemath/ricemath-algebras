#!/usr/bin/env bash
# Builds the Visual Basic tests and the example over the C# assembly, runs them, and runs the
# example of the page. Run by tools/gate.sh. Offline: the restore uses an empty package source.
# Output goes to target/vb.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
fail() { echo "vb/gate.sh: $*" >&2; exit 1; }
command -v cargo >/dev/null 2>&1 || fail "required tool cargo is not installed"
command -v python3 >/dev/null 2>&1 || fail "required tool python3 is not installed"
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

cargo build --release --offline --locked -p ricemath-algebras-capi
lib="$PWD/target/release/libricemath_algebras_capi.so"
[ -f "$lib" ] || fail "the C library is not built: $lib"

# The replay data is in tests/fixtures; the C# step reads the same files, and no command writes them.
out=target/vb
mkdir -p "$out/nosrc" "$out/page"
nosrc="$PWD/$out/nosrc"

# The example of the page: the first vb block and the first text block after it.
python3 -I - "$out/page" <<'PY'
import pathlib
import re
import sys

page = pathlib.Path("vb/README.md").read_text()
found = re.search(r"```vb\n(.*?)```\n\s*```text\n(.*?)```", page, re.DOTALL)
if found is None:
    sys.exit("vb/gate.sh: the page has no example with its output")
out = pathlib.Path(sys.argv[1])
(out / "Program.vb").write_text(found.group(1))
(out / "expected.txt").write_text(found.group(2))
PY
# The page example must be the same program as vb/example/Program.vb.
diff -u vb/example/Program.vb "$out/page/Program.vb" || fail "vb/example/Program.vb differs from the example of the page"

for project in vb/example/Example.vbproj vb/tests/RiceMath.Algebras.Vb.Tests.vbproj; do
  dotnet restore "$project" -p:RestoreSources="$nosrc"
  dotnet build "$project" -c Release --no-restore -warnaserror -o "$out/$(basename "$project" .vbproj)"
done

echo "== Visual Basic tests"
RICEMATH_ALGEBRAS_LIB="$lib" dotnet "$out/RiceMath.Algebras.Vb.Tests/RiceMath.Algebras.Vb.Tests.dll"
echo "== Visual Basic example of the page"
RICEMATH_ALGEBRAS_LIB="$lib" dotnet "$out/Example/Example.dll" > "$out/page/actual.txt"
diff -u "$out/page/expected.txt" "$out/page/actual.txt" || fail "the output of the example differs from the page"
echo "Visual Basic: tests and the example of the page passed"
