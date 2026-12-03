# Copyright (c) 2026 Kevin J. Rice
"""ctypes ABI declarations; no C pointer escapes a public call."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """Neither the configured library nor the repository build can be loaded."""


class ErrorDetail(ct.Structure):
    """Caller-owned mirror of RmAlgebrasErrorDetail in the C header."""

    _fields_ = list(
        zip(
            (
                "code",
                "set",
                "expected",
                "found",
                "index",
                "expected_value",
                "found_value",
                "field",
                "reason",
            ),
            (
                ct.c_int32,
                ct.c_uint32,
                ct.c_uint64,
                ct.c_uint64,
                ct.c_uint64,
                ct.c_double,
                ct.c_double,
                ct.c_char * 32,
                ct.c_char * 128,
            ),
            strict=True,
        ),
    )


KINDS = {
    "i": ct.c_int32,
    "z": ct.c_size_t,
    "d": ct.c_double,
    "b": ct.c_int8,
    "E": ErrorDetail,
    "P": ct.c_int8 * 6,
}
KINDS |= {key.upper(): ct.POINTER(value) for key, value in KINDS.copy().items()}
KINDS["s"] = ct.c_char_p
# C kinds: capital letters denote pointers; P points to int8_t[6].
# Entries follow C export order; outputs and caller-owned detail are last.
PROTOTYPES = tuple(
    row.split()
    for row in """
error_kind i i;error_kind_name i s;version - s;basis_product BzzzBZE i;cd_mul BzDzDzDzE i
cd_conj BzDzDzE i;division_inverse BzDzDzE i;division_div_right BzDzDzDzE i
division_div_left BzDzDzDzE i;division_commutator BzDzDzDzE i;division_associator BzDzDzDzDzE i
division_moufang_left BzDzDzDzDzE i;division_moufang_right BzDzDzDzDzE i
division_moufang_middle BzDzDzDzDzE i;cd_norm BzDzDE i;dual_sin DzDzE i;dual_cos DzDzE i
dual_tan DzDzE i;dual_sinh DzDzE i;dual_cosh DzDzE i;dual_tanh DzDzE i;dual_atan DzDzE i
dual_sqrt DzDzE i;dual_powf DzdDzE i;dual_asin DzDzE i;dual_acos DzDzE i;dual_asinh DzDzE i
dual_acosh DzDzE i;dual_atanh DzDzE i;dual_exp_m1 DzDzE i;dual_ln_1p DzDzE i;exp BzDzDzE i
ln BzDzDzE i;powf BzDzdDzE i;sin BzDzDzE i;cos BzDzDzE i;sinh BzDzDzE i;cosh BzDzDzE i
left_mul_matrix BzDzDzE i;right_mul_matrix BzDzDzE i;cross7 DDDE i;two_term_zero_divisors BzPzZE i
is_zero_divisor_pair BzDzDzIE i;is_commutative BzIE i;is_associative BzIE i;is_alternative BzIE i
is_flexible BzIE i;is_composition BzIE i;split_polar DDE i;to_null_basis DDE i
from_null_basis DDE i;split_sqrt DDE i;split_sin DDE i;split_cos DDE i
split_quaternion_to_matrix DDE i;split_quaternion_from_matrix DDE i;split_from_polar ddDE i
split_quaternion_kind DBE i
""".strip()
    .replace("\n", ";")
    .split(";")
)


def load() -> ct.CDLL:
    """Load the explicit override, or the library built under the repository root."""
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    default = Path(__file__).resolve().parents[2] / "target/release"
    default /= ("" if sys.platform == "win32" else "lib") + "ricemath_algebras_capi" + suffix
    override = os.environ.get("RICEMATH_ALGEBRAS_LIB")
    try:
        library = ct.CDLL(str(Path(override).resolve() if override else default))
    except OSError as error:
        message = f"RICEMATH_ALGEBRAS_LIB={override!r}; repository library: {default}: {error}"
        raise LibraryNotFoundError(message) from error
    for name, arguments, result in PROTOTYPES:
        function = getattr(library, "rm_algebras_" + name)
        function.argtypes = [KINDS[kind] for kind in arguments if kind != "-"]
        function.restype = KINDS[result]
    return library


LIB = load()
