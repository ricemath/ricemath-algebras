"""Write wasm/js/README.md. Each printed result comes from a run of the built module under Node.

Usage: python3 wasm/tests/gen_readme.py <repository root>   (needs \
target/wasm/ricemath_algebras_wasm.wasm)
The plain words of each function are copied from docs/pages/functions.md.
"""

import asyncio
import pathlib
import re
import runpy
import shutil
import sys
import tempfile
from types import SimpleNamespace

ROOT = pathlib.Path(sys.argv[1]).resolve()
cp = SimpleNamespace(**runpy.run_path(str(ROOT / "tools/check_pages.py")))

fx = (ROOT / "docs/pages/functions.md").read_text()
plain_all = {}
for sec_name, sec in cp.sections(fx).items():
    found = cp.PLAIN.search(sec)
    if found:
        plain_all[sec_name] = found.group(0).strip()
desc = re.search(r"## In plain words\n\n(.*?)\n\n", fx, re.DOTALL).group(1)

TSC = shutil.which("tsc") or "tsc"
NODE = shutil.which("node") or "node"

SIG = (
    "sig",
    "`number[]`",
    "none",
    "The algebra: a list of gammas, each -1, 0 or 1.",
    "0 to 6 values",
)


def el(n: str, what: str = "An element.") -> tuple[str, ...]:
    """Return the input row of an element."""
    return (n, "`number[]`", "none", what, "Exactly `2 ** sig.length` finite numbers")


def num(n: str, what: str, lim: str = "Finite") -> tuple[str, ...]:
    """Return the input row of a number."""
    return (n, "`number`", "none", what, lim)


E_SIG = (
    "`INVALID_INPUT`: `sig` is not valid, a list has the wrong length, or a number is NaN "
    "or infinity. Correct the input."
)
E_NV = (
    "`NO_VALUE`: a result is too big or has no finite value. Use smaller numbers or another input."
)
E_ELEM = [E_SIG, E_NV]
E_NONE = ["`INVALID_INPUT`: `sig` is not valid. Use a list of 0 to 6 values that are -1, 0 or 1."]
E_DUAL = [
    (
        "`INVALID_INPUT`: `x` does not have 2 numbers, or a number is NaN or infinity. Pass "
        "`[value, slope]` with finite numbers."
    ),
    (
        "`NO_VALUE`: `value` is outside the domain of the function, or a step gives no finite "
        "number. Use a `value` inside the domain."
    ),
]
Q = "[-1, -1]"
OCT = "[-1, -1, -1]"
S16 = "[-1, -1, -1, -1]"
dualres = (
    "An object `{ value, derivative }`: the value of the function and its slope times "
    "the input slope. No unit."
)


def dual(
    js: str, snake: str, domain: str, ex: list[str], method: str, **opts: object
) -> dict[str, object]:
    """Describe a function of one dual number; `opts` may hold `extra`."""
    extra = opts.pop("extra", ())
    if opts:
        raise TypeError(sorted(opts))
    return {
        "js": js,
        "snake": snake,
        "call": f"m.f64.{js}(x{''.join(', ' + e[0] for e in extra)})",
        "inputs": [
            (
                "x",
                "`number[]`",
                "none",
                "A dual number `[value, slope]`.",
                "2 finite numbers" + ("; " + domain if domain else ""),
            ),
            *list(extra),
        ],
        "result": dualres,
        "errors": E_DUAL,
        "ex": ex,
        "method": method,
    }


def matf(js: str, snake: str, ex: list[str]) -> dict[str, object]:
    """Describe a function that returns a matrix."""
    side = (
        "Fills each column with the product of `a` and one basic block."
        if "left" in js.lower()
        else "Fills each column with the product of one basic block and `a`."
    )
    return {
        "js": js,
        "snake": snake,
        "call": f"m.f64.{js}(sig, a)",
        "inputs": [SIG, el("a")],
        "result": (
            "`number[]`: the matrix in row order, `n * n` numbers with `n = 2 ** "
            "sig.length`. Frozen array."
        ),
        "errors": E_ELEM,
        "ex": ex,
        "method": side,
    }


def elf(
    js: str, snake: str, what_ret: str, ex: list[str], method: str, **opts: object
) -> dict[str, object]:
    """Describe a function of one element; `opts` may hold `extra`, `plain` and `nv`."""
    extra = opts.pop("extra", ())
    plain = opts.pop("plain", None)
    nv = opts.pop("nv", E_NV)
    if opts:
        raise TypeError(sorted(opts))
    ins = [SIG, el("a"), *list(extra)]
    return {
        "js": js,
        "snake": snake,
        "call": f"m.f64.{js}(" + ", ".join(i[0] for i in ins) + ")",
        "inputs": ins,
        "result": "`number[]`: " + what_ret + " Frozen array of `2 ** sig.length` numbers.",
        "errors": [E_SIG, nv],
        "ex": ex,
        "method": method,
        "plain": plain,
    }


def prop(js: str, snake: str, ex: list[str], method: str) -> dict[str, object]:
    """Describe a function that tests a property of the algebra."""
    return {
        "js": js,
        "snake": snake,
        "call": f"m.f64.{js}(sig)",
        "inputs": [SIG],
        "result": "`boolean`: `true` or `false`.",
        "errors": E_NONE,
        "ex": ex,
        "method": method,
    }


def three(js: str, ex: list[str], method: str, plain: str, what: str) -> dict[str, object]:
    """Describe a function of three elements."""
    return {
        "js": js,
        "snake": "",
        "call": f"m.f64.{js}(sig, a, b, c)",
        "inputs": [SIG, el("a"), el("b"), el("c")],
        "result": "`number[]`: " + what + " Frozen array of `2 ** sig.length` numbers.",
        "errors": E_ELEM,
        "ex": ex,
        "method": method,
        "plain": plain,
    }


