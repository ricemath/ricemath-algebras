#!/usr/bin/env python3
"""Write docs/images/fano-planes.svg from the oriented triples of the two octonion tables.

Input: the output of `cargo run --example tables triples` (a file name, or `-` for stdin).
Output: the SVG on stdout. Standard library only. The gate compares the output with the file.
"""
import itertools
import math
import sys

R = 16.0  # radius of a point
W, H = 380.0, 360.0


def layout(ox):
    """Positions of the 7 slots: 3 corners, 3 side midpoints, the centre."""
    v = [(ox + 190.0, 40.0), (ox + 30.0, 300.0), (ox + 350.0, 300.0)]
    mid = lambda a, b: ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)
    m01, m12, m20 = mid(v[0], v[1]), mid(v[1], v[2]), mid(v[2], v[0])
    cx = sum(p[0] for p in v) / 3
    cy = sum(p[1] for p in v) / 3
    return [v[0], v[1], v[2], m01, m12, m20, (cx, cy)], (cx, cy)


# Slots: 0..2 corners, 3 = m01, 4 = m12, 5 = m20, 6 = centre. Each line lists its slots in
# geometric order along the line; the last one marks the circle.
LINES = [(0, 3, 1), (1, 4, 2), (2, 5, 0), (0, 4, 6), (1, 5, 6), (2, 3, 6), (3, 4, 5)]


def assign(triples):
    sets = {frozenset(t) for t in triples}
    for perm in itertools.permutations(range(1, 8)):
        if all(frozenset(perm[s] for s in line) in sets for line in LINES):
            return perm
    raise SystemExit("no Fano layout for these triples")


def f(x):
    return f"{x:.1f}"


def shorten(p, q, d):
    L = math.hypot(q[0] - p[0], q[1] - p[1])
    k = d / L
    return (p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k)


def plane(name, triples, ox):
    pos, centre = layout(ox)
    perm = assign(triples)
    out = [f'<g id="{name}">']
    out.append(f'<text x="{f(ox + 190)}" y="20" text-anchor="middle" font-size="16" font-family="sans-serif">{name}</text>')
    circle_r = math.hypot(pos[3][0] - centre[0], pos[3][1] - centre[1])
    out.append(f'<circle cx="{f(centre[0])}" cy="{f(centre[1])}" r="{f(circle_r)}" fill="none" stroke="#999" stroke-width="1"/>')
    for line in LINES:
        label = [perm[s] for s in line]
        t = next(t for t in triples if frozenset(t) == frozenset(label))
        # cyclic order of t: forward if the geometric order is a rotation of t.
        k = t.index(label[0])
        forward = [t[(k + 1) % 3], t[(k + 2) % 3]] == [label[1], label[2]]
        if line == (3, 4, 5):
            ang = [math.atan2(pos[s][1] - centre[1], pos[s][0] - centre[0]) for s in line]
            order = list(line) if forward else list(reversed(line))
            for a, b in zip(order, order[1:] + order[:1]):
                a0 = math.atan2(pos[a][1] - centre[1], pos[a][0] - centre[0])
                b0 = math.atan2(pos[b][1] - centre[1], pos[b][0] - centre[0])
                delta = (b0 - a0 + math.pi) % (2 * math.pi) - math.pi
                sweep = 1 if delta > 0 else 0
                margin = (R + 3) / circle_r * (1 if delta > 0 else -1)
                p = (centre[0] + circle_r * math.cos(a0 + margin), centre[1] + circle_r * math.sin(a0 + margin))
                q = (centre[0] + circle_r * math.cos(b0 - margin), centre[1] + circle_r * math.sin(b0 - margin))
                out.append(f'<path d="M {f(p[0])} {f(p[1])} A {f(circle_r)} {f(circle_r)} 0 0 {sweep} {f(q[0])} {f(q[1])}" fill="none" stroke="#c00" stroke-width="2" marker-end="url(#arrow)"/>')
            continue
        order = list(line) if forward else list(reversed(line))
        for a, b in zip(order, order[1:]):
            p = shorten(pos[a], pos[b], R + 3)
            q = shorten(pos[b], pos[a], R + 3)
            out.append(f'<line x1="{f(p[0])}" y1="{f(p[1])}" x2="{f(q[0])}" y2="{f(q[1])}" stroke="#c00" stroke-width="2" marker-end="url(#arrow)"/>')
    for s, (x, y) in enumerate(pos):
        out.append(f'<circle cx="{f(x)}" cy="{f(y)}" r="{f(R)}" fill="#fff" stroke="#000" stroke-width="1.5"/>')
        out.append(f'<text x="{f(x)}" y="{f(y + 5)}" text-anchor="middle" font-size="14" font-family="sans-serif">e{perm[s]}</text>')
    out.append("</g>")
    return out


def main():
    src = sys.stdin if sys.argv[1] == "-" else open(sys.argv[1], encoding="utf-8")
    tables = {}
    for line in src.read().splitlines():
        name, *nums = line.split()
        tables.setdefault(name, []).append([int(n) for n in nums])
    d, c = tables["DOUBLING"], tables["CYCLING"]
    out = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {f(2 * W)} {f(H)}" width="{f(2 * W)}" height="{f(H)}" role="img" aria-labelledby="t d">',
        "<title id=\"t\">Fano planes of the octonion tables DOUBLING and CYCLING</title>",
        "<desc id=\"d\">Two Fano planes side by side. Each has seven points e1 to e7 and seven lines: three sides, three medians and a circle. An arrow on a line gives the cyclic order of its oriented triple: for a triple (a, b, c), e_a e_b = e_c. The left plane is the table DOUBLING of this crate, the right plane is the table CYCLING.</desc>",
        "<defs><marker id=\"arrow\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"7\" markerHeight=\"7\" orient=\"auto\"><path d=\"M 0 0 L 10 5 L 0 10 z\" fill=\"#c00\"/></marker></defs>",
        f'<rect width="{f(2 * W)}" height="{f(H)}" fill="#fff"/>',
    ]
    out += plane("DOUBLING", d, 0.0)
    out += plane("CYCLING", c, W)
    out.append("</svg>")
    print("\n".join(out))


main()
