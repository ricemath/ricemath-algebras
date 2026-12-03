#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print five module results and one caller-owned error, as in the C99 example."""

import sys

import ricemath_algebras as algebra

sig = [-1]
a = [3.0, 4.0]
x = [4.0, 1.0]
out = [0.0, 0.0]
sys.stdout.write(f"norm: {algebra.norm(sig, a):.15g}\n")
algebra.inverse(sig, a, out)
sys.stdout.write(f"inverse: {out[0]:.15g} {out[1]:.15g}\n")
out[:] = algebra.dual_sqrt(x)
sys.stdout.write(f"dual sqrt: {out[0]:.15g} {out[1]:.15g}\n")
out[:] = algebra.to_null_basis(a)
sys.stdout.write(f"null basis: {out[0]:.15g} {out[1]:.15g}\n")
algebra.exp(sig, [0.0, 0.0], out)
sys.stdout.write(f"exp: {out[0]:.15g} {out[1]:.15g}\n")
try:
    algebra.dual_sqrt(x[:1])
except algebra.InvalidInputError as error:
    sys.stdout.write(
        f"error: code={error.status} kind={error.kind} name={error.kind_name} "
        f"position={error.position} field={error.name} reason={error.reason}\n",
    )