oa, ob, oc = "[1, 2, 0, 0, 0, 0, 0, 0]", "[0, 1, 1, 0, 0, 0, 0, 0]", "[0, 0, 1, 1, 1, 0, 0, 0]"
F = [
    {
        "js": "basisProduct",
        "snake": "basis_product",
        "call": "m.f64.basisProduct(sig, i, j)",
        "inputs": [
            SIG,
            (
                "i",
                "`number`",
                "none",
                "Number of the first basic block.",
                "Whole number, 0 up to `2 ** sig.length - 1`",
            ),
            ("j", "`number`", "none", "Number of the second basic block.", "Same as `i`"),
        ],
        "result": (
            "An object `{ sign, index }`: `sign` is 1, -1 or 0 (0 when the algebra has "
            "a zero square) and `index` is the number of the resulting block. No unit."
        ),
        "errors": [
            (
                "`INVALID_INPUT`: `i` or `j` is outside its range, or `sig` is not valid. Pass "
                "block numbers below `2 ** sig.length`."
            )
        ],
        "ex": [f"console.log(m.f64.basisProduct({Q}, 1, 2));"],
        "method": "Follows the doubling rule block by block.",
    },
    {
        "js": "cdMul",
        "snake": "mul",
        "call": "m.f64.cdMul(sig, a, b)",
        "inputs": [SIG, el("a"), el("b")],
        "result": "`number[]`: the product, `2 ** sig.length` numbers. Frozen array.",
        "errors": E_ELEM,
        "ex": [
            f"console.log(m.f64.cdMul({Q}, [0, 1, 0, 0], [0, 0, 1, 0]));",
            f"console.log(m.f64.cdMul({Q}, [1, 2, 3, 4], [5, 6, 7, 8]));",
        ],
        "method": "Cayley-Dickson product: it follows the doubling rule.",
    },
    {
        "js": "cdConj",
        "snake": "conj",
        "call": "m.f64.cdConj(sig, a)",
        "inputs": [SIG, el("a")],
        "result": "`number[]`: the conjugate, `2 ** sig.length` numbers. Frozen array.",
        "errors": E_ELEM,
        "ex": [f"console.log(m.f64.cdConj({Q}, [1, 2, 3, 4]));"],
        "method": "Keeps the real part and changes the sign of every other part.",
    },
    {
        "js": "cdNorm",
        "snake": "norm",
        "call": "m.f64.cdNorm(sig, a)",
        "inputs": [SIG, el("a")],
        "result": "`number`: the norm of `a`. The unit is the square of the unit of `a`.",
        "errors": E_ELEM,
        "ex": [f"console.log(m.f64.cdNorm({Q}, [1, 2, 3, 4]));"],
        "method": "Adds each part squared, weighted by the signature.",
    },
    elf(
        "divisionInverse",
        "inverse",
        "the inverse of `a`.",
        [f"console.log(m.f64.divisionInverse({Q}, [1, 2, 3, 4]));"],
        "Divides the conjugate by the norm.",
        nv=(
            "`NO_VALUE`: `a` is zero, its norm is zero, or a step gives no finite number. Pass "
            "an element with a norm that is not zero."
        ),
    ),
    {
        "js": "divisionDivRight",
        "snake": "div_right",
        "call": "m.f64.divisionDivRight(sig, a, b)",
        "inputs": [SIG, el("a"), el("b", "An element with a norm that is not zero.")],
        "result": "`number[]`: the answer `x` of `x * b = a`. Frozen array.",
        "errors": [
            E_SIG,
            (
                "`NO_VALUE`: `b` has a norm of zero, or a step gives no finite number. Pass a `b` "
                "with a norm that is not zero."
            ),
        ],
        "ex": [f"console.log(m.f64.divisionDivRight({Q}, [1, 2, 3, 4], [0, 1, 0, 0]));"],
        "method": "Multiplies `a` by the inverse of `b` on the right side.",
    },
    {
        "js": "divisionDivLeft",
        "snake": "div_left",
        "call": "m.f64.divisionDivLeft(sig, a, b)",
        "inputs": [SIG, el("a"), el("b", "An element with a norm that is not zero.")],
        "result": "`number[]`: the answer `x` of `b * x = a`. Frozen array.",
        "errors": [
            E_SIG,
            (
                "`NO_VALUE`: `b` has a norm of zero, or a step gives no finite number. Pass a `b` "
                "with a norm that is not zero."
            ),
        ],
        "ex": [f"console.log(m.f64.divisionDivLeft({Q}, [1, 2, 3, 4], [0, 1, 0, 0]));"],
        "method": "Multiplies the inverse of `b` by `a` on the left side.",
    },
    {
        "js": "divisionCommutator",
        "snake": "commutator",
        "call": "m.f64.divisionCommutator(sig, a, b)",
        "inputs": [SIG, el("a"), el("b")],
        "result": "`number[]`: `a*b - b*a`. Frozen array.",
        "errors": E_ELEM,
        "ex": [f"console.log(m.f64.divisionCommutator({Q}, [0, 1, 0, 0], [0, 0, 1, 0]));"],
        "method": "Computes both products and subtracts.",
    },
    {
        "js": "divisionAssociator",
        "snake": "associator",
        "call": "m.f64.divisionAssociator(sig, a, b, c)",
        "inputs": [SIG, el("a"), el("b"), el("c")],
        "result": "`number[]`: `(a*b)*c - a*(b*c)`. Frozen array.",
        "errors": E_ELEM,
        "ex": [
            f"console.log(m.f64.divisionAssociator({OCT}, [0, 1, 0, 0, 0, 0, 0, 0], [0, 0, 1, 0, \
0, 0, 0, 0], [0, 0, 0, 0, 1, 0, 0, 0]));"
        ],
        "method": "Computes both groupings and subtracts.",
    },
]
F.extend(
    three(
        f"divisionMoufang{side}",
        [f"console.log(m.f64.divisionMoufang{side}({OCT}, {oa}, {ob}, {oc}));"],
        f"Computes both sides of the {side.lower()} Moufang identity and subtracts.",
        f"Tells you how far the {side.lower()} Moufang identity is from true for three \
elements. In an octonion algebra the answer is zero.",
        f"the difference of the two sides of the {side.lower()} Moufang identity.",
    )
    for side in ("Left", "Right", "Middle")
)
F += [
    prop(
        "isCommutative",
        "is_commutative",
        [f"console.log(m.f64.isCommutative({Q}));", "console.log(m.f64.isCommutative([-1]));"],
        "Checks the rule on every set of basic blocks.",
    ),
    prop(
        "isAssociative",
        "is_associative",
        [f"console.log(m.f64.isAssociative({Q}));", f"console.log(m.f64.isAssociative({OCT}));"],
        "Checks the rule on every set of basic blocks.",
    ),
    prop(
        "isAlternative",
        "is_alternative",
        [f"console.log(m.f64.isAlternative({OCT}));", f"console.log(m.f64.isAlternative({S16}));"],
        "Checks the rule on every set of basic blocks.",
    ),
    prop(
        "isFlexible",
        "is_flexible",
        [f"console.log(m.f64.isFlexible({Q}));"],
        "Checks the rule on every pair of basic blocks.",
    ),
    prop(
        "isComposition",
        "is_composition",
        [f"console.log(m.f64.isComposition({OCT}));", f"console.log(m.f64.isComposition({S16}));"],
        "Checks that the norm of a product equals the product of the norms on the basic blocks.",
    ),
    elf(
        "exp",
        "exp",
        "`e` raised to `a`.",
        ["console.log(m.f64.exp([-1], [0, 1]));"],
        "Splits the element into its real and other parts and uses the series of each part.",
    ),
    elf(
        "ln",
        "ln",
        "the natural logarithm of `a`.",
        ["console.log(m.f64.ln([-1], [0, 1]));"],
        "Uses the logarithm of the size and the angle of the other parts.",
        nv=(
            "`NO_VALUE`: `a` has no logarithm (for example it is zero), or a step gives no "
            "finite number. Pass an element that has a logarithm."
        ),
    ),
    elf(
        "powf",
        "powf",
        "`a` to the power `p`.",
        [f"console.log(m.f64.powf({Q}, [0, 1, 0, 0], 2));"],
        "Computes `exp(p * ln(a))`.",
        extra=[num("p", "The power.")],
        nv=(
            "`NO_VALUE`: `ln` fails for `a`, or a step gives no finite number. Pass an `a` "
            "that has a logarithm."
        ),
    ),
    elf(
        "sin",
        "",
        "the sine of `a`.",
        ["console.log(m.f64.sin([-1], [0, 1]));"],
        "Uses the quadratic relation of the element and the norm of its other parts.",
        plain=(
            "Gives the sine of an element. It works for complex numbers, quaternions and "
            "larger algebras."
        ),
    ),
    elf(
        "cos",
        "",
        "the cosine of `a`.",
        ["console.log(m.f64.cos([-1], [0, 1]));"],
        "Uses the quadratic relation of the element and the norm of its other parts.",
        plain="Gives the cosine of an element.",
    ),
    elf(
        "sinh",
        "",
        "the hyperbolic sine of `a`.",
        ["console.log(m.f64.sinh([-1], [0, 1]));"],
        "Uses the quadratic relation of the element and the norm of its other parts.",
        plain="Gives the hyperbolic sine of an element.",
    ),
    elf(
        "cosh",
        "",
        "the hyperbolic cosine of `a`.",
        ["console.log(m.f64.cosh([-1], [0, 1]));"],
        "Uses the quadratic relation of the element and the norm of its other parts.",
        plain="Gives the hyperbolic cosine of an element.",
    ),
    matf(
        "leftMulMatrix",
        "left_mul_matrix",
        [f"console.log(m.f64.leftMulMatrix({Q}, [1, 2, 3, 4]));"],
    ),
    matf(
        "rightMulMatrix",
        "right_mul_matrix",
        [f"console.log(m.f64.rightMulMatrix({Q}, [1, 2, 3, 4]));"],
    ),
    {
        "js": "cross7",
        "snake": "cross7",
        "call": "m.f64.cross7(u, v)",
        "inputs": [
            ("u", "`number[]`", "none", "A vector, `e1` to `e7`.", "Exactly 7 finite numbers"),
            ("v", "`number[]`", "none", "A vector, `e1` to `e7`.", "Exactly 7 finite numbers"),
        ],
        "result": "`number[]`: the cross product, 7 numbers. Frozen array.",
        "errors": [
            (
                "`INVALID_INPUT`: `u` or `v` does not have 7 numbers, or a number is NaN or "
                "infinity. Pass 7 finite numbers."
            ),
            E_NV,
        ],
        "ex": ["console.log(m.f64.cross7([1, 0, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0, 0]));"],
        "method": "Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.",
    },
    {
        "js": "twoTermZeroDivisors",
        "snake": "",
        "plain": (
            "Finds pairs of two-term elements whose product is zero. You need it to see "
            "where an algebra cannot divide."
        ),
        "call": "m.f64.twoTermZeroDivisors(sig, capacity)",
        "inputs": [
            SIG,
            (
                "capacity",
                "`number`",
                "pairs",
                "The most pairs to return.",
                "Whole number, 0 to 2796202; 0 returns only the total",
            ),
        ],
        "result": (
            "An object `{ total, pairs }`: `total` is the number of pairs found and "
            "`pairs` is a list of at most `capacity` objects `{ i, j, s, k, l, t }`. "
            "Each object holds basic block numbers and signs. No unit."
        ),
        "errors": [
            "`INVALID_INPUT`: `sig` is not valid. Correct the signature.",
            "`BAD_CALL`: `capacity` is not a whole number in range. Use 0 to 2796202.",
        ],
        "ex": [
            f"const r = m.f64.twoTermZeroDivisors({S16}, 2);",
            "console.log(r.total, r.pairs.length);",
            "console.log(r.pairs[0]);",
        ],
        "method": "Searches the pairs of basic blocks and keeps those whose product is zero.",
    },
    {
        "js": "isZeroDivisorPair",
        "snake": "",
        "plain": (
            "Tells you if two elements multiply to zero. You need it to test a pair of "
            "zero divisors."
        ),
        "call": "m.f64.isZeroDivisorPair(sig, a, b)",
        "inputs": [SIG, el("a"), el("b")],
        "result": "`boolean`: `true` when `a * b` is zero.",
        "errors": E_ELEM,
        "ex": [
            "console.log(m.f64.isZeroDivisorPair([1], [1, 1], [1, -1]));",
            f"console.log(m.f64.isZeroDivisorPair({Q}, [0, 1, 0, 0], [0, 0, 1, 0]));",
        ],
        "method": "Multiplies `a` by `b` and tests every part for zero.",
    },
    {
        "js": "splitPolar",
        "snake": "split_polar",
        "call": "m.f64.splitPolar(z)",
        "inputs": [
            (
                "z",
                "`number[]`",
                "same for both",
                "`[z0, z1]`, a split-complex number.",
                "2 finite numbers; `z0` greater than `|z1|`",
            )
        ],
        "result": (
            "`number[]`: `[rho, phi]`. `rho` is the radius (unit of `z`). `phi` is the "
            "rapidity (no unit)."
        ),
        "errors": [
            (
                "`INVALID_INPUT`: `z` has a wrong length or holds NaN or infinity. Pass 2 finite "
                "numbers."
            ),
            "`NO_VALUE`: `z0 <= |z1|`. Pass a `z` with `z0 > |z1|`.",
        ],
        "ex": ["console.log(m.f64.splitPolar([2, 1]));"],
        "method": (
            "`rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse "
            "hyperbolic tangent of `z1 / z0`."
        ),
    },
    {
        "js": "splitFromPolar",
        "snake": "split_from_polar",
        "call": "m.f64.splitFromPolar(rho, phi)",
        "inputs": [num("rho", "The radius.", "Finite, 0 or more"), num("phi", "The rapidity.")],
        "result": "`number[]`: `[rho*cosh(phi), rho*sinh(phi)]`. Unit of `rho`.",
        "errors": [
            "`INVALID_INPUT`: `rho` is negative, or a number is NaN or infinity. Pass `rho >= 0`.",
            "`NO_VALUE`: `phi` is so large that the result overflows. Use a smaller `phi`.",
        ],
        "ex": ["console.log(m.f64.splitFromPolar(2, 0.5));"],
        "method": "Multiplies the radius by the hyperbolic cosine and sine of the rapidity.",
    },
    {
        "js": "toNullBasis",
        "snake": "to_null_basis",
        "call": "m.f64.toNullBasis(z)",
        "inputs": [
            (
                "z",
                "`number[]`",
                "same for both",
                "`[z0, z1]`, a split-complex number.",
                "2 finite numbers",
            )
        ],
        "result": "`number[]`: the two light-like parts, same unit as `z`.",
        "errors": [
            (
                "`INVALID_INPUT`: `z` has a wrong length or holds NaN or infinity. Pass 2 finite "
                "numbers."
            ),
            E_NV,
        ],
        "ex": ["console.log(m.f64.toNullBasis([2, 1]));"],
        "method": "Takes the sum and the difference of the two parts.",
    },
    {
        "js": "fromNullBasis",
        "snake": "from_null_basis",
        "call": "m.f64.fromNullBasis(p)",
        "inputs": [
            ("p", "`number[]`", "same for both", "The two light-like parts.", "2 finite numbers")
        ],
        "result": "`number[]`: the usual two parts, same unit as `p`.",
        "errors": [
            (
                "`INVALID_INPUT`: `p` has a wrong length or holds NaN or infinity. Pass 2 finite "
                "numbers."
            ),
            E_NV,
        ],
        "ex": ["console.log(m.f64.fromNullBasis([3, 1]));"],
        "method": "Takes half the sum and half the difference of the two light-like parts.",
    },
]
for js, w in [("splitSqrt", "square root"), ("splitSin", "sine"), ("splitCos", "cosine")]:
    F.append(
        {
            "js": js,
            "snake": "",
            "plain": f"Gives the {w} of a split-complex number."
            + (" The number must have `z0 > |z1|`." if js == "splitSqrt" else ""),
            "call": f"m.f64.{js}(z)",
            "inputs": [
                (
                    "z",
                    "`number[]`",
                    "none",
                    "`[z0, z1]`, a split-complex number.",
                    "2 finite numbers"
                    + ("; `z0` greater than `|z1|`" if js == "splitSqrt" else ""),
                )
            ],
            "result": f"`number[]`: the {w}, 2 numbers.",
            "errors": [
                (
                    "`INVALID_INPUT`: `z` has a wrong length or holds NaN or infinity. Pass 2 "
                    "finite numbers."
                ),
                "`NO_VALUE`: the answer does not exist or is not finite. Use another `z`.",
            ],
            "ex": [f"console.log(m.f64.{js}([4, 0]));"],
            "method": "Applies the function to each light-like part.",
        }
    )
