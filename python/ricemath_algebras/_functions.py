# Copyright (c) 2026 Kevin J. Rice
"""Table-driven wrappers preserving Rust parameter names and output semantics."""

import ctypes as ct
from collections.abc import Callable, MutableSequence, Sequence
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, PROTOTYPES, ErrorDetail

MAX_DIMENSION = 64
FUNCTIONS = {"basis_product": "sig i j", "mul": "sig a b out", "conj": "sig a out"}
FUNCTIONS["inverse"] = "sig a out"
FUNCTIONS.update(dict.fromkeys(["div_right", "div_left", "commutator"], "sig a b out"))
FUNCTIONS["associator"] = "sig a b c out"
MOUFANG = ("moufang_left", "moufang_right", "moufang_middle")
FUNCTIONS.update(dict.fromkeys(MOUFANG, "sig x y z out"))
FUNCTIONS["norm"] = "sig a"
DUAL_NAMES = "sin cos tan sinh cosh tanh atan sqrt powf asin acos asinh acosh atanh exp_m1 ln_1p"
FUNCTIONS.update(dict.fromkeys(("dual_" + name for name in DUAL_NAMES.split()), "x"))
FUNCTIONS["dual_powf"] = "x p"

PART2 = dict.fromkeys(
    ["exp", "ln", "sin", "cos", "sinh", "cosh", "left_mul_matrix", "right_mul_matrix"],
    "sig a out",
)
PART2["powf"] = "sig a p out"
PART2.update({"cross7": "u v", "two_term_zero_divisors": "sig out"})
PART2["is_zero_divisor_pair"] = "sig a b"
PART2.update(
    dict.fromkeys(
        (
            "is_" + n
            for n in ("commutative", "associative", "alternative", "flexible", "composition")
        ),
        "sig",
    ),
)
PART2.update(
    dict.fromkeys(["split_polar", "to_null_basis", "split_sqrt", "split_sin", "split_cos"], "z"),
)
PART2.update({"from_null_basis": "p", "split_from_polar": "rho phi"})
PART2.update(dict.fromkeys(["split_quaternion_to_matrix", "split_quaternion_kind"], "q"))
PART2["split_quaternion_from_matrix"] = "m"


def buffers(name: str, bound: dict, abi: str) -> list:
    """Build buffers, checking fixed lengths before passing pointers to C."""
    cargs = []
    remaining = abi
    for key, original in bound.items():
        value = original
        kind, remaining = remaining[0], remaining[1:]
        if kind == "d":
            cargs.append(value)
            continue
        if key == "sig" and any(v not in (-1, 0, 1) for v in value):
            value = [2]
        if kind == "P":
            pair_type = ct.c_int8 * 6
            buffer = (pair_type * len(original))(*(pair_type(*pair) for pair in original))
        else:
            scalar = ct.c_int8 if key == "sig" else ct.c_double
            buffer = (scalar * len(value))(*value)
        cargs.append(buffer)
        if remaining.startswith("z"):
            cargs.append(len(value))
            remaining = remaining[1:]
        else:
            size = 7 if name == "cross7" else 4 if "quaternion" in name else 2
            if len(value) != size:
                message = f"{name}: {key} must hold exactly {size} coefficients"
                raise ValueError(message)
    return cargs


def part2_call(name: str, bound: dict, native: Callable, abi: str) -> object:
    """Call the typed ABI and copy outputs only after success."""
    cargs = buffers(name, bound, abi)
    detail = ErrorDetail()
    if name.startswith("is_") or name == "split_quaternion_kind":
        scalar_result = ct.c_int32() if name.startswith("is_") else ct.c_int8()
        check(native(*cargs, ct.byref(scalar_result), ct.byref(detail)), detail)
        return bool(scalar_result.value) if name.startswith("is_") else scalar_result.value
    if "out" in bound:
        result = cargs[-2]
    else:
        size = 7 if name == "cross7" else 4 if "quaternion" in name else 2
        result = (ct.c_double * size)()
        cargs.append(result)
    count = ct.c_size_t()
    if name == "two_term_zero_divisors":
        cargs.append(ct.byref(count))
    check(native(*cargs, ct.byref(detail)), detail)
    if name == "two_term_zero_divisors":
        bound["out"][:] = [tuple(pair) for pair in result]
        return count.value
    if "out" in bound:
        bound["out"][:] = tuple(result)
        return None
    return tuple(result)


def legacy_call(name: str, bound: dict, native: Callable) -> object:
    """Preserve the variable-length part-1 ABI and output convention."""
    cargs = []
    for key, original in bound.items():
        value = original
        if key in {"i", "j", "p"}:
            if key != "p" and (not 0 <= value < MAX_DIMENSION):
                value = MAX_DIMENSION
            cargs.append(value)
        else:
            kind = ct.c_int8 if key == "sig" else ct.c_double
            if key == "sig" and any(v not in (-1, 0, 1) for v in value):
                value = [2]
            buffer = (kind * len(value))(*value)
            cargs.extend((buffer, len(value)))
    detail = ErrorDetail()
    if name == "basis_product":
        sign, index = (ct.c_int8(), ct.c_size_t())
        check(native(*cargs, ct.byref(sign), ct.byref(index), ct.byref(detail)), detail)
        return (sign.value, index.value)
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


def annotations_for(name: str, names: list[str]) -> tuple[dict, object]:
    """Describe the public signature with scalar, sequence and result types."""
    types = {"sig": Sequence[int], "out": MutableSequence[float], "i": int, "j": int, "p": float}
    types.update({"rho": float, "phi": float})
    if name == "from_null_basis":
        types["p"] = Sequence[float]
    if name == "two_term_zero_divisors":
        types["out"] = MutableSequence[Sequence[int]]
    annotations = {key: types.get(key, Sequence[float]) for key in names}
    returns = tuple[int, int] if name == "basis_product" else float if name == "norm" else object
    if name in PART2:
        returns = bool if name.startswith("is_") else object
        if name in {"two_term_zero_divisors", "split_quaternion_kind"}:
            returns = int
    return annotations, returns


def factory(name: str, parameters: str) -> Callable[..., object]:
    """Build one checked, annotated function with an inspectable signature."""
    names = parameters.split()
    annotations, returns = annotations_for(name, names)
    kind = Parameter.POSITIONAL_OR_KEYWORD
    signature = Signature(
        [Parameter(key, kind, annotation=annotations[key]) for key in names],
        return_annotation=returns,
    )
    candidates = {name, "cd_" + name, "division_" + name}
    export = next(row[0] for row in PROTOTYPES if row[0] in candidates)
    native = getattr(LIB, "rm_algebras_" + export)

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs).arguments
        if name in PART2:
            abi = next(row[1] for row in PROTOTYPES if row[0] == export)
            return part2_call(name, bound, native, abi)
        return legacy_call(name, bound, native)

    call.__name__ = name
    call.__doc__ = f"Call Rust {name}({', '.join(names)}); raise AlgebrasError on a C failure."
    call.__signature__ = signature
    call.__annotations__ = annotations | {"return": returns}
    return call
