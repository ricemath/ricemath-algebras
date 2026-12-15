"""Split long physical lines inside non-raw strings with backslash-newline (value-preserving)."""

import ast
import io
import pathlib
import sys
import tokenize

path = pathlib.Path(sys.argv[1])
src = path.read_text()
before = ast.dump(ast.parse(src))
lines = src.split("\n")
spans = []  # (srow, scol, erow, ecol, is_f)
depth = 0
start = None
for t in tokenize.generate_tokens(io.StringIO(src).readline):
    if t.type == tokenize.FSTRING_START:
        if depth == 0:
            start = t
        depth += 1
    elif t.type == tokenize.FSTRING_END:
        depth -= 1
        if depth == 0:
            spans.append((*start.start, *t.end, True, start.string))
    elif t.type == tokenize.STRING and depth == 0:
        spans.append((*t.start, *t.end, False, t.string))

# allowed[row] = list of (c0, c1, is_f): interior columns where a split may happen
allowed = {}
for sr, sc, er, ec, isf, text in spans:
    prefix = text[: len(text) - len(text.lstrip("rRbBfFuU"))]
    if "r" in prefix.lower():
        continue
    for row in range(sr, er + 1):
        c0 = sc if row == sr else 0
        c1 = ec if row == er else len(lines[row - 1])
        allowed.setdefault(row, []).append((c0, c1, isf))

new_lines = []
count = 0
for i, line in enumerate(lines, start=1):
    if len(line) <= 100 or i not in allowed:
        new_lines.append(line)
        continue
    cuts = []
    for c0, c1, isf in allowed[i]:
        d = 0
        for c in range(c0, c1):
            ch = line[c]
            if isf and ch == "{":
                d += 1
            elif isf and ch == "}":
                d -= 1
            elif ch == " " and d == 0 and c > c0 + 3 and line[c - 1] != "\\":
                cuts.append(c)
    cuts = sorted(set(cuts))
    pieces = []
    last = 0
    prev_ok = None
    for c in cuts:
        # cut after the space at column c
        if c + 1 - last > 96 and prev_ok is not None and prev_ok > last:
            pieces.append(line[last : prev_ok + 1])
            last = prev_ok + 1
        if c + 1 - last <= 96:
            prev_ok = c
    if len(line) - last > 98 and prev_ok is not None and prev_ok > last:
        pieces.append(line[last : prev_ok + 1])
        last = prev_ok + 1
    pieces.append(line[last:])
    if len(pieces) > 1:
        count += 1
    new_lines.append("\\\n".join(pieces))
out = "\n".join(new_lines)
assert ast.dump(ast.parse(out)) == before
path.write_text(out)
print(count, "lines split")
