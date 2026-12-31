#!/usr/bin/env bash
# Sourced by tools/gate.sh from the repository root with errexit enabled.
# The AUnit project file is in /usr/share/gpr, which gprls does not search by default.
for gpr_dir in /usr/share/gpr /usr/local/share/gpr "${HOME:-/nonexistent}/.local/share/gpr"; do
  case ":${GPR_PROJECT_PATH:-}:" in
    *":$gpr_dir:"*) ;;
    *) GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}$gpr_dir" ;;
  esac
done
export GPR_PROJECT_PATH
# The coding rules tool may be installed in a folder that is not on the default PATH.
if [ -d "${HOME:-/nonexistent}/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi
ADA_BUILD="$PWD/target/ada"
ADA_X="-XRICEMATH_ADA_BUILD=$ADA_BUILD"
step "Ada: build with warnings as errors (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -j2 -p -q -P ada/ricemath_algebras.gpr "$ADA_X"
else
  echo "MISSING TOOL: gprbuild" >&2
  exit 1
fi
step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check --no-project ada/src/*.ads ada/src/*.adb ada/tests/*.ads ada/tests/*.adb
else
  echo "MISSING TOOL: gnatformat" >&2
  exit 1
fi
step "Ada: gnatcheck with ada/gnatcheck.rules"
if command -v gnatcheck >/dev/null 2>&1; then
  set +e
  gc_screen="$(gnatcheck -q -P ada/ricemath_algebras.gpr "$ADA_X" -rules -from="$PWD/ada/gnatcheck.rules" 2>&1)"
  gc_status=$?
  set -e
  if [ -n "$gc_screen" ]; then printf '%s\n' "$gc_screen"; fi
  if [ "$gc_status" -ne 0 ]; then
    gc_out="$ADA_BUILD/lib/gnatcheck.out"
    if [ -f "$gc_out" ]; then cat "$gc_out"; fi
    echo "gate: ERROR: gnatcheck exit $gc_status" >&2
    exit "$gc_status"
  fi
else
  echo "MISSING TOOL: gnatcheck" >&2
  exit 1
fi
step "Ada: gnatprove level 2, silver, on the SPARK units"
if command -v gnatprove >/dev/null 2>&1; then
  gnatprove -j2 -P ada/ricemath_algebras.gpr "$ADA_X" --level=2 --mode=silver --warnings=error
else
  echo "MISSING TOOL: gnatprove" >&2
  exit 1
fi
step "Ada: AUnit tests (Float and Long_Float)"
if ! command -v gprbuild >/dev/null 2>&1; then
  echo "MISSING TOOL: gprbuild" >&2
  false
fi
# Probe the AUnit project itself: the test project fails in gprls when its build folders do not exist yet.
if ! command -v gprls >/dev/null 2>&1; then
  echo "MISSING TOOL: gprls" >&2
  exit 1
fi
if ! gprls -P aunit >/dev/null 2>&1; then
  echo "MISSING TOOL: AUnit (aunit.gpr)" >&2
  false
fi
# -f builds again even when only a switch changed; run from the repository root, where the fixtures are.
gprbuild -f -j2 -p -q -P ada/tests/ricemath_algebras_tests.gpr "$ADA_X"
ada_log="$ADA_BUILD/tests/run_tests.log"
set +e
"$ADA_BUILD/tests/run_tests" > "$ada_log" 2>&1
ada_status=$?
while IFS= read -r ada_line || [ -n "$ada_line" ]; do printf '%s\n' "$ada_line"; done < "$ada_log"
set -e
if [ "$ada_status" -ne 0 ]; then
  echo "gate: ERROR: the Ada tests failed (exit $ada_status)" >&2
  false
fi
ada_count=""
while IFS= read -r ada_line || [ -n "$ada_line" ]; do
  if [[ "$ada_line" =~ Total\ Tests\ Run:\ *([0-9]+) ]]; then ada_count="${BASH_REMATCH[1]}"; fi
done < "$ada_log"
if [ -z "$ada_count" ] || [ "$ada_count" -eq 0 ]; then
  echo "gate: ERROR: the Ada test output has no count of tests that ran" >&2
  false
fi
echo "Ada tests run: $ada_count"
