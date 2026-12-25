#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
# Installs the Python source package in a new virtual environment (no built C library, no _lib/),
# checks that the ctypes layer loaded the file of the pyo3 module, then runs the replay test.
set -euo pipefail

[ "$#" -eq 2 ] || { echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; }
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
SDIST_DIR=$(cd "$1" && pwd)
RESULTS=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
[ -f "$RESULTS" ] || { echo "results file missing: $RESULTS" >&2; exit 2; }
ARCHIVE=$(find "$SDIST_DIR" -maxdepth 1 -name 'pyrmathalgebras-*.tar.gz' | sort | tail -n 1)
[ -n "$ARCHIVE" ] || { echo "no pyrmathalgebras-*.tar.gz in $SDIST_DIR" >&2; exit 1; }

# A temporary folder outside the repository; the trap removes only this folder.
WORK=$(mktemp -d)
trap 'chmod -R u+w "$WORK" 2>/dev/null || true; rm -rf "$WORK"' EXIT
unset RICEMATH_ALGEBRAS_LIB PYTHONPATH

python3 -m venv --system-site-packages "$WORK/venv"
if [ -x "$WORK/venv/Scripts/python.exe" ]; then PY="$WORK/venv/Scripts/python.exe"; else PY="$WORK/venv/bin/python"; fi

if "$PY" -c 'import maturin' >/dev/null 2>&1; then
  "$PY" -m pip install -q --no-deps --no-build-isolation "$ARCHIVE"
else
  # maturin is only a program here: build the wheel from the unpacked archive.
  mkdir "$WORK/src"
  tar -xzf "$ARCHIVE" -C "$WORK/src"
  (cd "$WORK/src"/pyrmathalgebras-* && maturin build --release --offline --out "$WORK/wheels")
  "$PY" -m pip install -q --no-deps --no-index --find-links "$WORK/wheels" pyrmathalgebras
fi

mkdir "$WORK/run"
cd "$WORK/run"
SITE=$("$PY" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
if [ -e "$SITE/pyrmathalgebras/_lib" ]; then
  echo "the install holds _lib/: the source package must not carry a built C library" >&2
  exit 1
fi
"$PY" - <<'PY'
import importlib.util

import pyrmathalgebras
import pyrmathalgebras._native as native

module = importlib.util.find_spec("pyrmathalgebras._native_pyo3").origin
assert native.LIB._name == module, (native.LIB._name, module)
assert pyrmathalgebras._backend == "pyo3", pyrmathalgebras._backend
print("ctypes layer loaded", module)
PY
PYRMATHALGEBRAS_WHEEL=1 RICEMATH_ALGEBRAS_RESULTS="$RESULTS" PYTHONDONTWRITEBYTECODE=1 \
  "$PY" -m pytest -q -p no:cacheprovider --rootdir . "$ROOT/python/tests/test_replay.py"
echo "sdist install check: ok"