F += [
    {
        "js": "splitQuaternionToMatrix",
        "snake": "split_quaternion_to_matrix",
        "call": "m.f64.splitQuaternionToMatrix(q)",
        "inputs": [
            (
                "q",
                "`number[]`",
                "none",
                "`[q0, q1, q2, q3]`, a split quaternion.",
                "4 finite numbers",
            )
        ],
        "result": "`number[]`: 4 numbers, the 2 by 2 matrix in row order.",
        "errors": [
            (
                "`INVALID_INPUT`: `q` has a wrong length or holds NaN or infinity. Pass 4 finite "
                "numbers."
            ),
            E_NV,
        ],
        "ex": ["console.log(m.f64.splitQuaternionToMatrix([1, 2, 3, 4]));"],
        "method": "Puts sums and differences of the four parts in the matrix cells.",
    },
    {
        "js": "splitQuaternionFromMatrix",
        "snake": "split_quaternion_from_matrix",
        "call": "m.f64.splitQuaternionFromMatrix(mat)",
        "inputs": [
            ("mat", "`number[]`", "none", "A 2 by 2 matrix in row order.", "4 finite numbers")
        ],
        "result": "`number[]`: the 4 parts of the split quaternion.",
        "errors": [
            (
                "`INVALID_INPUT`: `mat` has a wrong length or holds NaN or infinity. Pass 4 "
                "finite numbers."
            ),
            E_NV,
        ],
        "ex": ["console.log(m.f64.splitQuaternionFromMatrix([1, 2, 3, 4]));"],
        "method": "Adds and subtracts matrix cells and halves them.",
    },
    {
        "js": "splitQuaternionKind",
        "snake": "split_quaternion_kind",
        "call": "m.f64.splitQuaternionKind(q)",
        "inputs": [
            (
                "q",
                "`number[]`",
                "none",
                "`[q0, q1, q2, q3]`, a split quaternion.",
                "4 finite numbers; `q0` does not change the answer",
            )
        ],
        "result": "`number`: 1 (elliptic), 0 (parabolic) or -1 (hyperbolic).",
        "errors": [
            (
                "`INVALID_INPUT`: `q` has a wrong length or holds NaN or infinity. Pass 4 finite "
                "numbers."
            ),
            E_NV,
        ],
        "ex": [
            "console.log(m.f64.splitQuaternionKind([0, 1, 0, 0]));",
            "console.log(m.f64.splitQuaternionKind([0, 0, 1, 0]));",
        ],
        "method": "Takes the sign of `q1^2 - q2^2 - q3^2`.",
    },
]
P = [
    ("Sin", "sin", "", "[0.5, 1]", "Uses the rule that the slope of sine is cosine."),
    ("Cos", "cos", "", "[0.5, 1]", "Uses the rule that the slope of cosine is minus sine."),
    (
        "Tan",
        "tan",
        "`value` is not an odd multiple of pi/2",
        "[0.5, 1]",
        "Uses the rule that the slope of tangent is 1 plus tangent squared.",
    ),
    (
        "Sinh",
        "sinh",
        "",
        "[0.5, 1]",
        "Uses the rule that the slope of hyperbolic sine is hyperbolic cosine.",
    ),
    (
        "Cosh",
        "cosh",
        "",
        "[0.5, 1]",
        "Uses the rule that the slope of hyperbolic cosine is hyperbolic sine.",
    ),
    (
        "Tanh",
        "tanh",
        "",
        "[0.5, 1]",
        "Uses the rule that the slope of hyperbolic tangent is 1 minus its square.",
    ),
    (
        "Atan",
        "atan",
        "",
        "[0.5, 1]",
        "Uses the rule that the slope of arc tangent is 1 divided by 1 plus the square.",
    ),
    (
        "Sqrt",
        "sqrt",
        "`value` greater than 0",
        "[4, 1]",
        "Uses the rule that the slope of the square root is 1 divided by twice the root.",
    ),
    (
        "Asin",
        "",
        "`value` between -1 and 1",
        "[0.5, 1]",
        "Uses the rule that the slope of arc sine is 1 divided by the root of 1 minus the square.",
    ),
    (
        "Acos",
        "",
        "`value` between -1 and 1",
        "[0.5, 1]",
        "Uses the rule that the slope of arc cosine is minus the slope of arc sine.",
    ),
    (
        "Asinh",
        "",
        "",
        "[0.5, 1]",
        (
            "Uses the rule that the slope of inverse hyperbolic sine is 1 divided by the root of "
            "the square plus 1."
        ),
    ),
    (
        "Acosh",
        "",
        "`value` greater than 1",
        "[2, 1]",
        (
            "Uses the rule that the slope of inverse hyperbolic cosine is 1 divided by the root "
            "of the square minus 1."
        ),
    ),
    (
        "Atanh",
        "",
        "`value` between -1 and 1",
        "[0.5, 1]",
        (
            "Uses the rule that the slope of inverse hyperbolic tangent is 1 divided by 1 minus "
            "the square."
        ),
    ),
    (
        "ExpM1",
        "",
        "",
        "[0.5, 1]",
        "Gives `e^value - 1` and uses the rule that its slope is `e^value`.",
    ),
    (
        "Ln1p",
        "",
        "`value` greater than -1",
        "[0.5, 1]",
        "Gives `ln(1 + value)` and uses the rule that its slope is 1 divided by `1 + value`.",
    ),
]
words = {
    "Asin": "arc sine",
    "Acos": "arc cosine",
    "Asinh": "inverse hyperbolic sine",
    "Acosh": "inverse hyperbolic cosine",
    "Atanh": "inverse hyperbolic tangent",
    "ExpM1": "`e^x - 1`",
    "Ln1p": "`ln(1 + x)`",
}
for n, sn, dom, v, meth in P:
    js = "dual" + n
    e = dual(js, ("dual_" + sn) if sn else "", dom, [f"console.log(m.f64.{js}({v}));"], meth)
    if n in words:
        e["plain"] = f"Gives the {words[n]} of a number and its slope."
    F.append(e)
