#!/usr/bin/env bash
# Tests the PHP package: generated files, syntax, tests and the example of the page. Run by tools/gate.sh.
# A missing php is the only reason for SKIPPED. Every other fault is an error with exit code 1.
set -euo pipefail
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
cd "$(dirname "$0")/.."

php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "php/gate.sh: PHP 8.2 or later is needed, found $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "php/gate.sh: the PHP extension ffi is not loaded" >&2; exit 1; }

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-algebras-capi
lib="$PWD/target/release/libricemath_algebras_capi.so"
[ -f "$lib" ] || { echo "php/gate.sh: the C library is not built: $lib" >&2; exit 1; }

# The replay data are the committed fixtures that the Java step reads (tests/fixtures/values.tsv);
# no command of that step writes them, so nothing is made here.
mkdir -p target/php
find php -name '*.php' -not -path 'php/vendor/*' | sort | while read -r f; do php -l "$f" >/dev/null; done
for t in coverage replay calls errors loader page; do
  RICEMATH_ALGEBRAS_LIB="$lib" php -d ffi.enable=1 "php/tests/$t.php"
done
echo "PHP: all tests passed"
