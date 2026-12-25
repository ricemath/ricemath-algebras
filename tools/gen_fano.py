"""Write docs/images/fano-planes.svg from the oriented triples of the two octonion tables.

Input: the output of `cargo run --example tables triples` (a file name, or `-` for stdin).
Output: the SVG on stdout. Standard library only. The gate compares the output with the file.
"""

import itertools
import math
import sys
from pathlib import Path

Point = tuple[float, float]
R = 16.0  # radius of a point
W, H = 380.0, 360.0
RED = "#c00"

# Slots: 0..2 corners, 3 = side 0-1, 4 = side 1-2, 5 = side 2-0, 6 = centre. Each line lists
# its slots in geometric order along the line. The last line is the circle.
LINES = [(0, 3, 1), (1, 4, 2), (2, 5, 0), (0, 4, 6), (1, 5, 6), (2, 3, 6), (3, 4, 5)]


def mid(a: Point, b: Point) -> Point:
    """Middle of two points."""
    return ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)


def layout(ox: float) -> tuple[list[Point], Point]:
    """Positions of the 7 slots and the centre, for a plane at x offset ox."""
    v = [(ox + 190.0, 40.0), (ox + 30.0, 300.0), (ox + 350.0, 300.0)]
    centre = (sum(p[0] for p in v) / 3, sum(p[1] for p in v) / 3)
    slots = [*v, mid(v[0], v[1]), mid(v[1], v[2]), mid(v[2], v[0]), centre]
    return slots, centre


def assign(triples: list[list[int]]) -> tuple[int, ...]:
    """Find the unit number of each slot so that every line of the layout is a triple."""
    sets = {frozenset(t) for t in triples}
    for perm in itertools.permutations(range(1, 8)):
        if all(frozenset(perm[s] for s in line) in sets for line in LINES):
            return perm
    msg = "no Fano layout for these triples"
    raise SystemExit(msg)


def f(x: float) -> str:
    """Format a coordinate with one decimal."""
    return f"{x:.1f}"


def shorten(p: Point, q: Point, d: float) -> Point:
    """Return the point at distance d from p on the way to q."""
    k = d / math.hypot(q[0] - p[0], q[1] - p[1])
    return (p[0] + (q[0] - p[0]) * k, p[1] + (q[1] - p[1]) * k)


def arc(centre: Point, r: float, a: float, b: float) -> str:
    """Return an arrow along the circle from angle a to angle b (shortest way)."""
    delta = (b - a + math.pi) % (2 * math.pi) - math.pi
    sign = 1 if delta > 0 else -1
    margin = sign * (R + 3) / r
    p = (centre[0] + r * math.cos(a + margin), centre[1] + r * math.sin(a + margin))
    q = (centre[0] + r * math.cos(b - margin), centre[1] + r * math.sin(b - margin))
    sweep = 1 if sign > 0 else 0
    return (
        f"<path d='M {f(p[0])} {f(p[1])} A {f(r)} {f(r)} 0 0 {sweep} {f(q[0])} {f(q[1])}' "
        f"fill='none' stroke='{RED}' stroke-width='2' marker-end='url(#arrow)'/>"
    )


def plane(name: str, triples: list[list[int]], ox: float) -> list[str]:
    """Return the SVG elements of one Fano plane."""
    pos, centre = layout(ox)
    perm = assign(triples)
    out = [f"<g id='{name}'>"]
    out.append(
        f"<text x='{f(ox + 190)}' y='20' text-anchor='middle' font-size='16' "
        f"font-family='sans-serif'>{name}</text>"
    )
    r = math.hypot(pos[3][0] - centre[0], pos[3][1] - centre[1])
    out.append(
        f"<circle cx='{f(centre[0])}' cy='{f(centre[1])}' r='{f(r)}' fill='none' stroke='#999'/>"
    )
    for line in LINES:
        label = [perm[s] for s in line]
        t = next(t for t in triples if frozenset(t) == frozenset(label))
        k = t.index(label[0])
        forward = [t[(k + 1) % 3], t[(k + 2) % 3]] == label[1:]
        order = list(line) if forward else list(reversed(line))
        if line == LINES[-1]:
            angles = [math.atan2(pos[s][1] - centre[1], pos[s][0] - centre[0]) for s in order]
            out.extend(
                arc(centre, r, a, b)
                for a, b in zip(angles, [*angles[1:], angles[0]], strict=True)
            )
            continue
        for a, b in itertools.pairwise(order):
            p = shorten(pos[a], pos[b], R + 3)
            q = shorten(pos[b], pos[a], R + 3)
            out.append(
                f"<line x1='{f(p[0])}' y1='{f(p[1])}' x2='{f(q[0])}' y2='{f(q[1])}' "
                f"stroke='{RED}' stroke-width='2' marker-end='url(#arrow)'/>"
            )
    for s, (x, y) in enumerate(pos):
        out.extend(
            (
                (
                    f"<circle cx='{f(x)}' cy='{f(y)}' r='{f(R)}' fill='#fff' stroke='#000' "
                    "stroke-width='1.5'/>"
                ),
                (
                    f"<text x='{f(x)}' y='{f(y + 5)}' text-anchor='middle' font-size='14' "
                    f"font-family='sans-serif'>e{perm[s]}</text>"
                ),
            )
        )
    out.append("</g>")
    return out


def main() -> None:
    """Read the triples and print the SVG."""
    source = sys.argv[1]
    text = sys.stdin.read() if source == "-" else Path(source).read_text(encoding="utf-8")
    tables: dict[str, list[list[int]]] = {}
    for line in text.splitlines():
        name, *nums = line.split()
        tables.setdefault(name, []).append([int(n) for n in nums])
    desc = (
        "Two Fano planes side by side. Each has seven points e1 to e7 and seven lines: "
        "three sides, three medians and a circle. An arrow on a line gives the cyclic order "
        "of its oriented triple: for a triple (a, b, c), e_a e_b = e_c. The left plane is "
        "the table DOUBLING of this crate, the right plane is the table CYCLING."
    )
    marker = (
        "<marker id='arrow' viewBox='0 0 10 10' refX='9' refY='5' markerWidth='7' "
        f"markerHeight='7' orient='auto'><path d='M 0 0 L 10 5 L 0 10 z' fill='{RED}'/></marker>"
    )
    out = [
        (
            f"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 {f(2 * W)} {f(H)}' "
            f"width='{f(2 * W)}' height='{f(H)}' role='img' aria-labelledby='t d'>"
        ),
        "<title id='t'>Fano planes of the octonion tables DOUBLING and CYCLING</title>",
        f"<desc id='d'>{desc}</desc>",
        f"<defs>{marker}</defs>",
        f"<rect width='{f(2 * W)}' height='{f(H)}' fill='#fff'/>",
        *plane("DOUBLING", tables["DOUBLING"], 0.0),
        *plane("CYCLING", tables["CYCLING"], W),
        "</svg>",
    ]
    sys.stdout.write("\n".join(out) + "\n")


main()