F.append(
    dual(
        "dualPowf",
        "dual_powf",
        "`value` greater than 0",
        ["console.log(m.f64.dualPowf([2, 1], 3));"],
        "Uses the power rule for the slope.",
        extra=[num("p", "The power.")],
    )
)
# Match the public JavaScript types and the lowercase AlgebrasError.code values.
for f in F:
    f["inputs"] = [
        (n, "`Numbers`" if t == "`number[]`" else t, u, m, lim) for n, t, u, m, lim in f["inputs"]
    ]
    f["result"] = f["result"].replace("`number[]`", "`Element` (a read-only array)")
    if "No unit" not in f["result"] and "unit" not in f["result"].lower():
        f["result"] += " No unit."
    f["errors"] = [
        e.replace("INVALID_INPUT", "invalid_input")
        .replace("NO_VALUE", "no_value")
        .replace("BAD_CALL", "bad_call")
        for e in f["errors"]
    ]
    f["errors"] += [
        (
            "`bad_call`: a length, index or count does not fit the call format. Check the limits "
            "in the input table."
        ),
        (
            "`TypeError`: a list or scalar has the wrong JavaScript type. Pass the types in the "
            "input table."
        ),
    ]
    if f["js"].startswith("dual"):
        f["result"] = (
            "`Dual`: a frozen object. `value` is the function value. `derivative` is its "
            "slope times the input slope. No unit, except angles as stated in the input "
            "table."
        )
    if f["js"] == "cdConj":
        f["errors"] = [e for e in f["errors"] if not e.startswith("`no_value`")]
    if f["js"] in ("dualAsin", "dualAcos", "dualAtanh"):
        f["inputs"] = [
            (n, t, u, m, lim.replace("between -1 and 1", "strictly between -1 and 1"))
            for n, t, u, m, lim in f["inputs"]
        ]
    if f["js"] in ("sin", "cos", "splitSin", "splitCos", "dualSin", "dualCos", "dualTan"):
        f["inputs"] = [
            (n, t, "radians" if n in ("a", "z", "x") else u, m, lim)
            for n, t, u, m, lim in f["inputs"]
        ]
    if f["js"] in ("dualAsin", "dualAcos", "dualAtan"):
        f["result"] += " The value is an angle in radians."
    if f["js"] == "twoTermZeroDivisors":
        f["result"] = (
            "`ZeroDivisors`: a frozen object. `total` is the number of pairs found. `pairs` "
            "is a read-only array with at most `capacity` entries. Each `ZeroDivisorPair` has "
            "block indices `i`, `j`, `k`, `l` and signs `s`, `t` (1 or -1). The elements are "
            "`e_i + s*e_j` and `e_k + t*e_l`. No unit."
        )
    if f["js"] == "basisProduct":
        f["result"] = (
            "`BasisProduct`: a frozen object. `sign` is 1, -1 or 0 (0 for a zero product). "
            "`index` is the index of the resulting block, from 0 to `2 ** sig.length - 1`. No "
            "unit."
        )
    if f["js"] == "splitPolar":
        f["errors"][1] = (
            "`no_value`: `z0 <= |z1|`, or a step has no finite result. Use `z0 > |z1|` and "
            "smaller values."
        )
    if f["js"] in ("divisionDivRight", "divisionDivLeft"):
        f["result"] = (
            "`Element`: a frozen array of `2 ** sig.length` numbers. No unit. "
            + (
                "The product `a * inverse(b)`."
                if f["js"] == "divisionDivRight"
                else "The product `inverse(b) * a`."
            )
            + " In higher algebras this product need not solve the corresponding division equation."
        )

