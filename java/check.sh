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

for t in CoverageTest ReplayTest RotationTest OctTest LargeTest ErrorsTest ThreadsTest PageExampleTest DivisionExactTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.algebras.lib="$lib" \
    -cp "$out/classes:$out/test" "$t"
done

# The jar for this platform: the C library goes under native/<os>-<arch>/, and the replay runs from the
# jar with no library property, no environment variable and no library path.
case "$(uname -s)" in Darwin) os=macos ;; MINGW*|MSYS*|CYGWIN*) os=windows ;; *) os=linux ;; esac
case "$(uname -m)" in arm64|aarch64) arch=aarch64 ;; *) arch=x86_64 ;; esac
jarroot="$out/jarroot"
mkdir -p "$jarroot/native/$os-$arch"
cp -R "$out/classes/." "$jarroot/"
cp "$lib" "$jarroot/native/$os-$arch/"
jar --create --file "$out/ricemath-algebras.jar" -C "$jarroot" .
jar --list --file "$out/ricemath-algebras.jar" | grep -q "^native/$os-$arch/"
env -u RICEMATH_ALGEBRAS_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  java --enable-native-access=ALL-UNNAMED -cp "$out/ricemath-algebras.jar:$out/test" ReplayTest
env -u RICEMATH_ALGEBRAS_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
  java --enable-native-access=ALL-UNNAMED -cp "$out/ricemath-algebras.jar:$out/test" PlatformTest
python3 -I java/check_pom.py
