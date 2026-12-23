#!/usr/bin/env bash
# Builds the C# assembly, checks its format, and runs its console tests. Run by tools/gate.sh.
# Offline: the restore uses an empty package source, so nothing is downloaded. Output goes to target/csharp.
set -euo pipefail
cd "$(dirname "$0")/.."
out=target/csharp
command -v dotnet >/dev/null 2>&1 || { echo "csharp/check.sh: required tool dotnet is not installed" >&2; exit 1; }
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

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
[ -n "$lib" ] || { echo "csharp/check.sh: the C library is not built" >&2; exit 1; }

mkdir -p "$out/nosource"
for project in csharp/src csharp/tests; do
  dotnet restore "$project" --source "$PWD/$out/nosource"
done
dotnet build csharp/tests --no-restore -warnaserror -o "$out/test"
for project in csharp/src csharp/tests; do
  dotnet format "$project" --verify-no-changes --no-restore
done
RICEMATH_ALGEBRAS_LIB="$lib" dotnet "$out/test/RiceMath.Algebras.Tests.dll"