RENAMED = {
    "cdMul": "mul",
    "cdConj": "conj",
    "cdNorm": "norm",
    "divisionInverse": "inverse",
    "divisionDivRight": "div_right",
    "divisionDivLeft": "div_left",
    "divisionCommutator": "commutator",
    "divisionAssociator": "associator",
}


def plain_for(f: dict) -> str:
    """Return the plain-words text of a function entry."""
    if f.get("plain"):
        return "**In plain words:** " + f["plain"]
    key = cp.norm(RENAMED.get(f["js"]) or f["snake"] or f["js"])
    return plain_all[key]


def run_blocks(blocks: list[str], wasm: pathlib.Path) -> list[str]:
    """Run each code block under Node with the built module and return the printed output."""
    d = pathlib.Path(tempfile.mkdtemp())
    for name in ("algebras.js", "number-forms.js", "number-forms.d.ts", "number-adapter.js"):
        shutil.copy(ROOT / "wasm/js" / name, d / name)
    shutil.copy(wasm, d / "algebras.wasm")
    shutil.copy(ROOT / "wasm/js/algebras.d.ts", d / "algebras.d.ts")
    (d / "package.json").write_text('{"type":"module"}\n')
    outs = []
    for i, code in enumerate(blocks):
        head = (
            ""
            if "import " in code
            else "import { load } from './algebras.js';\nconst m = await load();\n"
        )
        extension = "mts" if "import type" in code else "mjs"
        source = d / f"b{i}.{extension}"
        source.write_text(head + code.replace("'@ricemath/algebras'", "'./algebras.js'"))
        if extension == "mts":
            code_tsc, _, err_tsc = run_tool(
                TSC,
                "--strict",
                "--skipLibCheck",
                "--module",
                "nodenext",
                "--target",
                "ES2022",
                str(source),
            )
            if code_tsc:
                print("FAIL tsc", err_tsc)
                sys.exit(1)
        rc, stdout, stderr = run_tool(NODE, str(d / f"b{i}.mjs"))
        if rc:
            print("FAIL", code, stderr)
            sys.exit(1)
        outs.append(stdout.rstrip("\n"))
    return outs


