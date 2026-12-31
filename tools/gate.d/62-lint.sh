# Lint of the languages other than Rust and Python (tools/lint.sh) and its test.
step "Lint script: tests in a temporary git repository with a false linter"
LINT_TMP=$(mktemp -d)
mkdir -p "$LINT_TMP/bin" "$LINT_TMP/repo/tools" "$LINT_TMP/repo/capi" "$LINT_TMP/repo/wasm" "$LINT_TMP/home"
printf '#!/bin/sh\nexit "${FAKE_LINT_EXIT:-0}"\n' > "$LINT_TMP/bin/node"
cp "$LINT_TMP/bin/node" "$LINT_TMP/bin/tsc"
cp "$LINT_TMP/bin/node" "$LINT_TMP/bin/cc"
cp "$LINT_TMP/bin/node" "$LINT_TMP/bin/c++"
chmod +x "$LINT_TMP/bin/node" "$LINT_TMP/bin/tsc" "$LINT_TMP/bin/cc" "$LINT_TMP/bin/c++"
cp tools/lint.sh "$LINT_TMP/repo/tools/lint.sh"
echo 'int x;' > "$LINT_TMP/repo/capi/a.c"
echo 'let x;' > "$LINT_TMP/repo/wasm/a.js"
(
  cd "$LINT_TMP/repo"
  export HOME="$LINT_TMP/home" GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
  git init -q . && git add -A && git commit -qm base
  git update-ref refs/remotes/origin/main HEAD
  fakepath="$LINT_TMP/bin:/usr/bin:/bin"
  out=$(PATH="$fakepath" sh tools/lint.sh) || { echo "lint test: clean branch must pass"; exit 1; }
  case "$out" in *"is done"*) echo "lint test: clean branch must name no language"; exit 1 ;; esac
  echo 'int y;' > capi/new.c
  out=$(PATH="$fakepath" sh tools/lint.sh) || { echo "lint test: new file must pass"; exit 1; }
  [ "$out" = "lint: capi is done" ] || { echo "lint test: only capi expected, got: $out"; exit 1; }
  rc=0
  out=$(PATH="$fakepath" FAKE_LINT_EXIT=1 sh tools/lint.sh) || rc=$?
  [ "$rc" = 1 ] || { echo "lint test: finding must exit 1"; exit 1; }
  case "$out" in *"lint: capi has findings"*) ;; *) echo "lint test: finding must name capi"; exit 1 ;; esac
  rc=0
  mkdir -p "$LINT_TMP/bare"
  for t in git sort cut grep mktemp rm dirname sh cat; do ln -sf "$(command -v $t)" "$LINT_TMP/bare/$t"; done
  PATH="$LINT_TMP/bare" sh tools/lint.sh wasm >/dev/null 2>&1 || rc=$?
  [ "$rc" != 0 ] || { echo "lint test: a missing tool must fail"; exit 1; }
)
rm -rf "$LINT_TMP"
step "Lint of the other languages: sh tools/lint.sh --all"
sh tools/lint.sh --all
