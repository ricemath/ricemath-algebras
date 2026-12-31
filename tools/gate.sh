#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd -- "${BASH_SOURCE[0]%/*}/.."
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
for gpr_dir in /usr/share/gpr /usr/local/share/gpr "$HOME/.local/share/gpr"; do
  case ":${GPR_PROJECT_PATH:-}:" in
    *":$gpr_dir:"*) ;;
    *) GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}$gpr_dir" ;;
  esac
done
export GPR_PROJECT_PATH

step() { printf '\n== %s\n' "$*"; }
fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
missing_tool() { printf 'MISSING TOOL: %s\n' "$*" >&2; }
require_tool() {
  command -v "$1" >/dev/null 2>&1 || { missing_tool "$1"; exit 1; }
}
require_target() {
  local installed
  installed=$(rustup target list --installed) || { missing_tool 'rustup target list'; exit 1; }
  if ! grep -qx "$1" <<< "$installed"; then missing_tool "$1"; exit 1; fi
}

# Report every unavailable prerequisite before any build or shortened gate starts.
require_tools() {
  local tool installed msrv component module missing=0
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      missing_tool "$tool"
      missing=1
    fi
  done
  if command -v rustup >/dev/null 2>&1 && command -v grep >/dev/null 2>&1 && command -v sed >/dev/null 2>&1; then
    if installed=$(rustup target list --installed); then
      for tool in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
        if ! grep -qx "$tool" <<< "$installed"; then missing_tool "$tool"; missing=1; fi
      done
    else
      missing_tool 'rustup target list'
      missing=1
    fi
    msrv=$(sed -n 's/^rust-version = "\(.*\)"$/\1/p' Cargo.toml)
    [[ -n "$msrv" ]] || fail 'Cargo.toml has no rust-version'
    if ! rustup which --toolchain "$msrv" cargo >/dev/null 2>&1; then
      missing_tool "Rust toolchain $msrv"
      missing=1
    fi
  fi
  if command -v cargo >/dev/null 2>&1; then
    for component in fmt clippy; do
      if ! cargo "$component" --version >/dev/null 2>&1; then
        missing_tool "cargo $component"
        missing=1
      fi
    done
  fi
  if command -v perl >/dev/null 2>&1 && ! perl -MTest2::V0 -e1 >/dev/null 2>&1; then
    missing_tool 'Test2::V0'; missing=1
  fi
  if command -v python3 >/dev/null 2>&1; then
    for module in pytest setuptools wheel pip venv; do
      if ! python3 -c "import $module" >/dev/null 2>&1; then missing_tool "$module"; missing=1; fi
    done
  fi
  if command -v Rscript >/dev/null 2>&1; then
    for module in testthat codetools; do
      if ! Rscript -e "if (!requireNamespace('$module', quietly = TRUE)) quit(status = 1)" >/dev/null 2>&1; then
        missing_tool "$module"; missing=1
      fi
    done
  fi
  if command -v gprls >/dev/null 2>&1 && ! gprls -P aunit >/dev/null 2>&1; then
    missing_tool 'AUnit (aunit.gpr)'; missing=1
  fi
  if command -v php >/dev/null 2>&1 && ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);' >/dev/null 2>&1; then
    missing_tool 'PHP ffi'; missing=1
  fi
  for module in @types/node typescript-eslint; do
    if [[ ! -d "$JS_TOOLS/node_modules/$module" ]]; then missing_tool "$module"; missing=1; fi
  done
  (( missing == 0 )) || exit 1
}

require_tools c++ cargo cc clang-tidy cobc cppcheck fpm g++ gcc gfortran go gofmt gofumpt goimports \
  golangci-lint mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic \
  perltidy podchecker prove python3 ruff rustup rustc staticcheck tsc maturin pyright \
  java javac javadoc dotnet R Rscript gprbuild gprls gnatformat gnatcheck gnatprove \
  kotlinc php swift eslint prettier wine x86_64-w64-mingw32-gcc pkg-config \
  bash sh git awk basename cat chmod cmp cp cut diff dirname env find grep head ln \
  make mkdir mktemp nice readlink sed sort tail tar tee uname
cobc_re='GnuCOBOL\) [3-9]\.'
[[ "$(cobc --version 2>&1)" =~ $cobc_re ]] || fail "required tool cobc must be GnuCOBOL 3 or later"

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "the checked copy of the shared number crate matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "no scratch, build or binary file is tracked"
# A tracked file fails the gate when it matches a scratch or build pattern or has a binary suffix.
# GATE_TRACKED_LIST, when set, names a file that holds the list to check (used to show the step fails and passes).
scratch_match() {
  local f="$1" base
  base="${f##*/}"
  case "/$f/" in
    */.scratch*/*|*/perl/blib/*|*/obj/*|*/python/build/*) return 0 ;;
  esac
  case "$f" in
    perl/pm_to_blib|perl/MYMETA.*|*/perl/MYMETA.*) return 0 ;;
  esac
  case "$base" in
    *.orig|*.tmp|.grok-write-*|*.o|*.so|*.a|*.dll|*.exe|*.class|*.pyc) return 0 ;;
  esac
  return 1
}
if [[ -n "${GATE_TRACKED_LIST:-}" ]]; then
  tracked_list() { cat "$GATE_TRACKED_LIST"; }
