#!/usr/bin/env bash
# Builds the npm package contents in wasm/js/: the wasm32-unknown-unknown module as
# algebras.wasm, and the licence files of the repository. The copied files are git-ignored.
# Usage: wasm/build-npm.sh   (from anywhere)
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cargo build --release --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml"
cp "$root/target/wasm32-unknown-unknown/release/ricemath_algebras_wasm.wasm" "$root/wasm/js/algebras.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$f" "$root/wasm/js/$f"
done
cmp "$root/NOTICE" "$root/wasm/js/NOTICE"
echo "build-npm: wasm/js/algebras.wasm and the licence files are in place"