def run_tool(*cmd: str) -> tuple[int, str, str]:
    """Run a program with no shell; return its exit code, stdout and stderr."""

    async def go() -> tuple[int, str, str]:
        proc = await asyncio.create_subprocess_exec(
            *cmd, stdout=asyncio.subprocess.PIPE, stderr=asyncio.subprocess.PIPE
        )
        out, err = await proc.communicate()
        return proc.returncode or 0, out.decode(), err.decode()

    return asyncio.run(go())


def tbl(rows: list[tuple[str, ...]]) -> str:
    """Return a Markdown table of input rows."""
    s = "| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n"
    return s + "".join(
        "| `{}` | {} | {} | {} | {} |\n".format(*tuple(cell.replace("|", "\\|") for cell in r))
        for r in rows
    )


QS1 = "import { load } from '@ricemath/algebras';\n\nconst m = await load();\n// Quaternions \
have the signature [-1, -1]. The product i * j is k.\nconsole.log(m.f64.cdMul([-1, -1], [0, 1, \
0, 0], [0, 0, 1, 0]));\n"
QS2 = """import { load, AlgebrasError } from '@ricemath/algebras';

const m = await load();
try {
  m.f64.divisionInverse([-1, -1], [0, 0, 0, 0]); // zero has no inverse
} catch (e) {
  if (e instanceof AlgebrasError) console.log(e.status, e.code, e.reason);
}
"""
ERRX = """import { load, AlgebrasError } from '@ricemath/algebras';

const m = await load();
try {
  m.f64.cdMul([], [1, 2, 3], [1]); // a real number has 1 part, not 3
} catch (e) {
  if (e instanceof AlgebrasError) console.log(e.status, e.code, e.reason);
}
"""
BROWSER = """import { load } from '@ricemath/algebras';

const response = await fetch('/assets/algebras.wasm');
if (!response.ok) throw new Error(`HTTP ${response.status}`);
const m = await load(await response.arrayBuffer());
console.log(m.f64.dualSin([0.5, 1]));
"""
# Replay the browser's fetched bytes through the same loader under Node.
BROWSER_REPLAY = (
    "import { readFile } from 'node:fs/promises';\n"
    "const fetch = async () => new Response(await readFile(new URL('./algebras.wasm', \
import.meta.url)));\n" + BROWSER
)
blocks = [QS1, QS2, ERRX] + ["\n".join(f["ex"]) + "\n" for f in F]
outs = run_blocks(blocks, ROOT / "target/wasm/ricemath_algebras_wasm.wasm")
browser_out = run_blocks([BROWSER_REPLAY], ROOT / "target/wasm/ricemath_algebras_wasm.wasm")[0]
for f, printed in zip(F, outs[3:], strict=False):
    f["out"] = printed


def slug(h: str) -> str:
    """Return the Markdown anchor of a heading."""
    return re.sub(r"[^\w\- ]", "", h.lower()).replace(" ", "-")


def heading(f: dict) -> str:
    """Return the heading text of a function entry."""
    return f"`{RENAMED[f['js']]}` (called `{f['js']}`)" if f["js"] in RENAMED else f"`{f['js']}`"


index = "| Function | Meaning |\n|---|---|\n| [`load`](#load) | Loads the WebAssembly module. \
|\n| [`call`](#call) | Calls a function by its C export name. |\n"
for f in F:
    first = re.sub(r"^\*\*In plain words:\*\* ", "", plain_for(f)).split(". ")[0].rstrip(".") + "."
    index += "| [`{}`](#{}) | {} |\n".format(f["js"], slug(heading(f)), first)
