"""Generate rotation references with high precision and independent scipy values.

Only values are taken from scipy; no library implementation is read or ported.
Existing fixture files and generator sources are never rewritten.
"""

import argparse
import hashlib
import platform
from pathlib import Path

import mpmath as mp
import numpy as np
import scipy
from scipy.spatial.transform import Rotation

ROOT = Path(__file__).resolve().parents[2]
ORDERS = ("xyz", "xzy", "yxz", "yzx", "zxy", "zyx", "xyx", "xzx", "yxy", "yzy", "zxz", "zyz")


def hamilton(a, b):
    """The quaternion product from its scalar and cross-product definition."""
    scalar = a[0] * b[0] - sum(a[i] * b[i] for i in range(1, 4))
    vector = [a[0] * b[i] + b[0] * a[i] for i in range(1, 4)]
    cross = [a[2] * b[3] - a[3] * b[2], a[3] * b[1] - a[1] * b[3],
             a[1] * b[2] - a[2] * b[1]]
    return [scalar] + [x + y for x, y in zip(vector, cross, strict=True)]


def normalized(a):
    """Euclidean unit vector in high precision."""
    length = mp.sqrt(sum(x * x for x in a))
    return [x / length for x in a]


def rodrigues(q):
    """Build R from axis-angle Rodrigues, independently of quaternion matrix entries."""
    q = normalized(q)
    s = mp.sqrt(sum(x * x for x in q[1:]))
    if not s:
        return mp.eye(3)
    x, y, z = [v / s for v in q[1:]]
    skew = mp.matrix([[0, -z, y], [z, 0, -x], [-y, x, 0]])
    angle = 2 * mp.atan2(s, q[0])
    return mp.eye(3) + mp.sin(angle) * skew + (1 - mp.cos(angle)) * skew * skew


def flatten(a):
    """Flatten an mpmath matrix row-major."""
    return [a[i, j] for i in range(a.rows) for j in range(a.cols)]


def main():
    """Write two typed tables and replace only their own manifest entries."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    mp.mp.dps = 90
    outputs = []
    for dtype, suffix in [(np.float64, ""), (np.float32, "_f32")]:
        rows = []

        def typed(values):
            return [mp.mpf(float(dtype(v))) for v in values]

        def emit(fn, inputs, oracle, external):
            o, x = list(oracle), list(external)
            assert len(o) == len(x)
            assert all(abs(float(a) - float(b)) < 2e-12 for a, b in zip(o, x, strict=True)), fn
            encode = lambda values: ";".join(repr(float(v)) for v in values)
            rows.append([fn, "|".join(encode(v) for v in inputs), encode(o), encode(x)])

        q = typed([2, -3, 1, 4])
        p = typed([1, 2, -4, 3])
        v = typed([1.25, -0.5, 2])
        unit_q = normalized(q)
        rotation = Rotation.from_quat([float(x) for x in unit_q[1:] + unit_q[:1]])
        r = rodrigues(q)
        emit("rotation_to_matrix", [q], flatten(r), rotation.as_matrix().ravel())
        emit("rotate", [q, v], r * mp.matrix(v), rotation.apply([float(x) for x in v]))
        for order in ORDERS:
            angles = typed([0.3, 0.7, -1.2])
            result = [mp.mpf(1), mp.mpf(0), mp.mpf(0), mp.mpf(0)]
            for axis, angle in zip(order, angles, strict=True):
                part = [mp.cos(angle / 2), mp.mpf(0), mp.mpf(0), mp.mpf(0)]
                part["xyz".index(axis) + 1] = mp.sin(angle / 2)
                result = hamilton(part, result)
            external = Rotation.from_euler(order, [float(x) for x in angles]).as_quat()
            emit("from_euler_" + order, [angles], result, list(external[3:]) + list(external[:3]))
        for axis in [[1, 0, 0], [0, 1, 0], [0, 0, 1], [1, 2, -3]]:
            for angle in [0, 1e-12, 0.6, float(mp.pi)]:
                axis = typed(axis)
                angle = typed([angle])[0]
                vector = [angle * x for x in normalized(axis)]
                quaternion = [mp.cos(angle / 2)] + [x * mp.sin(angle / 2) for x in normalized(axis)]
                external = Rotation.from_rotvec([float(x) for x in vector]).as_quat()
                emit("from_axis_angle", [axis, [angle]], quaternion, list(external[3:]) + list(external[:3]))
                vector = typed(vector)
                length = mp.sqrt(sum(x * x for x in vector))
                oracle = ([mp.cos(length / 2)] + [x * mp.sin(length / 2) / length for x in vector]
                          if length else [1, 0, 0, 0])
                external = Rotation.from_rotvec([float(x) for x in vector]).as_quat()
                emit("from_rotation_vector", [vector], oracle, list(external[3:]) + list(external[:3]))
        quaternions = [normalized(q), normalized(p)]
        weights = typed([2, 3])
        a = mp.matrix(4, 4)
        for quaternion, weight in zip(quaternions, weights, strict=True):
            column = mp.matrix(quaternion)
            a += weight * column * column.T
        _, eigenvectors = mp.eigsy(a)
        oracle = [eigenvectors[i, 3] for i in range(4)]
        external = Rotation.from_quat([[float(x) for x in t[1:] + t[:1]] for t in quaternions]).mean([2, 3]).as_quat()
        external = list(external[3:]) + list(external[:3])
        if sum(float(x) * y for x, y in zip(oracle, external, strict=True)) < 0:
            external = [-x for x in external]
        emit("mean_rotation", [q, p, weights], oracle, external)
        path = ROOT / "tests" / "fixtures" / f"rotation{suffix}.tsv"
        header = ["# generator: tools/oracle/gen_rotation.py version 1",
                  f"# Python {platform.python_version()}; mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; sympy unused",
                  f"# date: {args.date}; O: 90-digit definitions; X: scipy Rotation values only",
                  "# bound: 256 * caller epsilon * max(1,abs(reference)); quaternion comparison allows either sign",
                  "function\targs\to\tx"]
        path.write_text("\n".join(header + ["\t".join(row) for row in rows]) + "\n", encoding="utf-8")
        outputs.append((path, len(rows)))
    outputs.append((Path(__file__), 0))
    manifest = ROOT / "tests" / "fixtures" / "MANIFEST"
    own = {str(path.relative_to(ROOT)) for path, _ in outputs}
    lines = [line for line in manifest.read_text(encoding="utf-8").splitlines()
             if not line.strip() or line.startswith("#") or line.split()[-1] not in own]
    for path, count in outputs:
        lines.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()} {count} {path.relative_to(ROOT)}")
    manifest.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
