#!/usr/bin/env bash
# Builds the Kotlin package over the Java classes, runs its tests and the example of the page.
# Run by tools/gate.sh. Offline: no download. Output goes to target/kotlin.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "MISSING TOOL: kotlinc" >&2; exit 1; }
fail() { echo "kotlin/gate.sh: $*" >&2; exit 1; }
for tool in javac java python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || fail "MISSING TOOL: $tool"
done
kotlin_home=$(dirname "$(readlink -f "$(command -v kotlinc)")")
stdlib="$kotlin_home/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || fail "kotlin-stdlib.jar is not in $kotlin_home/../lib"

python3 -I tools/gen_kotlin.py --check

cargo build --release --offline --locked -p ricemath-algebras-capi
lib="$PWD/target/release/libricemath_algebras_capi.so"
[ -f "$lib" ] || fail "the C library is not built: $lib"

out=target/kotlin
rm -rf "$out"
mkdir -p "$out/java" "$out/classes" "$out/page"
# shellcheck disable=SC2046
javac --release 22 -d "$out/java" $(find java/src/main/java -name '*.java' | sort)
# shellcheck disable=SC2046
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" \
  $(find kotlin/src -name '*.kt' | sort)

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.algebras.lib="$lib" -Dricemath.repo="$PWD" \
    -cp "$out/java:$out/classes:$stdlib" "$@"
}
for t in coverage replay errors page; do
  echo "== Kotlin test: $t"
  run TestMainKt "$t"
done

# The example of the page: the first kotlin block and the first text block after it.
python3 -I - "$out/page" <<'PY'
import pathlib
import re
import sys

page = pathlib.Path("kotlin/README.md").read_text()
# A block holds no fence: the kotlin block must end before the next fence, so a sh block is not read in.
found = re.search(r"```kotlin\n((?:(?!```)[\s\S])*)```\n\s*```text\n((?:(?!```)[\s\S])*)```", page)
if found is None:
    sys.exit("kotlin/gate.sh: the page has no example with its output")
out = pathlib.Path(sys.argv[1])
(out / "Example.kt").write_text(found.group(1))
(out / "expected.txt").write_text(found.group(2))
PY
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/page" "$out/page/Example.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.algebras.lib="$lib" \
  -cp "$out/java:$out/classes:$out/page:$stdlib" ExampleKt > "$out/page/actual.txt"
diff -u "$out/page/expected.txt" "$out/page/actual.txt" || fail "the output of the example differs from the page"
echo "Kotlin: tests and the example of the page passed"