elif git rev-parse --git-dir >/dev/null 2>&1; then
  tracked_list() { git ls-files; }
else
  tracked_list() { find . -path ./target -prune -o -path ./.git -prune -o -type f -print | sed 's|^\./||'; }
fi
scratch_bad=0
while IFS= read -r tracked_file; do
  if scratch_match "$tracked_file"; then
    printf 'gate: tracked scratch or build file: %s\n' "$tracked_file" >&2
    scratch_bad=1
  fi
done < <(tracked_list)
(( scratch_bad == 0 )) || fail "tracked scratch, build or binary files found (git rm them and add a .gitignore pattern)"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
uses_pattern='(^|[[:space:]-])uses:'
pinned_pattern='^[[:space:]]*(-[[:space:]]+)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[-A-Za-z0-9_./]+)?@[[:xdigit:]]{40} # [^[:space:]].*$'
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  while IFS= read -r line || [[ -n "$line" ]]; do
    [[ "$line" =~ ^[[:space:]]*# ]] && continue
    if [[ "$line" =~ $uses_pattern && ! "$line" =~ $pinned_pattern ]]; then
      fail "workflow action must use a full commit hash and tag: $workflow: $line"
    fi
  done < "$workflow"
done

step "wheels workflow: py-v* trigger, publish needs wheels, id-token only on publish, version check, pins"
python3 -I tools/check_wheels_workflow.py
python3 -I tools/check_wheels_workflow.py --self-test

step "action pins: no known-bad pin, full 40-character shas"
python3 -I tools/check_action_pins.py
python3 -I tools/check_action_pins.py --self-test

step "npm workflow: real publish only on an npm-v tag from environment npm; manual run is a dry run"
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml
python3 -I tools/check_npm_workflow.py --self-test

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "compiled Rust dependency licence texts match NOTICE"
python3 -I tools/third_party_notices.py --check

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY_RELEASE'
import json
import pathlib
import re


def require(condition, message):
    if not condition:
        raise SystemExit("gate: ERROR: release files: " + message)


citation = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
zenodo = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))


def field(name):
    values = re.findall(r"^" + re.escape(name) + r":[ \t]*(.*)$", citation, re.M)
    require(len(values) == 1, "CITATION.cff requires exactly one " + name)
    value = values[0].strip()
    if value.startswith('"'):
        return json.loads(value)
    if value.startswith("'") and value.endswith("'"):
        return value[1:-1].replace("''", "'")
    return value


require(field("cff-version") == "1.2.0", "cff-version must be 1.2.0")
title = field("title")
require(isinstance(title, str) and bool(title), "title must not be empty")
require(field("license") == "MIT OR Apache-2.0", "CITATION.cff license mismatch")
for name, value in re.findall(
    r'^\s*(?:-\s+)?(orcid|doi|date-released):[ \t]*(.*)$', citation, re.M
):
    require(value.strip() == '""', "CITATION.cff " + name + " must be empty")
