#!/usr/bin/env bash
# Build and run the COBOL tests. Use: cobol/build.sh <folder of the C library> <results file>
# Build the C library first: cargo build --release -p ricemath-algebras-capi
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
lib=${1:?folder of libricemath_algebras_capi}
results=${2:?results file from fixture_results --c-api}
out=${COBOL_OUT:-$here/../target/cobol}
mkdir -p "$out"
# -fstatic-call binds each CALL to the C library when the program is linked.
flags=(-x -free -I "$here/copy" -fstatic-call -L "$lib" -lricemath_algebras_capi)
cobc "${flags[@]}" -o "$out/replay" "$here/test/replay.cob"
cobc "${flags[@]}" -o "$out/errors" "$here/test/errors.cob"
cobc "${flags[@]}" -o "$out/hyper" "$here/test/hyper.cob"
cobc "${flags[@]}" -o "$out/oct" "$here/test/oct.cob"
cobc "${flags[@]}" -o "$out/divu" "$here/test/divu.cob"
cobc "${flags[@]}" -o "$out/large" "$here/test/large.cob"
cobc "${flags[@]}" -o "$out/quaternions" "$here/example/quaternions.cob"
export LD_LIBRARY_PATH="$lib"
RICEMATH_ALGEBRAS_RESULTS="$results" "$out/replay" | tee "$out/replay.txt"
"$out/errors" | tee "$out/errors.txt"
"$out/hyper" | tee "$out/hyper.txt"
"$out/divu" | tee "$out/divu.txt"
RICEMATH_ALGEBRAS_FIXTURES="$here/../tests/fixtures" "$out/oct" | tee "$out/oct.txt"
RICEMATH_ALGEBRAS_FIXTURES="$here/../tests/fixtures" "$out/large" | tee "$out/large.txt"
"$out/quaternions" | tee "$out/example.txt"