A = "https://github.com/ricemath/ricemath-algebras/blob/main/"
out = f"""# @ricemath/algebras, for JavaScript and TypeScript

{cp.LANGUAGES}

{desc}

This package runs the library in JavaScript and TypeScript, in Node and in the browser. Every \
number comes from the packaged `algebras.wasm` file (WebAssembly, a compact program format that \
Node and browsers run). The JavaScript code in the package only passes the numbers in and out.

## Install

```sh
npm install @ricemath/algebras
```

- Use Node 22 or later, or a current browser (Chrome, Edge, Firefox or Safari) that runs \
WebAssembly.
- The package is an ES module only. Use `import`, not `require`.
- The package needs no other package.
- Import line: `import {{ load }} from '@ricemath/algebras';`
- TypeScript types are in the package (`algebras.d.ts`). You do not need a `@types` package.

The loader returns a promise: `await load(source)` gives an `Algebras` object. The optional \
`source` is an `ArrayBuffer`, an `ArrayBufferView` (such as `Uint8Array`), or a compiled \
`WebAssembly.Module`. With no source, it reads the packaged file. The result has `f64` (numeric \
functions), `version` (a string), `functionNames` (C export names), and `exports` (raw \
WebAssembly exports). File and network failures reject the promise with the platform error. \
Invalid module bytes reject it with a WebAssembly error.

## Quick start

Program 1 runs in Node. It multiplies the quaternions `i` and `j` and gets `k`. A quaternion is \
a list of 4 numbers. The list `[-1, -1]` is the signature that picks the quaternions.

```js
{QS1.rstrip()}
```

Prints:

```text
{outs[0]}
```

Program 2 shows an error. The inverse of zero does not exist, so the call throws `AlgebrasError`.

```js
{QS2.rstrip()}
```

Prints:

```text
{outs[1]}
```

For a browser, use an ES module script and serve the files through HTTP or HTTPS. A bundler can \
resolve the package import below. Copy the packaged `algebras.wasm` to `/assets/algebras.wasm` \
on your server. This program prints the value of sine and its slope.

```js
{BROWSER.rstrip()}
```

Prints:

```text
{browser_out}
```

With no argument, `load()` fetches `algebras.wasm` from the folder of `algebras.js`. If you do \
not use a bundler, replace the package import with the URL of your served `algebras.js` file.

## Functions

An **algebra** is a set of elements with rules for addition and multiplication. An **element** \
is a list of parts. A **dual number** is `[value, slope]`; its second basic block has square \
zero. A **norm** is the signed squared size of an element. **Rapidity** is the size of a boost, \
with no unit. A **matrix** is a rectangular table of numbers; row order lists each row before \
the next. A **radian** is an angle unit, with `2 * Math.PI` radians in a full turn.

All numeric functions are members of `m.f64`, where `m` is the result of `await load()`. A \
signature is a list of gammas, for example `[-1, -1]`. A gamma is -1, 0 or 1. `Numbers` means \
an array or numeric typed array, such as `Float64Array`. Use finite numbers. A frozen array is \
read-only. An element result is a frozen array (an array that you cannot change). The examples \
below use `m` from `load()`. Each example prints the result that is shown under it.

{index}
`m.f64.call(name, args)` makes one call by the C export name, for example \
`call('rm_algebras_dual_sin', [0.5, 1])`. It gives a plain array of numbers. The functions \
above are easier to use.

"""
for f in F:
    out += f"### {heading(f)}\n\n{plain_for(f)}\n\n- **Call:** `{f['call']}`\n"
    out += "- **Inputs:**\n\n" + tbl(f["inputs"]) + "\n"
    out += f"- **Result:** {f['result']}\n- **Errors:**\n"
    for e in f["errors"]:
        out += f"  - {e}\n"
    out += (
        "- **Example:**\n\n```js\n"
        + "\n".join(f["ex"])
        + "\n```\n\nPrints:\n\n```text\n"
        + f["out"]
        + "\n```\n\n"
    )
    out += f"- **Method:** {f['method']}\n\n"