require(isinstance(zenodo, dict), ".zenodo.json must be an object")
require(zenodo.get("title") == title, ".zenodo.json title mismatch")
require(zenodo.get("license") == "MIT OR Apache-2.0", ".zenodo.json license mismatch")
for name in ("doi", "publication_date"):
    require(zenodo.get(name) == "", ".zenodo.json " + name + " must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), "creators must be a nonempty list")
for creator in creators:
    require(isinstance(creator, dict), "creator must be an object")
    require(creator.get("orcid") == "", "creator orcid must be empty")
PY_RELEASE

step "crates.io package: file list and size"
python3 -I - <<'PY_PACKAGE'
import os
import pathlib
import subprocess
import tarfile
import tempfile

ALLOWED = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
FOLDERS = ("src/", "tests/", "examples/")
# Files outside the folders above that a test reads (Cargo.toml, key include).
EXTRA = (
    "PLAN.md", "docs/validation-report.json", "docs/release-checklist-0.1.md", "docs/guide/",
    "docs/expressions-for-hand-check.tsv", "docs/sverif/dod.md", "docs/sverif/report.md", "spec/",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def require(condition, message):
    if not condition:
        raise SystemExit("gate: ERROR: crates.io package: " + message)


def allowed(path):
    if path in ALLOWED or path.startswith(FOLDERS):
        return True
    return any(path == e or (e.endswith("/") and path.startswith(e)) for e in EXTRA)


run = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
require(run.returncode == 0, "cargo package --list failed: " + run.stderr.strip())
paths = [line.strip() for line in run.stdout.splitlines() if line.strip()]
for path in paths:
    require(allowed(path), "path not allowed in the package: " + path)
for path in REQUIRED:
    require(path in paths, "required path missing from the package: " + path)
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if pathlib.Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
require(size <= LIMIT, "archive is %d bytes, larger than %d" % (size, LIMIT))
print("crates.io package: %d files, archive %d bytes" % (len(paths), size))
PY_PACKAGE

step "crates.io package: unpacked in an empty folder, tests run with only cargo, rustc and a linker on PATH"
# The crate needs ricemath-core 0.1.3 (not published yet) and cargo ignores [patch.crates-io] of a packaged
# manifest, so the patch goes in by --config and the copy of vendor/generated/num-core in the unpacked folder
# is for this test only.
core_patch='patch.crates-io.ricemath-core.path="vendor/generated/num-core"'
pkg_root="$PWD"
cargo package --no-verify --allow-dirty --offline --config "$core_patch"
# An older build may leave a .crate file of another version in target/package: take the newest one.
pkg_newest=""
for pkg_candidate in target/package/ricemath-algebras-*.crate; do
  if [[ -z "$pkg_newest" || "$pkg_candidate" -nt "$pkg_newest" ]]; then pkg_newest="$pkg_candidate"; fi
done
[[ -f "$pkg_newest" ]] || fail "no ricemath-algebras .crate file after cargo package"
pkg_files=("$pkg_newest")
pkg_tmp=$(mktemp -d)
mkdir -p "$pkg_tmp/bin" "$pkg_tmp/unpacked"
tar -xzf "${pkg_files[0]}" -C "$pkg_tmp/unpacked"
pkg_dirs=("$pkg_tmp"/unpacked/*/)
(( ${#pkg_dirs[@]} == 1 )) || fail "the package must unpack to one folder"
mkdir -p "${pkg_dirs[0]}vendor/generated"
cp -R vendor/generated/num-core "${pkg_dirs[0]}vendor/generated/num-core"
for prog in cargo rustc cc gcc ld as ar; do
  ln -s "$(command -v "$prog")" "$pkg_tmp/bin/$prog"
done
pkg_log="$pkg_tmp/test.log"
(
  cd "${pkg_dirs[0]}"
  env -u RICEMATH_REPO_TESTS PATH="$pkg_tmp/bin" CARGO_TARGET_DIR="$pkg_root/target/package-test" \
    "$pkg_tmp/bin/cargo" test --offline --no-fail-fast $J --config "$core_patch"
) 2>&1 | tee "$pkg_log"
pkg_ran=$(( $(sed -n 's/^test result: ok\. \([0-9][0-9]*\) passed.*/\1/p' "$pkg_log" | paste -sd+ - | sed 's/^$/0/') ))
(( pkg_ran > 0 )) || fail "no test ran in the unpacked package"
printf 'package tests passed: %d\n' "$pkg_ran"
rm -rf "$pkg_tmp"

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "bibliography register: sources and methods of the public functions (standard-library check)"
python3 -I tests/bibliography/test_check.py
python3 -I tools/bibliography.py --check

step "user pages: plain words, Languages line, footer, no banned text (standard-library check)"
python3 -I tools/check_pages.py
python3 -I tools/check_pages.py --self-test

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "user text has no plan row, no task name and no Row or task before a task name (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "every public function has Usage, Examples, See also (and Errors) sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "maven workflow: publish only on a v* tag from environment maven-central, no outside workflow"
M_IF="    if: github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')"
M_ENV="    environment: maven-central"
M_ENVS=0
M_PUBLISH_IF=0
M_PUBLISH_ENV=0
M_USES_RE='uses:[[:space:]]+([^[:space:]]*\.github/workflows/|ricemath/)'
while IFS= read -r m_line || [[ -n "$m_line" ]]; do
  [[ "$m_line" == "$M_IF" ]] && M_PUBLISH_IF=1
  [[ "$m_line" == "$M_ENV" ]] && M_PUBLISH_ENV=1
  [[ "$m_line" == *environment:* ]] && M_ENVS=$((M_ENVS + 1))
  if [[ "$m_line" =~ $M_USES_RE ]]; then
    fail "maven.yml must not call a workflow of another repository"
  fi
done < .github/workflows/maven.yml
[ "$M_PUBLISH_IF" -eq 1 ] || fail "maven.yml publish job lacks the v* tag condition"
[ "$M_PUBLISH_ENV" -eq 1 ] || fail "maven.yml publish job lacks environment maven-central"
[ "$M_ENVS" -eq 1 ] || fail "maven.yml must name exactly one environment"

node --test java/check_workflow.mjs

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "No C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if [ -f capi/tests/exact.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/exact.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan-exact; target/release/lint-asan-exact > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "No JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
TS_FILES=$(find wasm/js -name '*.js' 2>/dev/null || true)
if [ -z "$TS_FILES" ]; then echo "No wasm JavaScript files for TypeScript checking"
else tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

export RICEMATH_REPO_TESTS=1

step "cargo check of the library with the minimum Rust version (rust-version in Cargo.toml)"
msrv=$(sed -n 's/^rust-version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
[[ -n "$msrv" ]] || fail "Cargo.toml has no rust-version"
if rustup which --toolchain "$msrv" cargo >/dev/null 2>&1; then
  RUSTUP_TOOLCHAIN="$msrv" CARGO_TARGET_DIR=target/msrv cargo check --offline --locked --release --workspace --lib
  echo "minimum Rust version $msrv: cargo check ran"
else
  missing_tool "Rust toolchain $msrv"; exit 1
fi

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report is current"
cargo run --offline --locked $J --example validation_report | diff - docs/validation-report.json

step "multiplication tables page: tables, triples, conversion example and Fano drawing are current"
mkdir -p target/tables-page
for mode in tables triples convert; do
  if [ "$mode" = tables ]; then arg=""; else arg="$mode"; fi
  cargo run -q --offline --locked $J --example tables $arg > "target/tables-page/$mode.txt"
  python3 tools/check_tables_page.py docs/guide/multiplication-tables.md "$mode" "target/tables-page/$mode.txt"
done
python3 tools/gen_fano.py target/tables-page/triples.txt | diff - docs/images/fano-planes.svg \
  || { echo "docs/images/fano-planes.svg is stale: run python3 tools/gen_fano.py <(cargo run -q --offline --example tables triples) > docs/images/fano-planes.svg"; exit 1; }
# A changed cell must fail, and the message must say how to make the table again.
sed '0,/^| \*\*e1\*\* | e1 | -1 |$/s//| **e1** | e1 | 1 |/' docs/guide/multiplication-tables.md > target/tables-page/changed.md
if python3 tools/check_tables_page.py target/tables-page/changed.md tables target/tables-page/tables.txt 2> target/tables-page/message.txt; then
  echo "a changed cell was not found"; exit 1
fi
grep -q 'cargo run --offline --example tables' target/tables-page/message.txt

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "feature exact: tests, with and without std (fractions of any size)"
cargo test --offline --locked $J --features exact
cargo test --offline --locked $J --no-default-features --features exact
cargo clippy --offline --locked $J --all-targets --features exact -- -D warnings

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
cargo build --offline --locked $J --no-default-features --features exact --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
# In the repository a missing repository file is a fault, not a skip.
export RICEMATH_REPO_TESTS=1
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet ./...)
for copy in go/testdata/fixtures/*; do
  src="tests/fixtures/$(basename "$copy")"
  cmp -s "$copy" "$src" || fail "$copy differs from $src"
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
# Wait for another runner's lock rather than failing a concurrent gate.
(cd go && golangci-lint run --allow-serial-runners ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
if command -v go >/dev/null 2>&1; then
  tmp=$(mktemp -d)
  # Test the current module, including changes not yet committed.
  cp -R go "$tmp/go"
  (cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 \
    && test "$(go list -m)" = ricemath.com/algebras \
    && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
  rm -rf "$tmp"
else missing_tool go; exit 1; fi

step "Ada: gate behavior tests"
node --test ada/tests/gate.mjs
source ada/gate.sh

PERL_FILES=()
while IFS= read -r -d '' f; do PERL_FILES+=("$f"); done < <(
  find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0
)
step "Perl: perl -c and podchecker (perl/)"
for f in "${PERL_FILES[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
    if printf '%s\n' "$out" | grep -Eq '(ERROR|WARNING)'; then
      printf '%s\n' "$out"; exit 1
    fi
  fi
done
step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Check exception syntax before running perlcritic.
perl -e '
  while (<>) {
    next unless /##\s*no\s+critic\b/;
    /## no critic \([A-Za-z]\w*(?:::\w+)+\) -- \S.*$/
      or die "Invalid Perl lint exception at $ARGV:$.: $_";
  } continue { close ARGV if eof; }
' "${PERL_FILES[@]}"
perlcritic --profile perl/.perlcriticrc "${PERL_FILES[@]}"
step "Perl: perltidy -st shows no change"
for f in "${PERL_FILES[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done
step "Perl: tests under prove"
prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball outside the repository"
python3 -I - <<'PY_CPAN'
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def run(*args, cwd):
    subprocess.run(["nice", "-n", "10", *args], cwd=cwd, check=True)


with tempfile.TemporaryDirectory(prefix="ricemath-cpan-", dir="/tmp") as temporary:
    base = Path(temporary)
    source = base / "source"
    unpack = base / "unpack"
    shutil.copytree("perl", source)
    unpack.mkdir()
    run("perl", "Makefile.PL", cwd=source)
    run("make", "-j", "2", "distcheck", cwd=source)
    run("make", "-j", "2", "dist", cwd=source)
    archive = source / "Math-RiceMath-Algebras-v0.1.2.tar.gz"
    run("tar", "-xzf", str(archive), "-C", str(unpack), cwd=base)
    release = unpack / "Math-RiceMath-Algebras-v0.1.2"
    # Do not let a repository module satisfy the standalone test imports.
    os.environ.pop("PERL5OPT", None)
    run("perl", "Makefile.PL", cwd=release)
    run("make", "-j", "2", "test", cwd=release)
PY_CPAN

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "Python: python/pyo3/src/keep.rs lists every exported C function"
python3 -I tools/gen_keep.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-algebras-capi
mkdir -p target/capi

step "C library: header names equal the exported symbols"
nm -D --defined-only target/release/libricemath_algebras_capi.so | awk '{print $3}' | grep '^rm_algebras_' | sort > target/capi/exported.txt
cat capi/include/ricemath_algebras.h capi/include/ricemath_algebras_exact.h capi/include/ricemath_algebras_octonion.h | grep -v '^/\*' | grep -oE 'rm_algebras_[a-z0-9_]+\(' | tr -d '(' | sort > target/capi/declared.txt
diff -u target/capi/declared.txt target/capi/exported.txt

step "C library: header is valid C99 and C++11"
echo '#include "ricemath_algebras.h"' > target/capi/header_check.c
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only target/capi/header_check.c
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only -x c++ target/capi/header_check.c
echo '#include "ricemath_algebras_octonion.h"' > target/capi/header_octonion.c
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only target/capi/header_octonion.c
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only -x c++ target/capi/header_octonion.c

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_algebras_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke

step "C library: C99 test of exact, big fraction, interval and fast products"
echo '#include "ricemath_algebras_exact.h"' > target/capi/header_exact.c
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only -x c++ target/capi/header_exact.c
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/exact.c target/release/libricemath_algebras_capi.a -ldl -lpthread -lm -o target/capi/exact && target/capi/exact

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_algebras_capi.a -ldl -lpthread -lm -o target/capi/example-static
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_algebras_capi -Wl,-rpath,"$PWD/target/release" -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marked = 1; next }
  marked && $0 == "```text" { copying = 1; next }
  copying && $0 == "```" { exit }
  copying { print }
' docs/c-api.md > target/capi/example-expected.txt
test -s target/capi/example-expected.txt
target/capi/example-static > target/capi/example-static.txt
target/capi/example-shared > target/capi/example-shared.txt
diff -u target/capi/example-expected.txt target/capi/example-static.txt
diff -u target/capi/example-expected.txt target/capi/example-shared.txt

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-algebras-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_algebras_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs target/wasm/ricemath_algebras_wasm.wasm
cargo run --offline --locked $J --quiet -p ricemath-algebras-wasm --example fixture_results > target/wasm/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-algebras-wasm --example fixture_results -- --octonion > target/wasm/oct_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-algebras-wasm --example fixture_results -- --part-three > target/wasm/part_three.tsv
node wasm/tests/replay.mjs target/wasm/ricemath_algebras_wasm.wasm target/wasm/fixture_results.tsv target/wasm/oct_results.tsv target/wasm/part_three.tsv
RICEMATH_ALGEBRAS_WASM="$PWD/target/wasm/ricemath_algebras_wasm.wasm" node --test wasm/tests/readme.mjs
node wasm/tests/octonion.mjs target/wasm/ricemath_algebras_wasm.wasm
node wasm/tests/division.mjs target/wasm/ricemath_algebras_wasm.wasm
node wasm/tests/bracket.mjs target/wasm/ricemath_algebras_wasm.wasm
node wasm/tests/large.mjs target/wasm/ricemath_algebras_wasm.wasm

step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-algebras-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_ALGEBRAS_LIB="$PWD/target/release/libricemath_algebras_capi.so" RICEMATH_ALGEBRAS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: pyright --verifytypes reports 100 percent for pyrmathalgebras (py.typed)"
require_tool pyright
pyright_out=$(PYTHONPATH=python pyright --verifytypes pyrmathalgebras --ignoreexternal 2>&1) || {
  printf '%s\n' "$pyright_out"
  fail "pyright --verifytypes failed"
}
printf '%s\n' "$pyright_out" | tail -n 2
printf '%s\n' "$pyright_out" | grep -qx 'Type completeness score: 100%' \
  || fail "pyright --verifytypes completeness is below 100 percent"

step "Java: javac -Xlint:all -Werror, tests, javadoc -Xdoclint:all (java/)"
require_tool javac
require_tool java
require_tool javadoc
nice -n 10 cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
bash java/check.sh

step "C#: dotnet build (no package source), dotnet format --verify-no-changes, console tests (csharp/)"
require_tool dotnet
nice -n 10 cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
bash csharp/check.sh

step "C#: dotnet pack for this platform into target/, replay from the package alone (no library variable), version equals Cargo.toml"
bash csharp/pack.sh

step "NuGet workflow: v* tag publishes from the environment nuget, pins, no foreign workflow"
python3 -I csharp/check_workflow.py
python3 -I csharp/check_workflow.py --self-test

step "Python: source package (maturin sdist) holds the Rust sources and no built library; install without _lib/ and replay"
command -v maturin >/dev/null 2>&1 || { missing_tool maturin; exit 1; }
(
  S_DIR="$PWD/target/sdist-out"
  mkdir -p "$S_DIR"
  find "$S_DIR" -maxdepth 1 -name 'pyrmathalgebras-*.tar.gz' -delete
  (cd python && maturin sdist --out "$S_DIR")
  python3 -I - "$S_DIR" <<'PY_SDIST'
import pathlib
import sys
import tarfile

archives = sorted(pathlib.Path(sys.argv[1]).glob("pyrmathalgebras-*.tar.gz"))
assert len(archives) == 1, archives
with tarfile.open(archives[0]) as tar:
    names = tar.getnames()
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
assert not bad, f"the source package holds built files: {bad}"
for prefix in ("src/", "capi/src/", "python/pyo3/src/"):
    assert any(f"/{prefix}" in n and n.endswith(".rs") for n in names), f"no Rust source under {prefix}"
for tail in ("/Cargo.lock", "/python/pyo3/Cargo.lock", "/LICENSE-MIT", "/LICENSE-APACHE"):
    assert any(n.endswith(tail) for n in names), f"missing {tail}"
assert not any("/_lib/" in n for n in names), "the source package holds _lib/"
print(f"{archives[0].name}: {len(names)} files, Rust sources of the three crates, no built library")
PY_SDIST
  bash tools/python/sdist_install_check.sh "$S_DIR" "$PWD/target/python/fixture_results.tsv"
)

step "Python: pyo3 module checks with the free-threaded feature (normal Python)"
(cd python/pyo3 && cargo check --offline --locked --no-default-features --features free-threaded)

step "Python: pyo3 wheel build (maturin), install in a fresh venv, import and replay"
# The wheel holds the compiled pyo3 module pyrmathalgebras._native_pyo3 and the ctypes layer with the
# C library of capi/ (copied into the git-ignored python/pyrmathalgebras/_lib/ before the build).
if command -v maturin >/dev/null 2>&1; then
  bash tools/python/stage_licences.sh
  cmp LICENSE-MIT python/LICENSE-MIT && cmp LICENSE-APACHE python/LICENSE-APACHE && cmp NOTICE python/NOTICE
  W_DIR="$PWD/target/wheels"
  W_VENV="$PWD/target/wheel-venv"
  mkdir -p "$W_DIR" target/wheel-run python/pyrmathalgebras/_lib
  find "$W_DIR" -maxdepth 1 -name 'pyrmathalgebras-*.whl' -delete
  cp target/release/libricemath_algebras_capi.so python/pyrmathalgebras/_lib/
  CARGO_TARGET_DIR="$PWD/target/pyo3-wheel" CARGO_BUILD_JOBS=2 PYO3_PYTHON=python3 \
    maturin build --quiet --release --offline --locked --interpreter python3 --compatibility linux \
    --manifest-path python/pyo3/Cargo.toml --out "$W_DIR"
  W_FILES=$(find "$W_DIR" -maxdepth 1 -name 'pyrmathalgebras-0.1.2-cp311-abi3-*.whl')
  [ "$(printf '%s\n' "$W_FILES" | grep -c .)" = 1 ] || fail "expected exactly one pyrmathalgebras-0.1.2-cp311-abi3-*.whl, found: $W_FILES"
  case "$W_FILES" in *-any.whl) fail "the wheel is not platform specific: $W_FILES" ;; esac
  W_LIST=$(python3 -m zipfile -l "$W_FILES")
  grep -q 'pyrmathalgebras/_lib/libricemath_algebras_capi.so' <<< "$W_LIST" || fail "the wheel holds no pyrmathalgebras/_lib/ C library"
  grep -q 'pyrmathalgebras/_native_pyo3\.abi3\.so' <<< "$W_LIST" || fail "the wheel holds no pyo3 module pyrmathalgebras/_native_pyo3.abi3.so"
  grep -q 'pyrmathalgebras/_native\.py' <<< "$W_LIST" || fail "the wheel holds no ctypes layer pyrmathalgebras/_native.py"
  python3 -I tools/python/check_wheel_licences.py "$W_DIR"
  python3 - "$W_FILES" <<'PY_WHEEL_LICENSES'
import sys
import zipfile
from pathlib import Path

with zipfile.ZipFile(sys.argv[1]) as wheel:
    names = [name for name in wheel.namelist() if "/licenses/" in name]
    for filename in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
        matches = [name for name in names if name.endswith("/" + filename)]
        assert len(matches) == 1, f"wheel must contain exactly one {filename}: {matches}"
        assert wheel.read(matches[0]) == Path(filename).read_bytes(), f"wheel {filename} differs from the root file"
PY_WHEEL_LICENSES
  python3 -m venv --clear --system-site-packages "$W_VENV"
  "$W_VENV/bin/python" -m pip install -q --no-deps --no-index --force-reinstall "$W_FILES"
  (
    cd target/wheel-run
    unset RICEMATH_ALGEBRAS_LIB PYTHONPATH
    W_WHERE=$("$W_VENV/bin/python" -c 'import pyrmathalgebras as p, pyrmathalgebras._native_pyo3 as n; assert p._backend == "pyo3" and p.mul is n.mul, p._backend; print(n.__file__)')
    case "$W_WHERE" in "$W_VENV"/*) ;; *) fail "pyrmathalgebras._native_pyo3 was not imported from the wheel: $W_WHERE" ;; esac
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_ALGEBRAS_RESULTS="$OLDPWD/target/python/fixture_results.tsv" PYRMATHALGEBRAS_WHEEL=1 \
      "$W_VENV/bin/python" -m pytest -q -p no:cacheprovider --rootdir . "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py"
  )
else missing_tool maturin; exit 1; fi

step "Fortran: build with warnings as errors and tests under fpm (fortran/)"
mkdir -p target/fortran
cargo run --offline --locked $J --quiet -p ricemath-algebras-wasm --example fixture_results -- --c-api > target/fortran/fixture_results.tsv
# The two -Wno flags: the tests compare bits on purpose; gfortran warns wrongly on allocatables.
RICEMATH_ALGEBRAS_RESULTS="$PWD/target/fortran/fixture_results.tsv" RICEMATH_ALGEBRAS_FIXTURES="$PWD/tests/fixtures" \
  LD_LIBRARY_PATH="$PWD/target/release" fpm test -C fortran \
  --flag "-Wall -Wextra -Werror -Wno-compare-reals -Wno-maybe-uninitialized -fimplicit-none" \
  --link-flag "-L$PWD/target/release" | tee target/fortran/test.txt
# fpm can print its usage and exit 0 without running anything: ask for the lines of both tests.
grep -q '^errors: ok' target/fortran/test.txt
grep -q '^hyper: ok' target/fortran/test.txt
grep -q '^division_exact: ok' target/fortran/test.txt
grep -q '^oct: ok' target/fortran/test.txt
grep -qE '^oct replay: [1-9][0-9]* rows' target/fortran/test.txt
grep -qE '^replay: [1-9][0-9]* rows, 0 differ' target/fortran/test.txt
step "Fortran: the example of fortran/README.md prints the output shown there"
LD_LIBRARY_PATH="$PWD/target/release" fpm run -C fortran \
  --link-flag "-L$PWD/target/release" --example quaternions > target/fortran/example.txt
diff <(awk '$0 == "Output:" { m = 1; next } m && $0 == "```" { if (c) exit; c = 1; next } c' fortran/README.md) \
  <(grep -E '^(product|inverse)' target/fortran/example.txt)

step "COBOL: build and test the binding over the C library (cobol/)"
mkdir -p target/cobol
cargo run --offline --locked $J --quiet -p ricemath-algebras-wasm --example fixture_results -- --c-api > target/cobol/fixture_results.tsv
bash cobol/build.sh "$PWD/target/release" "$PWD/target/cobol/fixture_results.tsv"
# The program can end without running anything: ask for the lines of all three programs.
grep -qE '^replay: \+0*[1-9][0-9]* rows, \+0+ differ' target/cobol/replay.txt
grep -q '^errors: ok' target/cobol/errors.txt
grep -q '^hyper: ok' target/cobol/hyper.txt
grep -q '^divu: ok' target/cobol/divu.txt
grep -q '^oct: ok' target/cobol/oct.txt
grep -qE '^oct replay: \+0*[1-9][0-9]* rows' target/cobol/oct.txt
step "COBOL: the example of cobol/README.md prints the output shown there"
diff <(awk '$0 == "Output:" { m = 1; next } m && $0 == "```" { if (c) exit; c = 1; next } c' cobol/README.md) target/cobol/example.txt

step "R: build and install r/ into a temporary library, then run all testthat tests (r/)"
require_tool R
require_tool Rscript
Rscript -e 'if (!requireNamespace("testthat", quietly = TRUE)) quit(status = 1)' >/dev/null 2>&1 || { missing_tool testthat; exit 1; }
rm -rf target/r
mkdir -p target/r/lib target/r/src
cp -R r/. target/r/src/
RICEMATH_CAPI_DIR="$PWD" R CMD INSTALL --no-docs --library=target/r/lib target/r/src
# The tests must run and none may fail or be skipped: a skip would hide a missing fixture folder.
RICEMATH_ALGEBRAS_FIXTURES="$PWD/tests/fixtures" Rscript -e '
  library(testthat)
  .libPaths(c(normalizePath("target/r/lib"), .libPaths()))
  library(ricemathalgebras)
  res <- as.data.frame(test_dir("target/r/src/tests/testthat", reporter = "summary", stop_on_failure = FALSE))
  if (nrow(res) == 0 || any(res$failed > 0) || any(res$error) || any(res$skipped)) quit(status = 1)
  cat("R tests:", sum(res$nb), "expectations,", nrow(res), "tests, 0 failed\n")'

step "MATLAB: generated files match the C header"
M_START=$SECONDS
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
M_BAD=$({ grep -rn 'mh:ignore_style' matlab --include='*.m' | grep -vE 'mh:ignore_style -- [^ ]' || true; grep -rn 'pragma Justify' matlab --include='*.m' | grep -vE 'pragma Justify\(mh_[a-z]+, "[^"]+", "[^" ]' || true; })
if [ -n "$M_BAD" ]; then printf '%s\n' "$M_BAD"; echo "a lint exception needs a reason"; exit 1; fi
mh_style matlab
mh_lint matlab
mh_metric --ci matlab

step "MATLAB: MEX gateway C lint"
M_OCT="$(mkoctfile -p OCTINCLUDEDIR)"
M_FLAGS="-Icapi/include -Imatlab/src -Imatlab/generated"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_FLAGS -isystem "$M_OCT" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_FLAGS -isystem "$M_OCT"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_FLAGS -I "$M_OCT" --suppress="*:$M_OCT/*" matlab/src/mex_core.c
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_FLAGS -isystem "$M_OCT" -c matlab/src/mex_exact.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_exact.c -- -std=c99 $M_FLAGS -isystem "$M_OCT"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $M_FLAGS -I "$M_OCT" --suppress="*:$M_OCT/*" matlab/src/mex_exact.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-algebras-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_algebras_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_algebras_mex.mex
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src matlab/src/mex_exact.c target/release/libricemath_algebras_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_algebras_exact_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-algebras-wasm --example fixture_results -- --c-api > target/matlab/fixture_results.tsv
RICEMATH_ALGEBRAS_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
echo "MATLAB steps: $((SECONDS - M_START)) s"

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
E_START=$SECONDS
step "Excel: functions.json matches the JSDoc"
require_tool node
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else echo "Excel: no excel/tools/addin.mjs"; fi

step "Excel: tsc --strict --noEmit"
if command -v tsc >/dev/null; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly \
      --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
      --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else missing_tool @types/node; exit 1; fi
else missing_tool tsc; exit 1; fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
python3 -I - <<'EXCEL_LINT'
import pathlib
import re
for path in sorted(pathlib.Path('excel').rglob('*')):
    if path.suffix not in {'.ts', '.js', '.mjs', '.cjs'}:
        continue
    for line, text in enumerate(path.read_text().splitlines(), 1):
        if re.search(r'\beslint-disable', text) and not re.fullmatch(
            r'\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*', text
        ):
            raise SystemExit(f'{path}:{line}: lint exception needs a rule and -- reason')
EXCEL_LINT
if command -v eslint >/dev/null && [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
  eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
else missing_tool "eslint or typescript-eslint"; exit 1; fi
if command -v prettier >/dev/null; then
  prettier --config excel/package.json --check excel
else missing_tool prettier; exit 1; fi

step "Excel: manifest check"
require_tool node
if [ -f excel/manifest.xml ] && [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs check-manifest
else echo "Excel: no manifest or add-in script"; fi

step "Excel: custom functions under Node over the wasm module"
E_TARGETS=$(rustup target list --installed)
if command -v node >/dev/null && grep -qx wasm32-unknown-unknown <<< "$E_TARGETS"; then
  RICEMATH_ALGEBRAS_WASM="$PWD/target/wasm/ricemath_algebras_wasm.wasm" \
    RICEMATH_ALGEBRAS_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
    RICEMATH_ALGEBRAS_PART_THREE="$PWD/target/wasm/part_three.tsv" \
    node --experimental-strip-types --test excel/tests/*.test.ts
else missing_tool "node or wasm32-unknown-unknown"; exit 1; fi

step "Excel: add-in build"
require_tool node
require_tool tsc
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "Excel: no excel/tools/addin.mjs"; fi
echo "Excel steps: $((SECONDS - E_START)) s"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_START=$SECONDS
xll_ready() {
  if ! command -v "$XLL_CC" >/dev/null; then missing_tool "$XLL_CC"; exit 1; fi
  local installed
  installed=$(rustup target list --installed) || { missing_tool "rustup target list"; exit 1; }
  if ! grep -qx "$XLL_TARGET" <<< "$installed"; then missing_tool "$XLL_TARGET"; exit 1; fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-algebras-capi
fi
step "XLL: cross build with -Werror"
if xll_ready; then
  mkdir -p target/xll
  XLL_NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-algebras-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
  XLL_NATIVE=${XLL_NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_algebras_capi.a"
  # C11 thread-local storage needs libgcc; ship it inside the XLL, not as a DLL.
  $XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $XLL_NATIVE -o target/xll/ricemath_algebras.xll
  $XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/replay.c "$XLL_LIB" $XLL_NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if xll_ready; then
  if command -v clang-tidy >/dev/null; then
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c -- -std=c11 --target=x86_64-w64-mingw32 -Icapi/include -Iexcel-xll/src -isystem "$($XLL_CC -print-sysroot)/usr/x86_64-w64-mingw32/include"
  else missing_tool clang-tidy; exit 1; fi
  if command -v "cppcheck" >/dev/null; then
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c
  else missing_tool cppcheck; exit 1; fi
fi
step "XLL: UDF harness under wine"
if xll_ready; then
  if command -v wine >/dev/null; then
    cargo run --offline --locked $J --quiet -p ricemath-algebras-wasm --example fixture_results > target/xll/fixture_results.tsv
    cargo run --offline --locked $J --quiet -p ricemath-algebras-wasm --example fixture_results -- --part-three >> target/xll/fixture_results.tsv
    XLL_WINE_START=$SECONDS
    WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_algebras.xll target/xll/fixture_results.tsv tests/fixtures
    echo "XLL harness: $((SECONDS - XLL_WINE_START)) s"
  else missing_tool wine; exit 1; fi
fi
echo "XLL steps: $((SECONDS - XLL_START)) s"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
