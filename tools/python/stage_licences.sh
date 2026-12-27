#!/usr/bin/env bash
# Copy the licence files of the repository root into python/ before maturin builds a wheel.
# The wheel licence list names these files; maturin does not fail when one is missing,
# so this script stops when a root file is absent.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$name" ]; then
    echo "stage_licences.sh: missing licence file in the repository root: $name" >&2
    exit 1
  fi
  cp "$name" "python/$name"
done
