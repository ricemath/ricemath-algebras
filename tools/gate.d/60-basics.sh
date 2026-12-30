# Small rules of the repository, the parts list and the pkg-config file of the C library.
step "Basics: small rules of the repository"
python3 -I tools/bibliography.py --write
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list and pkg-config file"
BASICS_TMP=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-algebras-capi "$BASICS_TMP/capi.cdx.json"
test -s "$BASICS_TMP/capi.cdx.json"
mkdir -p "$BASICS_TMP/pkg/include" "$BASICS_TMP/pkg/lib"
cp capi/include/*.h "$BASICS_TMP/pkg/include/"
cp target/release/libricemath_algebras_capi.so "$BASICS_TMP/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_TMP/pkg" ricemath_algebras_capi
PKG_CONFIG_PATH="$BASICS_TMP/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_algebras_capi > "$BASICS_TMP/flags.txt"
# shellcheck disable=SC2046
cc -std=c99 capi/examples/example.c $(cat "$BASICS_TMP/flags.txt") -o "$BASICS_TMP/example"
LD_LIBRARY_PATH="$BASICS_TMP/pkg/lib" "$BASICS_TMP/example" > /dev/null
