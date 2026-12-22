#!/usr/bin/env bash
# Builds the Java package, runs its plain Java tests and builds its documentation. Run by tools/gate.sh.
# Offline: no download. Output goes to target/java.
set -euo pipefail
cd "$(dirname "$0")/.."
out=target/java
for tool in javac java javadoc; do
  command -v "$tool" >/dev/null 2>&1 || { echo "java/check.sh: required tool $tool is not installed" >&2; exit 1; }
done
lib=""
for ext in so dylib dll; do
  [ -f "target/release/libricemath_algebras_capi.$ext" ] && lib="$PWD/target/release/libricemath_algebras_capi.$ext"
done
if [ -z "$lib" ]; then
  nice -n 10 cargo build --offline --locked -j 2 --release --manifest-path capi/Cargo.toml
  for ext in so dylib dll; do
    [ -f "target/release/libricemath_algebras_capi.$ext" ] && lib="$PWD/target/release/libricemath_algebras_capi.$ext"
  done
fi
[ -n "$lib" ] || { echo "java/check.sh: the C library is not built" >&2; exit 1; }

rm -rf "$out"
mkdir -p "$out/classes" "$out/test" "$out/doc"
main_files=$(find java/src/main/java -name '*.java' | sort)
test_files=$(find java/src/test/java -name '*.java' | sort)
# shellcheck disable=SC2086
javac -Xlint:all -Werror --release 22 -d "$out/classes" $main_files
# shellcheck disable=SC2086
javac -Xlint:all -Werror --release 22 -cp "$out/classes" -d "$out/test" $test_files
# shellcheck disable=SC2086
javadoc -Xdoclint:all -Werror -quiet --release 22 -d "$out/doc" $main_files

for t in CoverageTest ReplayTest ErrorsTest ThreadsTest PageExampleTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.algebras.lib="$lib" \
    -cp "$out/classes:$out/test" "$t"
done
