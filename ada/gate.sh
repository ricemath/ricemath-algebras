#!/usr/bin/env bash
# Sourced by tools/gate.sh from the repository root with errexit enabled.
ADA_BUILD="$PWD/target/ada"
ADA_X="-XRICEMATH_ADA_BUILD=$ADA_BUILD"
step "Ada: build with warnings as errors (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -j2 -p -q -P ada/ricemath_algebras.gpr "$ADA_X"
else
  echo "SKIPPED: gprbuild"
fi
step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check --no-project ada/src/*.ads ada/src/*.adb ada/tests/*.ads ada/tests/*.adb
else
  echo "SKIPPED: gnatformat"
fi
step "Ada: gnatcheck with ada/gnatcheck.rules"
if command -v gnatcheck >/dev/null 2>&1; then
  gnatcheck -q -P ada/ricemath_algebras.gpr "$ADA_X" -rules -from=ada/gnatcheck.rules
else
  echo "SKIPPED: gnatcheck"
fi
step "Ada: gnatprove level 2, silver, on the SPARK units"
if command -v gnatprove >/dev/null 2>&1; then
  gnatprove -j2 -P ada/ricemath_algebras.gpr "$ADA_X" --level=2 --mode=silver --warnings=error
else
  echo "SKIPPED: gnatprove"
fi
step "Ada: AUnit tests (Float and Long_Float)"
if command -v gprbuild >/dev/null 2>&1 && gprls -P ada/tests/ricemath_algebras_tests.gpr "$ADA_X" >/dev/null 2>&1; then
  gprbuild -j2 -p -q -P ada/tests/ricemath_algebras_tests.gpr "$ADA_X"
  "$ADA_BUILD/tests/run_tests"
else
  echo "SKIPPED: aunit"
fi