LOAD_EX = """import { load } from '@ricemath/algebras';

const m = await load();
console.log(m.version);
"""
CALL_EX = "console.log(m.f64.call('rm_algebras_dual_sin', [0.5, 1]));\n"
TYPE_EX = """import { load } from '@ricemath/algebras';
import type { Numbers, Dual } from '@ricemath/algebras';

const m = await load();
const input: Numbers = new Float64Array([0.5, 1]);
const result: Dual = m.f64.dualSin(input);
console.log(result.value, result.derivative);
"""
load_out, call_out, type_out = run_blocks(
    [LOAD_EX, CALL_EX, TYPE_EX], ROOT / "target/wasm/ricemath_algebras_wasm.wasm"
)
out += f"""### `load`

**In plain words:** Loads the WebAssembly program and gives you its functions.

- **Call:** `const m = await load(source)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `source` | `ArrayBuffer`, `ArrayBufferView` or `WebAssembly.Module` | none | Optional program \
bytes or a compiled module. | Use the module from this package. Omit to load the packaged file. |

- **Result:** `Promise<Algebras>`. `f64` holds the numeric functions. `version` is a string. \
`functionNames` is an array of C export names. `exports` holds the raw WebAssembly exports. No \
unit.
- **Errors:** File or network failures reject the promise with the platform error. A failed \
HTTP response gives `Error`. Invalid bytes give `WebAssembly.CompileError`. A module that needs \
imports can give `WebAssembly.LinkError`. Correct the file location or use the packaged module.
- **Example:**

```js
{LOAD_EX.rstrip()}
```

Prints:

```text
{load_out}
```

- **Method:** Compiles the bytes, creates a WebAssembly instance, and reads its function names.

### `call`

**In plain words:** Calls one numeric function by its C export name.

- **Call:** `m.f64.call(name, args)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `string` | none | A C export name from `m.functionNames`. | Must name a known function. |
| `args` | `Numbers` | depends on the function | Numeric call slots. | At most 16777216 slots; \
the layout must match the selected function. |

- **Result:** `number[]`, a mutable copy of the raw numeric results. Units and slot meanings \
depend on the selected function. For `rm_algebras_dual_sin`, the two slots are the sine value \
and the slope times the input slope.
- **Errors:** `AlgebrasError` with `code` `bad_call` for an unknown name or malformed slots. \
Correct the name and layout. `invalid_input` and `no_value` have the causes given in the named \
function's section. Invalid array conversion can throw `TypeError`; pass a numeric array.
- **Example:**

```js
{CALL_EX.rstrip()}
```

Prints:

```text
{call_out}
```

- **Method:** Copies slots into module memory and calls the selected export. Use the named \
functions above for ordinary calls. See the [slot layout]({A}docs/wasm.md#module-abi) for \
direct calls.

## Errors

A numeric call that fails in WebAssembly throws `AlgebrasError`. A wrong JavaScript argument \
type throws `TypeError`. It extends `Error` and has these fields:

- `status`: the code, a number.
- `code`: the kind name as a lowercase string, such as `invalid_input`, `no_value` or `bad_call`.
- `input`: the name of the input that caused the error.
- `reason`: a short text.

`STATUS` holds the codes: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, \
`UNKNOWN_ERROR` 5 and `BAD_CALL` 100.

- `invalid_input`: the signature, an index, a length or a number is wrong, or a number is NaN \
or infinity. Correct the input.
- `no_value`: no finite answer exists. The result overflows, or the input is outside the \
domain, for example the inverse of an element with a zero norm. Change the input.
- `bad_call`: a count is malformed, a call name is unknown, or a list has more than 16777216 \
slots. Check the call.

```js
{ERRX.rstrip()}
```

Prints:

```text
{outs[2]}
```

## Number types

Plain functions take JavaScript `number` values. The `F32` ending rounds every real input
with `Math.fround` and rounds each real result to single precision. Arithmetic uses the
existing WebAssembly function. Signatures, orders and other integer controls keep their types.
A result or input outside the finite single-precision range is an error.

The `Ratio` ending accepts a `bigint` or `{{ num, den }}` with bigint parts for each real
input. Lists may mix these two forms. Both parts must fit a signed 64-bit integer;
a zero denominator is an error. These forms currently have rounded results, returned in
the same shape as the plain function. An integer such as `2n ** 53n + 1n` that cannot be
represented exactly by the number wire is an error. An exact ratio result, when present
in the shared index, requires a ratio output adapter; none are marked exact today.
Use bigint inputs to the Ratio form for integer arithmetic inputs; no separate I64
ending is needed. No library allocation is introduced: the wrapper converts JavaScript
arrays before calling the existing numeric wire.

```js
console.log(m.f64.cdNorm([-1], [2, 0.5]));
console.log(m.f64.cdNormF32([-1], [2, 0.5]));
console.log(m.f64.cdNormRatio([-1], [2n, {{ num: 1n, den: 2n }}]));
console.log(m.f64.cdNormRatio([-1], [2n, 0n]));
```

Prints:

```text
4.25
4.25
4.25
4
```

`Numbers` accepts arrays and numeric typed arrays; `RatioInputs` accepts arrays of
`RatioInput`. Element results are frozen copies. Dual inputs are `[value, slope]`;
results are `{{ value, derivative }}`. NaN and infinity are invalid.
Forms marked `-` in the shared index are absent. The additional exceptions are:

| Function | Form | Reason |
| --- | --- | --- |
| `division::inverse_exact` | `f32` | The exact coefficient wire uses numerator and denominator lists, not real inputs. |
| `exact_scalar::mul_exact` | `f32` | The exact coefficient wire uses numerator and denominator lists, not real inputs. |
| `exact_scalar::conj_exact` | `f32` | The exact coefficient wire uses numerator and denominator lists, not real inputs. |
| `exact_scalar::norm_exact` | `f32` | The exact coefficient wire uses numerator and denominator lists, not real inputs. |
| `exact_scalar::associator_exact` | `f32` | The exact coefficient wire uses numerator and denominator lists, not real inputs. |
| `fast::quaternion_mul` | `f32` | This function has no member in the present JavaScript wire tables. |
| `fast::octonion_mul` | `f32` | This function has no member in the present JavaScript wire tables. |
| `fast::split_octonion_mul` | `f32` | This function has no member in the present JavaScript wire tables. |
| `interval::mul_interval` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `interval::conj_interval` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `interval::norm_interval` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `interval::inverse_interval` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `interval::associator_interval` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `interval::evaluate_interval` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `interval::product_all_orders_interval` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `interval::is_zero` | `f32` | Interval endpoints and guaranteed bounds need interval-specific conversion. |
| `matrix::is_zero_divisor_float` | `f32` | This function has no member in the present JavaScript wire tables. |
| `matrix::is_zero_divisor_float` | `ratio` | This function has no member in the present JavaScript wire tables. |
| `matrix::annihilator_float` | `f32` | This function has no member in the present JavaScript wire tables. |
| `matrix::annihilator_float` | `ratio` | This function has no member in the present JavaScript wire tables. |
| `rotation::rotate` | `f32` | This function has no member in the present JavaScript wire tables. |
| `rotation::rotation_to_matrix` | `f32` | This function has no member in the present JavaScript wire tables. |
| `rotation::from_axis_angle` | `f32` | This function has no member in the present JavaScript wire tables. |
| `rotation::from_axis_angle` | `ratio` | This function has no member in the present JavaScript wire tables. |
| `rotation::angle_between` | `f32` | This function has no member in the present JavaScript wire tables. |
| `rotation::slerp` | `f32` | This function has no member in the present JavaScript wire tables. |
| `rotation::slerp` | `ratio` | This function has no member in the present JavaScript wire tables. |
| `rotation::compose_u` | `f32` | This function has no member in the present JavaScript wire tables. |
| `rotation::inverse_rotation_u` | `f32` | This function has no member in the present JavaScript wire tables. |
| `uncertainty::std_devs` | `f32` | This function has no member in the present JavaScript wire tables. |

## Accuracy

The package was compared with reference values that come from a different program. The test \
covers all 3,952 reference rows. A float result must satisfy `abs(result - reference) <= k * \
epsilon * scale`. Here `epsilon` is the size of one rounding step, and `scale` is the size of \
the numbers in the row.
The package also gives the same bits as the native Rust build for every row.
The largest error that was found is 1.898, in units of `epsilon * scale`, for 64-bit floats. \
This number comes from the test rows. It is not a bound on the relative error of every input.

## Release notes

Newest first. The full list is in [CHANGELOG.md]({A}CHANGELOG.md).

- **JavaScript 0.1.1 (2026-12-12):** first release of the npm package `@ricemath/algebras`, a \
WebAssembly build for JavaScript and TypeScript.

## Help

Ask a question or report a fault on the [issues \
page](https://github.com/ricemath/ricemath-algebras/issues).

## Technical notes

- The module ABI and the full function list are in {A}docs/wasm.md
- The wrapper computes no numeric result. It reads the packaged module with a dynamic Node \
import or a browser fetch. It gets function numbers from the module and copies results before \
the next call.
- Views of the WebAssembly memory are made again after each export call, because memory can grow.
- The package tests run all example blocks of this page, replay all 3,952 reference rows and \
compare the bits with the native Rust build.

{cp.FOOTER}
"""
(ROOT / "wasm/js/README.md").write_text(out)
print("ok", len(F))
