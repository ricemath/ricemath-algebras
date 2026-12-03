# Copyright (c) 2026 Kevin J. Rice
"""Table-driven wrappers preserving Rust parameter names and output semantics."""

import ctypes as ct
from collections.abc import Callable
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, ErrorDetail

FUNCTIONS = {"basis_product": "sig i j", "mul": "sig a b out", "conj": "sig a out"}
FUNCTIONS.update(dict.fromkeys(["inverse"], "sig a out"))
FUNCTIONS.update(dict.fromkeys(["div_right", "div_left", "commutator"], "sig a b out"))
FUNCTIONS["associator"] = "sig a b c out"
FUNCTIONS.update(
    dict.fromkeys(["moufang_left", "moufang_right", "moufang_middle"], "sig x y z out")
)
FUNCTIONS["norm"] = "sig a"
FUNCTIONS.update(
    dict.fromkeys(
        (
            "dual_" + name
            for name in [
                "sin",
                "cos",
                "tan",
                "sinh",
                "cosh",
                "tanh",
                "atan",
                "sqrt",
                "powf",
                "asin",
                "acos",
                "asinh",
                "acosh",
                "atanh",
                "exp_m1",
                "ln_1p",
            ]
        ),
        "x",
    )
)
FUNCTIONS["dual_powf"] = "x p"


def factory(name: str, parameters: str) -> Callable[..., object]:
    """Build one checked, annotated function with an inspectable signature."""
    names = parameters.split()
    signature = Signature([Parameter(key, Parameter.POSITIONAL_OR_KEYWORD) for key in names])
    prefix = "cd_" if name in {"mul", "conj", "norm"} else ""
    if name in {"inverse", "div_right", "div_left", "commutator", "associator"} or name.startswith(
        "moufang_"
    ):
        prefix = "division_"
    native = getattr(LIB, "rm_algebras_" + prefix + name)

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        cargs = []
        for key, original in bound.items():
            value = original
            if key in {"i", "j", "p"}:
                cargs.append(value)
            else:
                kind = ct.c_int8 if key == "sig" else ct.c_double
                if key == "sig" and any(v not in (-1, 0, 1) for v in value):
                    value = [
                        2
                    ]  # Let the C boundary report invalid gammas without integer wrapping.
                buffer = (kind * len(value))(*value)
                cargs.extend((buffer, len(value)))
        detail = ErrorDetail()
        if name == "basis_product":
            sign, index = ct.c_int8(), ct.c_size_t()
            check(native(*cargs, ct.byref(sign), ct.byref(index), ct.byref(detail)), detail)
            return sign.value, index.value
        if name == "norm":
            result = ct.c_double()
            check(native(*cargs, ct.byref(result), ct.byref(detail)), detail)
            return result.value
        if "out" not in bound:
            cargs.extend(((ct.c_double * 2)(), 2))
        check(native(*cargs, ct.byref(detail)), detail)
        result = tuple(cargs[-2])
        if "out" in bound:
            bound["out"][:] = result
            return None
        return result

    call.__name__ = name
    call.__doc__ = f"Call Rust {name}({', '.join(names)}); raise AlgebrasError on a C failure."
    call.__signature__ = signature
    call.__annotations__ = dict.fromkeys(names, object) | {"return": object}
    return call
