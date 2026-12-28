#!/usr/bin/env bash
# Build the C library, test the Swift package and compare the example with the page.
set -euo pipefail
command -v swift >/dev/null 2>&1 || {
  echo "SKIPPED: Swift: swift is not installed, nothing was tested"
  exit 0
}
cd "$(dirname "$0")/.."

python3 -I tools/gen_swift.py --check
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-algebras-capi
mkdir -p target/swift
lib="$PWD/target/release"
link=(
  -Xlinker -L -Xlinker "$lib"
  -Xlinker -rpath -Xlinker "$lib"
  -Xswiftc -warnings-as-errors
)
# The Java step reads tests/fixtures directly. It writes no replay file.
set +e
out=$(swift test --package-path swift --scratch-path "$PWD/target/swift" \
  --disable-sandbox "${link[@]}" 2>&1)
code=$?
set -e
printf '%s\n' "$out"
if printf '%s\n' "$out" | grep -E -q '([0-9]+ skipped|Test skipped|XCTSkip)'; then
  echo "swift/gate.sh: a test was skipped" >&2
  exit 1
fi
total=0
nums=$(printf '%s\n' "$out" | sed -n 's/.*Executed \([0-9][0-9]*\) test.*/\1/p')
for n in $nums; do
  total=$((total + n))
done
if [ "$total" -lt 1 ]; then
  echo "swift/gate.sh: no executed test" >&2
  exit 1
fi
if [ "$code" -ne 0 ]; then
  exit "$code"
fi

example=$(swift run --package-path swift --scratch-path "$PWD/target/swift" \
  --disable-sandbox "${link[@]}" RiceMathAlgebrasExample)
python3 -I - "$example" <<'PY'
import pathlib
import sys

got = sys.argv[1]
text = pathlib.Path("swift/README.md").read_text()
start = text.index("## Example\n")
rest = text[start:]
end = rest.find("\n## ", 1)
section = rest if end < 0 else rest[:end]
blocks = []
mark = 0
while True:
    open_at = section.find("```", mark)
    if open_at < 0:
        break
    line_end = section.find("\n", open_at)
    kind = section[open_at + 3 : line_end].strip()
    close = section.find("```", line_end + 1)
    body = section[line_end + 1 : close]
    blocks.append((kind, body))
    mark = close + 3
kinds = [kind for kind, _body in blocks]
if kinds[:2] != ["swift", "text"]:
    message = "swift/gate.sh: the example section has no swift block then text block"
    raise SystemExit(message)
want = blocks[1][1].strip("\n")
if got.strip("\n") != want:
    message = "swift/gate.sh: the example output differs from the page"
    print(message)
    print("--- got ---")
    print(got)
    print("--- want ---")
    print(want)
    raise SystemExit(1)
print("swift/gate.sh: example matches the page")
PY
