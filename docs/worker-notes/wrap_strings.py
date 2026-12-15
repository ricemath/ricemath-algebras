"""Wrap long plain string literals into parenthesised implicit concatenations (AST-preserving)."""

import ast
import io
import pathlib
import sys
import tokenize

path = pathlib.Path(sys.argv[1])
src = path.read_text()
before = ast.dump(ast.parse(src))
lines = src.split("\n")
edits = []
for t in tokenize.generate_tokens(io.StringIO(src).readline):
    if t.type != tokenize.STRING or t.start[0] != t.end[0]:
        continue
    row = t.start[0]
    if len(lines[row - 1]) <= 100:
        continue
    s = t.string
    if not s.startswith('"') or s.startswith('"""') or "\\" in s:
        continue
    body = s[1:-1]
    if len(body) < 40:
        continue
    width = max(100 - t.start[1] - 8, 40)
    parts = []
    cur = ""
    for w in body.split(" "):
        cand = w if not cur else cur + " " + w
        if len(cand) > width and cur:
            parts.append(cur + " ")
            cur = w
        else:
            cur = cand
    parts.append(cur)
    if len(parts) < 2:
        continue
    edits.append((row, t.start[1], t.end[1], parts))
for row, c0, c1, parts in sorted(edits, reverse=True):
    line = lines[row - 1]
    new = "(" + " ".join('"' + p + '"' for p in parts) + ")"
    lines[row - 1] = line[:c0] + new + line[c1:]
out = "\n".join(lines)
assert ast.dump(ast.parse(out)) == before
path.write_text(out)
print(len(edits), "edits")
