"""Write the Swift wrapper and the function table on the Swift page.

Run: python3 -I tools/gen_swift.py
Check: python3 -I tools/gen_swift.py --check
"""

from __future__ import annotations

import pathlib
import re
import sys
from dataclasses import dataclass, field

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADERS = (
    "capi/include/ricemath_algebras.h",
    "capi/include/ricemath_algebras_exact.h",
    "capi/include/ricemath_algebras_octonion.h",
)
SUPPORT = pathlib.Path("swift/Sources/RiceMathAlgebras/Support.swift")
FUNCTIONS = pathlib.Path("swift/Sources/RiceMathAlgebras/Functions.swift")
PAGE = pathlib.Path("swift/README.md")
START = "<!-- swift-function-table: start -->"
END = "<!-- swift-function-table: end -->"
PLAIN = re.compile(r"^\*\*In plain words:\*\*[^\n]*(?:\n(?!\n)[^\n]*)*", re.MULTILINE)
FUNC_LINE = re.compile(r"^(?:int32_t|const char \*)\s*(rm_algebras_\w+)\s*\((.*)\)\s*;\s*$")
KEYWORDS = {
    "associatedtype",
    "break",
    "case",
    "catch",
    "class",
    "continue",
    "default",
    "defer",
    "do",
    "else",
    "enum",
    "extension",
    "fallthrough",
    "false",
    "for",
    "func",
    "guard",
    "if",
    "import",
    "in",
    "init",
    "inout",
    "internal",
    "is",
    "let",
    "nil",
    "operator",
    "private",
    "protocol",
    "public",
    "repeat",
    "return",
    "self",
    "static",
    "struct",
    "switch",
    "throw",
    "throws",
    "true",
    "try",
    "typealias",
    "var",
    "where",
    "while",
}
BOOL_NAMES = {
    "rm_algebras_is_alternative",
    "rm_algebras_is_associative",
    "rm_algebras_is_automorphism",
    "rm_algebras_is_automorphism_i64",
    "rm_algebras_is_commutative",
    "rm_algebras_is_composition",
    "rm_algebras_is_derivation",
    "rm_algebras_is_derivation_i64",
    "rm_algebras_is_flexible",
    "rm_algebras_is_hurwitz",
    "rm_algebras_is_integral_octonion",
    "rm_algebras_is_zero_divisor_pair",
    "rm_algebras_triality_identity_holds",
    "rm_algebras_triality_identity_holds_i64",
}
SPECIALS = {
    "rm_algebras_annihilator_float_in",
    "rm_algebras_annihilator_in",
    "rm_algebras_balanced_bracketing",
    "rm_algebras_big_ratio_normalize",
    "rm_algebras_big_ratio_quotient",
    "rm_algebras_div_left_u",
    "rm_algebras_div_right_u",
    "rm_algebras_error_kind",
    "rm_algebras_error_kind_name",
    "rm_algebras_evaluate_u",
    "rm_algebras_hurwitz_for_each",
    "rm_algebras_left_bracketing",
    "rm_algebras_mean_rotation",
    "rm_algebras_mul_u",
    "rm_algebras_next_bracketing",
    "rm_algebras_octonion_for_each",
    "rm_algebras_right_bracketing",
    "rm_algebras_two_term_zero_divisor_count",
    "rm_algebras_two_term_zero_divisor_planes",
    "rm_algebras_two_term_zero_divisors",
    "rm_algebras_version",
}
SWIFT_TYPE = {
    "double": "Double",
    "float": "Float",
    "int8_t": "Int8",
    "int32_t": "Int32",
    "int64_t": "Int64",
    "uint8_t": "UInt8",
    "uint64_t": "UInt64",
    "size_t": "Int",
    "char": "String",
    "RmAlgebrasRatio": "Ratio",
    "RmAlgebrasInterval": "Interval",
}
C_ZERO = {
    "Double": "0",
    "Float": "0",
    "Int8": "0",
    "Int32": "0",
    "Int64": "0",
    "UInt8": "0",
    "UInt64": "0",
    "Int": "0",
}


def fail(text: str) -> None:
    """Raise ValueError with the text already stored."""
    message = text
    raise ValueError(message)


def camel(name: str) -> str:
    """Turn snake_case into camelCase."""
    parts = [part for part in name.split("_") if part]
    if not parts:
        return name
    head = parts[0]
    tail = "".join(part[:1].upper() + part[1:] for part in parts[1:])
    return head + tail


def swift_ident(name: str) -> str:
    """Return a Swift identifier that is not a keyword."""
    ident = camel(name)
    if ident in KEYWORDS:
        return ident + "Value"
    return ident


def stem_of(c_name: str) -> str:
    """Return the public stem of a C function name."""
    stem = c_name.removeprefix("rm_algebras_")
    if stem.startswith("cd_"):
        stem = stem.removeprefix("cd_")
    elif stem.startswith("division_"):
        stem = stem.removeprefix("division_")
    return stem.removesuffix("_f32")


def rust_name(c_name: str) -> str:
    """Return the Rust-style name used by the function page."""
    return stem_of(c_name)


def family_of(c_name: str) -> str:
    """Group a float or uncertain form with its base function."""
    stem = c_name.removeprefix("rm_algebras_").removesuffix("_f32")
    if stem == "mul_u":
        return "cd_mul"
    if stem.endswith("_u"):
        return stem[:-2]
    return stem.replace("_float_in", "_in")


def fixed_sizes() -> dict[tuple[str, str], int]:
    """Return the fixed buffer lengths that the headers leave implicit."""
    rows = {
        "rm_algebras_angle_between": {"a": 3, "b": 3},
        "rm_algebras_automorphism_defect": {"m": 64},
        "rm_algebras_automorphism_from_triple": {"u": 24, "out": 64},
        "rm_algebras_automorphism_from_triple_float": {"u": 24, "out": 64},
        "rm_algebras_automorphism_from_triple_i64": {"u": 24, "out": 64},
        "rm_algebras_compose_u": {"a": 4, "ca": 9, "b": 4, "cb": 9, "out": 4, "cov_out": 9},
        "rm_algebras_cross7": {"u": 7, "v": 7, "out": 7},
        "rm_algebras_derivation_basis": {"out": 896},
        "rm_algebras_derivation_basis_i64": {"out": 896},
        "rm_algebras_derivation_defect": {"m": 64},
        "rm_algebras_derivation_matrix": {"a": 8, "b": 8, "out": 64},
        "rm_algebras_derivation_matrix_i64": {"a": 8, "b": 8, "out": 64},
        "rm_algebras_exp_derivation": {"d": 64, "out_m": 64},
        "rm_algebras_from_axis_angle": {"axis": 3, "out": 4},
        "rm_algebras_from_euler": {"angles": 3, "out": 4},
        "rm_algebras_from_null_basis": {"p": 2, "out": 2},
        "rm_algebras_from_rotation_vector": {"vector": 3, "out": 4},
        "rm_algebras_hurwitz_div_rem_left": {"a": 4, "b": 4, "quotient": 4, "remainder": 4},
        "rm_algebras_hurwitz_div_rem_right": {"a": 4, "b": 4, "quotient": 4, "remainder": 4},
        "rm_algebras_hurwitz_mul": {"a": 4, "b": 4, "out": 4},
        "rm_algebras_hurwitz_nearest": {"p": 4, "out": 4},
        "rm_algebras_hurwitz_nearest_exact": {"num": 4, "den": 4, "out": 4},
        "rm_algebras_hurwitz_norm": {"a": 4},
        "rm_algebras_hurwitz_unit": {"out": 4},
        "rm_algebras_integral_octonion_mul": {"a": 8, "b": 8, "out": 8},
        "rm_algebras_inverse_rotation_u": {"q": 4, "cq": 9, "out": 4, "cov_out": 9},
        "rm_algebras_is_automorphism": {"m": 64},
        "rm_algebras_is_automorphism_i64": {"m": 64},
        "rm_algebras_is_derivation": {"m": 64},
        "rm_algebras_is_derivation_i64": {"m": 64},
        "rm_algebras_is_hurwitz": {"x": 4},
        "rm_algebras_is_integral_octonion": {"x": 8},
        "rm_algebras_octonion_div_rem_left": {"a": 8, "b": 8, "quotient": 8, "remainder": 8},
        "rm_algebras_octonion_div_rem_right": {"a": 8, "b": 8, "quotient": 8, "remainder": 8},
        "rm_algebras_octonion_nearest": {"p": 8, "out": 8},
        "rm_algebras_octonion_nearest_exact": {"num": 8, "den": 8, "out": 8},
        "rm_algebras_octonion_norm": {"a": 8},
        "rm_algebras_octonion_unit": {"out": 8},
        "rm_algebras_ratio_inverse": {"x": 1, "out": 1},
        "rm_algebras_ratio_new": {"x": 1, "out": 1},
        "rm_algebras_rotate": {"q": 4, "v": 3, "out": 3},
        "rm_algebras_rotate_u": {"q": 4, "cq": 9, "v": 3, "cv": 9, "out": 3, "cov_out": 9},
        "rm_algebras_rotation_from_matrix": {"matrix": 9, "out": 4},
        "rm_algebras_rotation_to_matrix": {"q": 4, "out": 9},
        "rm_algebras_slerp": {"a": 4, "b": 4, "out": 4},
        "rm_algebras_split_cos": {"z": 2, "out": 2},
        "rm_algebras_split_from_polar": {"out": 2},
        "rm_algebras_split_polar": {"z": 2, "out": 2},
        "rm_algebras_split_quaternion_from_matrix": {"m": 4, "out": 4},
        "rm_algebras_split_quaternion_kind": {"q": 4},
        "rm_algebras_split_quaternion_to_matrix": {"q": 4, "out": 4},
        "rm_algebras_split_sin": {"z": 2, "out": 2},
        "rm_algebras_split_sqrt": {"z": 2, "out": 2},
        "rm_algebras_to_axis_angle": {"q": 4, "axis": 3},
        "rm_algebras_to_euler": {"q": 4, "angles": 3},
        "rm_algebras_to_null_basis": {"z": 2, "out": 2},
        "rm_algebras_to_rotation_vector": {"q": 4, "out": 3},
        "rm_algebras_triality_identity_holds": {"u": 8, "x": 8, "y": 8},
        "rm_algebras_triality_identity_holds_i64": {"u": 8, "x": 8, "y": 8},
        "rm_algebras_triality_matrices": {"u": 8, "out": 192},
        "rm_algebras_triality_matrices_i64": {"u": 8, "out": 192},
    }
    found: dict[tuple[str, str], int] = {}
    for name, sizes in rows.items():
        for param, count in sizes.items():
            found[name, param] = count
    return found


FIXED = fixed_sizes()


@dataclass
class Param:
    """One C parameter after the length partner is absorbed."""

    name: str
    c_type: str
    const: bool
    pointer: bool
    paired: bool
    array6: bool
    hidden: bool = False


@dataclass
class Func:
    """One C function and the comment that introduces it."""

    c_name: str
    params: list[Param]
    returns_text: bool
    comment: str


@dataclass
class Api:
    """The Swift signature recorded for a float overload."""

    swift: str
    params: list[tuple[str, str]] = field(default_factory=list)
    result: str = "Void"
    c_name: str = ""


def split_args(text: str) -> list[str]:
    """Split a C parameter list on commas that are not inside parentheses."""
    parts: list[str] = []
    buf: list[str] = []
    depth = 0
    for char in text:
        if char == "(":
            depth += 1
        elif char == ")":
            depth -= 1
        if char == "," and depth == 0:
            parts.append("".join(buf).strip())
            buf = []
        else:
            buf.append(char)
    tail = "".join(buf).strip()
    if tail and tail != "void":
        parts.append(tail)
    return parts


def parse_param(part: str, *, paired: bool) -> Param:
    """Parse one C parameter."""
    if "(*" in part and "[6]" in part:
        match = re.search(r"\(\s*\*\s*(\w+)\s*\)", part)
        if match is None:
            fail(f"the array parameter is not readable: {part}")
        return Param(
            match.group(1), "int8_t", const=False, pointer=True, paired=paired, array6=True
        )
    const = part.startswith("const ")
    body = part[6:].strip() if const else part
    if body.startswith("RmAlgebrasElementCallback"):
        return Param(
            "callback",
            "callback",
            const=True,
            pointer=True,
            paired=False,
            array6=False,
            hidden=True,
        )
    pointer = "*" in body
    if pointer:
        left, _, right = body.rpartition("*")
        c_type = left.replace("const", "").strip()
        name = right.strip()
    else:
        match = re.fullmatch(r"(.+?)\s+(\w+)", body.strip())
        if match is None:
            fail(f"the parameter is not readable: {part}")
        c_type = match.group(1).strip()
        name = match.group(2)
    hidden = name == "work"
    return Param(
        name, c_type, const=const, pointer=pointer, paired=paired, array6=False, hidden=hidden
    )


def absorb(parts: list[str]) -> list[Param]:
    """Pair each pointer with its length and drop the detail pointer."""
    params: list[Param] = []
    index = 0
    while index < len(parts):
        part = parts[index]
        if part.startswith(("RmAlgebrasErrorDetail", "void *")):
            index += 1
            continue
        paired = False
        name_match = re.search(r"(\w+)\s*$", part)
        name = name_match.group(1) if name_match else ""
        if "(*" in part:
            star = re.search(r"\(\s*\*\s*(\w+)\s*\)", part)
            name = star.group(1) if star else name
        nxt = parts[index + 1] if index + 1 < len(parts) else ""
        if re.fullmatch(rf"size_t {name}_len", nxt) or re.fullmatch(rf"size_t {name}_cap", nxt):
            paired = True
            index += 1
        params.append(parse_param(part, paired=paired))
        index += 1
    return params


def read_headers(root: pathlib.Path) -> list[Func]:
    """Read every exported function from the three C headers."""
    found: list[Func] = []
    for rel in HEADERS:
        sticky = ""
        for raw in (root / rel).read_text().splitlines():
            line = raw.strip()
            if line.startswith("/*") and line.endswith("*/"):
                sticky = line[2:-2].strip()
                continue
            match = FUNC_LINE.match(line)
            if match is None:
                blank = line == "" or line.startswith(("#", "typedef", "extern"))
                if blank or line in {"{", "}"}:
                    sticky = ""
                continue
            returns_text = line.startswith("const char")
            found.append(
                Func(match.group(1), absorb(split_args(match.group(2))), returns_text, sticky)
            )
            if line.endswith("*/"):
                sticky = ""
    if not found:
        fail("the C headers have no function")
    return found


def unit_text(comment: str) -> str:
    """Return the unit phrase from a C comment."""
    for item in re.findall(r"\(([^)]+)\)", comment):
        low = item.lower()
        if "unit" in low or "radian" in low or "dimensionless" in low:
            return item
    match = re.search(r"units of [^.;]+", comment)
    if match:
        return match.group(0)
    return "unitless"


def swift_scalar(c_type: str) -> str:
    """Return the Swift type of a C scalar."""
    if c_type not in SWIFT_TYPE:
        fail(f"the C type has no Swift name: {c_type}")
    return SWIFT_TYPE[c_type]


def array_type(c_type: str) -> str:
    """Return the Swift array type of a C buffer."""
    if c_type == "RmAlgebrasRatio":
        return "[Ratio]"
    if c_type == "RmAlgebrasInterval":
        return "[Interval]"
    if c_type == "char":
        return "String"
    return f"[{swift_scalar(c_type)}]"


def doc_line(func: Func) -> str:
    """Return one documentation line."""
    text = func.comment.replace("*/", "").replace("\n", " ")
    text = "".join(char if ord(char) < 128 else " " for char in text)
    text = " ".join(text.split())
    if not text:
        text = f"Call {func.c_name}."
    if len(text) > 90:
        text = text[:87].rstrip() + "..."
    return "/// " + text


def out_count_expr(func: Func, output: Param) -> str:
    """Return the Swift expression for the length of a paired output."""
    if "mul_matrix" in func.c_name:
        return "a.count * a.count"
    if "evaluate" in func.c_name or "product_all_orders" in func.c_name:
        return "1 << sig.count"
    same = [
        param
        for param in func.params
        if param.pointer and param.const and param.c_type == output.c_type and not param.hidden
    ]
    same = [param for param in same if param.name not in {"sig", "gammas", "steps"}]
    if same:
        return f"{swift_ident(same[0].name)}.count"
    if any(param.name in {"sig", "gammas"} for param in func.params):
        return "1 << sig.count"
    return "1"


def named_result(names: set[str]) -> str | None:
    """Return a known struct name when the outputs match one."""
    pairs = {"sign", "index", "out_sign", "out_index"}
    if names <= pairs and len(names) == 2:
        return "BasisProduct"
    if names == {"quotient", "remainder"}:
        return "DivRem"
    if "cov_out" in names and names <= {"out", "cov_out"}:
        return "UncertainResult"
    return None


def one_result(func: Func, param: Param) -> str:
    """Return the Swift type of a single output."""
    if param.array6:
        return "[[Int8]]"
    flag = func.c_name in BOOL_NAMES and param.c_type == "int32_t"
    wide = param.pointer and (param.paired or fixed_len(func, param) is not None)
    if wide:
        return "Bool" if flag else array_type(param.c_type)
    if flag:
        return "Bool"
    return swift_scalar(param.c_type)


def result_type(func: Func, outputs: list[Param]) -> str:
    """Return the Swift result type of a default function."""
    named = named_result({param.name for param in outputs})
    if named is not None:
        return named
    if len(outputs) == 1:
        return one_result(func, outputs[0])
    return swift_ident(stem_of(func.c_name)) + "Result"


def is_public_input(param: Param) -> bool:
    """Return true when the caller passes this parameter."""
    if param.hidden:
        return False
    return param.const or not param.pointer


def input_params(func: Func) -> list[tuple[str, str]]:
    """Return the public Swift parameters of a default function."""
    items: list[tuple[str, str]] = []
    for param in func.params:
        if not is_public_input(param):
            continue
        ident = swift_ident(param.name)
        if param.c_type == "char" and param.pointer:
            items.append((ident, "String"))
        elif param.pointer:
            items.append((ident, array_type(param.c_type)))
        else:
            items.append((ident, swift_scalar(param.c_type)))
    return items


def signature(name: str, params: list[tuple[str, str]], result: str, *, throws: bool) -> str:
    """Return one Swift function signature line."""
    args = ", ".join(f"_ {ident}: {kind}" for ident, kind in params)
    tail = " throws" if throws else ""
    arrow = "" if result == "Void" else f" -> {result}"
    return f"public func {name}({args}){tail}{arrow}"


def banner() -> list[str]:
    """Return the three-line header of a generated Swift file."""
    return [
        "// DO NOT EDIT. tools/gen_swift.py writes this file.",
        "// Generated from the C headers of ricemath-algebras.",
        "import CRiceMathAlgebras",
        "",
    ]


def support_lines() -> list[str]:
    """Return the Swift support types shared by every wrapper."""
    body = """
import Foundation

/// The kind of a failure from the C library.
public enum ErrorKind: Int32, Equatable, Sendable, CustomStringConvertible {
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknown = 5

    /// Build a kind from a C return code.
    public static func from(code: Int32) -> ErrorKind {
        ErrorKind(rawValue: code & 255) ?? .unknown
    }

    /// Return the short name of the kind.
    public var description: String {
        switch self {
        case .invalidInput: "invalidInput"
        case .noValue: "noValue"
        case .nullPointer: "nullPointer"
        case .panic: "panic"
        case .unknown: "unknown"
        }
    }
}

/// A failure from the C library. Read `kind`, then `field` and `reason`.
public struct AlgebraError: Error, Equatable, Sendable, CustomStringConvertible {
    public var kind: ErrorKind
    public var position: Int
    public var field: String
    public var reason: String
    public var expected: UInt64?
    public var found: UInt64?
    public var index: UInt64?
    public var expectedValue: Double?
    public var foundValue: Double?

    /// Return `kind: reason`, or only the kind when the reason is empty.
    public var message: String {
        reason.isEmpty ? String(describing: kind) : "\\(kind): \\(reason)"
    }

    /// Return the same text as `message`.
    public var description: String { message }

    init(
        kind: ErrorKind, position: Int, field: String, reason: String,
        expected: UInt64?, found: UInt64?, index: UInt64?,
        expectedValue: Double?, foundValue: Double?
    ) {
        self.kind = kind
        self.position = position
        self.field = field
        self.reason = reason
        self.expected = expected
        self.found = found
        self.index = index
        self.expectedValue = expectedValue
        self.foundValue = foundValue
    }

    /// Throw when the C call failed.
    static func throwIfNeeded(_ code: Int32, _ detail: RmAlgebrasErrorDetail) throws {
        if code != 0 {
            throw AlgebraError(code: code, detail: detail)
        }
    }

    /// Build an invalid-input error. `expected` and `found` are lengths when set.
    static func invalid(
        _ field: String, _ position: Int, _ reason: String,
        expected: UInt64? = nil, found: UInt64? = nil
    ) -> AlgebraError {
        AlgebraError(
            kind: .invalidInput, position: position, field: field, reason: reason,
            expected: expected, found: found, index: nil,
            expectedValue: nil, foundValue: nil)
    }

    /// Build the error for a float result that is not finite.
    static func notFinite() -> AlgebraError {
        AlgebraError(
            kind: .noValue, position: -1, field: "", reason: "a float result is not finite",
            expected: nil, found: nil, index: nil, expectedValue: nil, foundValue: nil)
    }

    init(code: Int32, detail: RmAlgebrasErrorDetail) {
        kind = ErrorKind.from(code: code)
        position = Int(code >> 8) - 1
        field = bytesText(detail.field)
        reason = bytesText(detail.reason)
        let mark = detail.set
        expected = (mark & 1) != 0 ? detail.expected : nil
        found = (mark & 2) != 0 ? detail.found : nil
        index = (mark & 4) != 0 ? detail.index : nil
        expectedValue = (mark & 8) != 0 ? detail.expected_value : nil
        foundValue = (mark & 16) != 0 ? detail.found_value : nil
    }
}

/// The sign and the index of a basis product.
public struct BasisProduct: Sendable, Equatable {
    public var sign: Int8
    public var index: Int
    /// Store a sign and an index.
    public init(sign: Int8, index: Int) {
        self.sign = sign
        self.index = index
    }
}

/// A quotient and a remainder of an integral division.
public struct DivRem: Sendable, Equatable {
    public var quotient: [Int64]
    public var remainder: [Int64]
    /// Store both parts of a division with remainder.
    public init(quotient: [Int64], remainder: [Int64]) {
        self.quotient = quotient
        self.remainder = remainder
    }
}

/// The element count and the plane count of the two-term zero divisors.
public struct ElementPlaneCount: Sendable, Equatable {
    public var elements: Int
    public var planes: Int
    /// Store both counts.
    public init(elements: Int, planes: Int) {
        self.elements = elements
        self.planes = planes
    }
}

/// The next bracketing of a product, and whether another one follows.
public struct NextBracketing: Sendable, Equatable {
    public var word: [Int32]
    public var more: Bool
    /// Store the word and the flag.
    public init(word: [Int32], more: Bool) {
        self.word = word
        self.more = more
    }
}

/// An exact fraction stored as two 128-bit parts. Each part is a high and a low word.
public struct Ratio: Sendable, Equatable {
    public var numeratorHigh: Int64
    public var numeratorLow: UInt64
    public var denominatorHigh: Int64
    public var denominatorLow: UInt64
    /// Store the four words of a fraction.
    public init(
        numeratorHigh: Int64, numeratorLow: UInt64,
        denominatorHigh: Int64, denominatorLow: UInt64
    ) {
        self.numeratorHigh = numeratorHigh
        self.numeratorLow = numeratorLow
        self.denominatorHigh = denominatorHigh
        self.denominatorLow = denominatorLow
    }
}

/// A closed interval of two finite doubles.
public struct Interval: Sendable, Equatable {
    public var lo: Double
    public var hi: Double
    /// Store the two ends.
    public init(lo: Double, hi: Double) {
        self.lo = lo
        self.hi = hi
    }
}

/// The note that goes with every standard deviation from this package.
public let uncertaintyNote =
    "The standard deviation is one sigma. It is not a sure bound. " +
    "The first derivative leaves out a small second-order term."

/// A value, its covariance, the standard deviations, and the note.
public struct UncertainResult: Sendable, Equatable {
    public var value: [Double]
    public var covariance: [Double]
    public var standardDeviations: [Double]
    public var note: String
    /// Store a value and a covariance, and fill the standard deviations.
    public init(value: [Double], covariance: [Double]) {
        self.value = value
        self.covariance = covariance
        self.standardDeviations = RiceMathAlgebras.standardDeviations(
            covariance, valueCount: value.count)
        self.note = uncertaintyNote
    }
}

/// Turn a covariance into one standard deviation per diagonal entry.
public func standardDeviations(_ covariance: [Double], valueCount: Int) -> [Double] {
    let count = deviationCount(covariance, valueCount)
    var out: [Double] = []
    var index = 0
    while index < count {
        let slot = index * count + index
        let cell = slot < covariance.count ? covariance[slot] : 0
        out.append(cell > 0 ? cell.squareRoot() : 0)
        index += 1
    }
    return out
}

func deviationCount(_ covariance: [Double], _ valueCount: Int) -> Int {
    if covariance.count == valueCount * valueCount {
        return valueCount
    }
    var count = 0
    while count * count < covariance.count {
        count += 1
    }
    if count * count == covariance.count {
        return count
    }
    return 0
}

func bytesText<T>(_ value: T) -> String {
    withUnsafePointer(to: value) { pointer in
        pointer.withMemoryRebound(to: CChar.self, capacity: MemoryLayout<T>.size) {
            String(cString: $0)
        }
    }
}

func floatValues(_ values: [Double]) throws -> [Float] {
    let out = values.map { Float($0) }
    if out.contains(where: { !$0.isFinite }) {
        throw AlgebraError.notFinite()
    }
    return out
}

func floatValue(_ value: Double) throws -> Float {
    let out = Float(value)
    if !out.isFinite {
        throw AlgebraError.notFinite()
    }
    return out
}

func storeWide(_ high: Int64, _ low: UInt64, _ raw: UnsafeMutableRawPointer) {
    raw.storeBytes(of: low, as: UInt64.self)
    raw.advanced(by: 8).storeBytes(of: high, as: Int64.self)
}

func loadWide(_ raw: UnsafeRawPointer) -> (Int64, UInt64) {
    let low = raw.load(as: UInt64.self)
    let high = raw.advanced(by: 8).load(as: Int64.self)
    return (high, low)
}

func writeRatio(_ value: Ratio, _ raw: UnsafeMutableRawPointer) {
    storeWide(value.numeratorHigh, value.numeratorLow, raw)
    storeWide(value.denominatorHigh, value.denominatorLow, raw.advanced(by: 16))
}

func readRatio(_ raw: UnsafeRawPointer) -> Ratio {
    let num = loadWide(raw)
    let den = loadWide(raw.advanced(by: 16))
    return Ratio(
        numeratorHigh: num.0, numeratorLow: num.1,
        denominatorHigh: den.0, denominatorLow: den.1)
}

func needCount(_ count: Int, _ name: String, _ position: Int) throws {
    if count < 0 {
        throw AlgebraError.invalid(name, position, "the length is negative")
    }
}

final class CallbackBox {
    let width: Int
    var rows: [[Int64]] = []
    init(width: Int) { self.width = width }
}

func elementCallback(_ element: UnsafePointer<Int64>?, _ ctx: UnsafeMutableRawPointer?) {
    guard let element, let ctx else { return }
    let box = Unmanaged<CallbackBox>.fromOpaque(ctx).takeUnretainedValue()
    box.rows.append(Array(UnsafeBufferPointer(start: element, count: box.width)))
}

func fillRatios(_ values: [Ratio], _ raw: inout [RmAlgebrasRatio]) {
    raw.withUnsafeMutableBufferPointer { pointer in
        guard let base = pointer.baseAddress else { return }
        var index = 0
        while index < values.count && index < pointer.count {
            writeRatio(values[index], UnsafeMutableRawPointer(base.advanced(by: index)))
            index += 1
        }
    }
}

func takeRatios(_ raw: [RmAlgebrasRatio], _ count: Int) -> [Ratio] {
    raw.withUnsafeBufferPointer { pointer in
        guard let base = pointer.baseAddress else { return [] }
        var out: [Ratio] = []
        var index = 0
        let limit = min(count, pointer.count)
        while index < limit {
            out.append(readRatio(UnsafeRawPointer(base.advanced(by: index))))
            index += 1
        }
        return out
    }
}

func fillIntervals(_ values: [Interval]) -> [RmAlgebrasInterval] {
    var out: [RmAlgebrasInterval] = []
    for value in values {
        var slot = RmAlgebrasInterval()
        slot.lo = value.lo
        slot.hi = value.hi
        out.append(slot)
    }
    if out.isEmpty {
        out.append(RmAlgebrasInterval())
    }
    return out
}

func takeIntervals(_ raw: [RmAlgebrasInterval], _ count: Int) -> [Interval] {
    var out: [Interval] = []
    var index = 0
    let limit = min(count, raw.count)
    while index < limit {
        out.append(Interval(lo: raw[index].lo, hi: raw[index].hi))
        index += 1
    }
    return out
}
"""
    lines = banner()
    lines.append("import Foundation")
    lines.append("")
    for line in body.strip().splitlines():
        if line == "import Foundation":
            continue
        lines.append(line)
    lines.append("")
    return lines


def alloc_detail() -> list[str]:
    """Return lines that allocate one error-detail record."""
    return [
        "    let detailP = UnsafeMutablePointer<RmAlgebrasErrorDetail>.allocate(capacity: 1)",
        "    detailP.initialize(to: RmAlgebrasErrorDetail())",
        "    defer { detailP.deinitialize(count: 1); detailP.deallocate() }",
    ]


def nest_call(binds: list[str], call: str) -> list[str]:
    """Nest buffer bindings around one C call."""
    if not binds:
        return [f"    let code: Int32 = {call}"]
    lines = [f"    let code: Int32 = {binds[0]}"]
    pad = "        "
    for opener in binds[1:]:
        lines.append(pad + opener)
        pad += "    "
    lines.append(pad + call)
    for _ in binds:
        pad = pad[:-4]
        lines.append(pad + "}")
    return lines


def emit_version_group(func: Func) -> tuple[list[str], Api | None]:
    """Emit version and error-kind helpers."""
    if func.c_name == "rm_algebras_version":
        lines = [
            "/// Return the version text of the C library.",
            "public func version() -> String {",
            '    guard let text = rm_algebras_version() else { return "" }',
            "    return String(cString: text)",
            "}",
            "",
        ]
        return lines, Api("version", [], "String", func.c_name)
    if func.c_name == "rm_algebras_error_kind":
        lines = [
            "/// Return the kind of a C return code.",
            "public func errorKind(_ code: Int32) -> ErrorKind {",
            "    ErrorKind.from(code: rm_algebras_error_kind(code))",
            "}",
            "",
        ]
        return lines, Api("errorKind", [("code", "Int32")], "ErrorKind", func.c_name)
    lines = [
        "/// Return the C name of the kind of a return code.",
        "public func errorKindName(_ code: Int32) -> String {",
        '    guard let text = rm_algebras_error_kind_name(code) else { return "unknown" }',
        "    return String(cString: text)",
        "}",
        "",
    ]
    return lines, Api("errorKindName", [("code", "Int32")], "String", func.c_name)


def fixed_len(func: Func, param: Param) -> int | None:
    """Return a fixed length, including one value for a single fraction or interval."""
    found = FIXED.get((func.c_name, param.name))
    if found is not None:
        return found
    if param.c_type in {"RmAlgebrasRatio", "RmAlgebrasInterval"} and not param.paired:
        return 1
    return None


def buffer_zero(c_type: str) -> str:
    """Return a Swift dummy element for an empty buffer."""
    if c_type == "RmAlgebrasRatio":
        return "RmAlgebrasRatio()"
    if c_type == "RmAlgebrasInterval":
        return "RmAlgebrasInterval()"
    return "0"


@dataclass
class Emit:
    """Buffers collected while one wrapper is written."""

    lines: list[str]
    binds: list[str]
    args: list[str]
    produced: list[tuple[str, str, str]]
    index: int = 0


def length_error(ident: str, position: int, fixed: int) -> list[str]:
    """Return a throw for one fixed-length buffer, with both lengths."""
    reason = f"the length must be {fixed}"
    head = f'        throw AlgebraError.invalid("{ident}", {position},'
    tail = f'            "{reason}", expected: {fixed}, found: UInt64({ident}.count))'
    return [
        f"    if {ident}.count != {fixed} {{",
        head,
        tail,
        "    }",
    ]


def add_length_checks(func: Func, lines: list[str]) -> None:
    """Reject a fixed buffer whose Swift array has the wrong length."""
    position = 0
    for param in func.params:
        if not param.const or param.hidden:
            continue
        fixed = fixed_len(func, param)
        if fixed is not None and param.pointer:
            ident = swift_ident(param.name)
            lines.extend(length_error(ident, position, fixed))
        position += 1


def add_work(func: Func, param: Param, emit: Emit) -> None:
    """Allocate the hidden work buffer."""
    kind = swift_scalar(param.c_type)
    if "large" in func.c_name:
        emit.lines.append("    let workCount = try largeWorkLen(a.count)")
    else:
        emit.lines.append("    let workCount = try zeroDivisorWorkLen(sig.count)")
    emit.lines.append(f"    var work = [{kind}](repeating: 0, count: max(workCount, 1))")
    emit.binds.append(f"work.withUnsafeMutableBufferPointer {{ p{emit.index} in")
    emit.args.append(f"p{emit.index}.baseAddress!")
    emit.args.append("workCount")
    emit.index += 1


def add_const(param: Param, emit: Emit) -> None:
    """Bind one input buffer."""
    ident = swift_ident(param.name)
    holder = f"hold{emit.index}"
    if param.c_type == "char":
        emit.binds.append(f"{ident}.withCString {{ p{emit.index} in")
        emit.args.append(f"p{emit.index}")
        emit.index += 1
        return
    if param.c_type == "RmAlgebrasRatio":
        emit.lines.append(f"    var {holder} = [RmAlgebrasRatio](")
        emit.lines.append(
            f"        repeating: RmAlgebrasRatio(), count: max({ident}.count, 1))"
        )
        emit.lines.append(f"    fillRatios({ident}, &{holder})")
    elif param.c_type == "RmAlgebrasInterval":
        emit.lines.append(f"    let {holder} = fillIntervals({ident})")
    else:
        emit.lines.append(f"    var {holder} = {ident}")
        zero = buffer_zero(param.c_type)
        emit.lines.append(f"    if {holder}.isEmpty {{ {holder} = [{zero}] }}")
    emit.binds.append(f"{holder}.withUnsafeBufferPointer {{ p{emit.index} in")
    emit.args.append(f"p{emit.index}.baseAddress!")
    if param.paired:
        emit.args.append(f"{ident}.count")
    emit.index += 1


def add_scalar_out(param: Param, emit: Emit) -> None:
    """Allocate one scalar output."""
    ident = swift_ident(param.name)
    kind = swift_scalar(param.c_type)
    local = f"{ident}P"
    emit.lines.append(f"    let {local} = UnsafeMutablePointer<{kind}>.allocate(capacity: 1)")
    emit.lines.append(f"    {local}.initialize(to: 0)")
    emit.lines.append(f"    defer {{ {local}.deinitialize(count: 1); {local}.deallocate() }}")
    emit.args.append(local)
    emit.produced.append((param.name, f"{local}.pointee", kind))


def array_holder(param: Param, holder: str, count_expr: str) -> list[str]:
    """Return the lines that allocate one output array."""
    if param.c_type == "RmAlgebrasRatio":
        return [
            f"    var {holder} = [RmAlgebrasRatio](",
            f"        repeating: RmAlgebrasRatio(), count: max({count_expr}, 1))",
        ]
    if param.c_type == "RmAlgebrasInterval":
        return [
            f"    var {holder} = [RmAlgebrasInterval](",
            f"        repeating: RmAlgebrasInterval(), count: max({count_expr}, 1))",
        ]
    kind = swift_scalar(param.c_type)
    text = f"    var {holder} = [{kind}](repeating: 0, count: max({count_expr}, 1))"
    return [text]


def taken_expr(param: Param, holder: str, count_expr: str, fixed: int | None) -> str:
    """Return the Swift expression that reads one output array."""
    if param.c_type == "RmAlgebrasRatio":
        return f"takeRatios({holder}, {count_expr})"
    if param.c_type == "RmAlgebrasInterval":
        return f"takeIntervals({holder}, {count_expr})"
    if fixed is None:
        return f"Array({holder}.prefix({count_expr}))"
    return holder


def add_array_out(func: Func, param: Param, emit: Emit) -> None:
    """Allocate one array output and record how to read it."""
    fixed = fixed_len(func, param)
    count_expr = str(fixed) if fixed is not None else out_count_expr(func, param)
    holder = f"out{emit.index}"
    emit.lines.extend(array_holder(param, holder, count_expr))
    emit.binds.append(f"{holder}.withUnsafeMutableBufferPointer {{ p{emit.index} in")
    emit.args.append(f"p{emit.index}.baseAddress!")
    if param.paired:
        emit.args.append(count_expr)
    made = taken_expr(param, holder, count_expr, fixed)
    emit.produced.append((param.name, made, array_type(param.c_type)))
    emit.index += 1


def bind_param(func: Func, param: Param, emit: Emit) -> None:
    """Bind one C parameter."""
    if param.hidden and param.name == "work":
        add_work(func, param, emit)
        return
    if param.hidden:
        return
    if param.pointer and param.const:
        add_const(param, emit)
        return
    if not param.pointer:
        emit.args.append(swift_ident(param.name))
        return
    fixed = fixed_len(func, param)
    if fixed is None and not param.paired:
        add_scalar_out(param, emit)
        return
    add_array_out(func, param, emit)


def emit_default(func: Func) -> tuple[list[str], Api, tuple[str, list[str]] | None]:
    """Emit one ordinary wrapper."""
    outputs = [
        param
        for param in func.params
        if param.pointer and not param.const and not param.hidden
    ]
    inputs = input_params(func)
    name = swift_ident(stem_of(func.c_name))
    result = result_type(func, outputs)
    lines = [doc_line(func), signature(name, inputs, result, throws=True) + " {"]
    emit = Emit(lines, [], [], [])
    add_length_checks(func, lines)
    for param in func.params:
        bind_param(func, param, emit)
    lines.extend(alloc_detail())
    emit.args.append("detailP")
    call = f"{func.c_name}({', '.join(emit.args)})"
    lines.extend(nest_call(emit.binds, call))
    lines.append("    try AlgebraError.throwIfNeeded(code, detailP.pointee)")
    lines.extend(return_lines(result, emit.produced))
    lines.append("}")
    lines.append("")
    struct: tuple[str, list[str]] | None = None
    if result.endswith("Result") and result != "UncertainResult":
        fields = [(swift_ident(key), kind) for key, _expr, kind in emit.produced]
        struct = (result, struct_lines(result, fields))
    api = Api(name, inputs, result, func.c_name)
    return lines, api, struct


def struct_lines(name: str, fields: list[tuple[str, str]]) -> list[str]:
    """Return a Sendable struct for several outputs."""
    lines = [f"/// Parts of `{name}`.", f"public struct {name}: Sendable, Equatable {{"]
    for ident, kind in fields:
        lines.append(f"    public var {ident}: {kind}")
    args = ", ".join(f"{ident}: {kind}" for ident, kind in fields)
    lines.append("    /// Store the parts.")
    lines.append(f"    public init({args}) {{")
    for ident, _kind in fields:
        lines.append(f"        self.{ident} = {ident}")
    lines.append("    }")
    lines.append("}")
    lines.append("")
    return lines


def named_return(result: str, values: dict[str, str]) -> list[str] | None:
    """Return lines for a named result, or None when the result is plain."""
    if result == "BasisProduct":
        sign = values.get("out_sign", values.get("sign", "0"))
        index = values.get("out_index", values.get("index", "0"))
        text = f"    return BasisProduct(sign: {sign}, index: Int({index}))"
        return [text]
    if result == "DivRem":
        quotient = values.get("quotient", "[]")
        remainder = values.get("remainder", "[]")
        text = f"    return DivRem(quotient: {quotient}, remainder: {remainder})"
        return [text]
    if result == "UncertainResult":
        value = values.get("out", "[]")
        covariance = values.get("cov_out", "[]")
        head = "    return UncertainResult(value: "
        text = head + value + ", covariance: " + covariance + ")"
        return [text]
    return None


def plain_return(result: str, produced: list[tuple[str, str, str]]) -> list[str]:
    """Return the lines for a Bool, a struct, a scalar or one array."""
    if result == "Bool":
        return [f"    return {produced[0][1]} != 0"]
    if result.endswith("Result"):
        args = ", ".join(
            f"{swift_ident(name)}: {expr}" for name, expr, _kind in produced
        )
        return [f"    return {result}({args})"]
    if not produced:
        return []
    expr = produced[0][1]
    if result == "Int" and expr.endswith(".pointee"):
        return [f"    return Int({expr})"]
    return [f"    return {expr}"]


def return_lines(result: str, produced: list[tuple[str, str, str]]) -> list[str]:
    """Return the lines that build the Swift result."""
    values = {name: expr for name, expr, _kind in produced}
    named = named_return(result, values)
    if named is not None:
        return named
    return plain_return(result, produced)


def require_sizes(func: Func) -> None:
    """Reject a const buffer that has neither a length nor a fixed size."""
    if func.c_name in SPECIALS or func.returns_text:
        return
    for param in func.params:
        if param.hidden or not param.pointer or not param.const or param.paired:
            continue
        if param.c_type in {"RmAlgebrasRatio", "RmAlgebrasInterval"}:
            continue
        if (func.c_name, param.name) not in FIXED:
            fail(f"{func.c_name} parameter {param.name} has no length")


def detail_block() -> list[str]:
    """Return the lines that allocate one error detail."""
    return alloc_detail()


def emit_pairs(func: Func) -> tuple[list[str], Api, None]:
    """Emit the two-term zero-divisor list. Probe, then fill."""
    lines = [
        doc_line(func),
        "public func twoTermZeroDivisors(_ sig: [Int8]) throws -> [[Int8]] {",
        "    let hold = sig.isEmpty ? [Int8(0)] : sig",
        "    let countP = UnsafeMutablePointer<Int>.allocate(capacity: 1)",
        "    countP.initialize(to: 0)",
        "    defer { countP.deinitialize(count: 1); countP.deallocate() }",
        *detail_block(),
        "    var probeRows = [(Int8, Int8, Int8, Int8, Int8, Int8)](repeating:",
        "        (0, 0, 0, 0, 0, 0), count: 1)",
        "    let probe = hold.withUnsafeBufferPointer { sigP in",
        "        probeRows.withUnsafeMutableBufferPointer { outP in",
        "            rm_algebras_two_term_zero_divisors(",
        "                sigP.baseAddress!, sig.count, outP.baseAddress!, 0,",
        "                countP, detailP)",
        "        }",
        "    }",
        "    try AlgebraError.throwIfNeeded(probe, detailP.pointee)",
        "    let total = countP.pointee",
        "    if total == 0 { return [] }",
        "    var rows = [(Int8, Int8, Int8, Int8, Int8, Int8)](repeating:",
        "        (0, 0, 0, 0, 0, 0), count: total)",
        "    let code = hold.withUnsafeBufferPointer { sigP in",
        "        rows.withUnsafeMutableBufferPointer { outP in",
        "            rm_algebras_two_term_zero_divisors(",
        "                sigP.baseAddress!, sig.count, outP.baseAddress!, total,",
        "                countP, detailP)",
        "        }",
        "    }",
        "    try AlgebraError.throwIfNeeded(code, detailP.pointee)",
        "    return rows.map { [$0.0, $0.1, $0.2, $0.3, $0.4, $0.5] }",
        "}",
        "",
    ]
    api = Api("twoTermZeroDivisors", [("sig", "[Int8]")], "[[Int8]]", func.c_name)
    return lines, api, None


def emit_planes(func: Func) -> tuple[list[str], Api, None]:
    """Emit the plane list. The count call reports the full total."""
    lines = [
        doc_line(func),
        "public func twoTermZeroDivisorPlanes(_ levels: Int) throws -> [[UInt8]] {",
        "    let countP = UnsafeMutablePointer<Int>.allocate(capacity: 1)",
        "    countP.initialize(to: 0)",
        "    defer { countP.deinitialize(count: 1); countP.deallocate() }",
        *detail_block(),
        "    var dummy = [UInt8](repeating: 0, count: 2)",
        "    let probe = dummy.withUnsafeMutableBufferPointer { outP in",
        "        rm_algebras_two_term_zero_divisor_planes(",
        "            levels, outP.baseAddress!, 0, countP, detailP)",
        "    }",
        "    try AlgebraError.throwIfNeeded(probe, detailP.pointee)",
        "    let total = countP.pointee",
        "    if total == 0 { return [] }",
        "    var raw = [UInt8](repeating: 0, count: total * 2)",
        "    let code = raw.withUnsafeMutableBufferPointer { outP in",
        "        rm_algebras_two_term_zero_divisor_planes(",
        "            levels, outP.baseAddress!, total, countP, detailP)",
        "    }",
        "    try AlgebraError.throwIfNeeded(code, detailP.pointee)",
        "    var rows: [[UInt8]] = []",
        "    var index = 0",
        "    while index < total {",
        "        rows.append([raw[index * 2], raw[index * 2 + 1]])",
        "        index += 1",
        "    }",
        "    return rows",
        "}",
        "",
    ]
    api = Api("twoTermZeroDivisorPlanes", [("levels", "Int")], "[[UInt8]]", func.c_name)
    return lines, api, None


def emit_plane_count(func: Func) -> tuple[list[str], Api, None]:
    """Emit the element and plane counts."""
    lines = [
        doc_line(func),
        "public func twoTermZeroDivisorCount(_ levels: Int) throws -> ElementPlaneCount {",
        "    let elementsP = UnsafeMutablePointer<Int>.allocate(capacity: 1)",
        "    let planesP = UnsafeMutablePointer<Int>.allocate(capacity: 1)",
        "    elementsP.initialize(to: 0)",
        "    planesP.initialize(to: 0)",
        "    defer {",
        "        elementsP.deinitialize(count: 1); elementsP.deallocate()",
        "        planesP.deinitialize(count: 1); planesP.deallocate()",
        "    }",
        *detail_block(),
        "    let code = rm_algebras_two_term_zero_divisor_count(",
        "        levels, elementsP, planesP, detailP)",
        "    try AlgebraError.throwIfNeeded(code, detailP.pointee)",
        "    return ElementPlaneCount(elements: elementsP.pointee, planes: planesP.pointee)",
        "}",
        "",
    ]
    api = Api(
        "twoTermZeroDivisorCount", [("levels", "Int")], "ElementPlaneCount", func.c_name
    )
    return lines, api, None


def emit_annihilator(func: Func, *, floats: bool) -> tuple[list[str], Api, None]:
    """Emit an annihilator basis. The buffer holds one full basis."""
    name = "annihilatorFloatIn" if floats else "annihilatorIn"
    kind = "Double" if floats else "Int64"
    c_name = func.c_name
    lines = [
        doc_line(func),
        signature(
            name,
            [("sig", "[Int8]"), ("sideCode", "Int32"), ("v", f"[{kind}]")],
            f"[{kind}]",
            throws=True,
        )
        + " {",
        "    let dim = 1 << sig.count",
        "    let workCount = try zeroDivisorWorkLen(sig.count)",
        f"    var work = [{kind}](repeating: 0, count: max(workCount, 1))",
        f"    var out = [{kind}](repeating: 0, count: max(dim * dim, 1))",
        "    let holdSig = sig.isEmpty ? [Int8(0)] : sig",
        "    let holdV = v.isEmpty ? [0] : v",
        "    let countP = UnsafeMutablePointer<Int>.allocate(capacity: 1)",
        "    countP.initialize(to: 0)",
        "    defer { countP.deinitialize(count: 1); countP.deallocate() }",
        *detail_block(),
        "    let code = holdSig.withUnsafeBufferPointer { sigP in",
        "        holdV.withUnsafeBufferPointer { vP in",
        "            work.withUnsafeMutableBufferPointer { workP in",
        "                out.withUnsafeMutableBufferPointer { outP in",
        f"                    {c_name}(",
        "                        sigP.baseAddress!, sig.count, sideCode,",
        "                        vP.baseAddress!, v.count, workP.baseAddress!, workCount,",
        "                        outP.baseAddress!, dim * dim, countP, detailP)",
        "                }",
        "            }",
        "        }",
        "    }",
        "    try AlgebraError.throwIfNeeded(code, detailP.pointee)",
        "    return Array(out.prefix(countP.pointee * dim))",
        "}",
        "",
    ]
    api = Api(
        name,
        [("sig", "[Int8]"), ("sideCode", "Int32"), ("v", f"[{kind}]")],
        f"[{kind}]",
        func.c_name,
    )
    return lines, api, None


def emit_each(func: Func, *, hurwitz: bool) -> tuple[list[str], Api, None]:
    """Emit a callback that collects each integral element."""
    if hurwitz:
        lines = [
            doc_line(func),
            "public func hurwitzForEach(_ n: UInt64) throws -> [[Int64]] {",
            "    let box = CallbackBox(width: 4)",
            "    let ctx = Unmanaged.passUnretained(box).toOpaque()",
            *detail_block(),
            "    let code = rm_algebras_hurwitz_for_each(n, elementCallback, ctx, detailP)",
            "    try AlgebraError.throwIfNeeded(code, detailP.pointee)",
            "    return box.rows",
            "}",
            "",
        ]
        api = Api("hurwitzForEach", [("n", "UInt64")], "[[Int64]]", func.c_name)
        return lines, api, None
    lines = [
        doc_line(func),
        "public func octonionForEach(_ order: Int, _ n: UInt64) throws -> [[Int64]] {",
        "    let box = CallbackBox(width: 8)",
        "    let ctx = Unmanaged.passUnretained(box).toOpaque()",
        *detail_block(),
        "    let code = rm_algebras_octonion_for_each(",
        "        order, n, elementCallback, ctx, detailP)",
        "    try AlgebraError.throwIfNeeded(code, detailP.pointee)",
        "    return box.rows",
        "}",
        "",
    ]
    api = Api(
        "octonionForEach",
        [("order", "Int"), ("n", "UInt64")],
        "[[Int64]]",
        func.c_name,
    )
    return lines, api, None


def emit_bracketing(func: Func) -> tuple[list[str], Api, None]:
    """Emit one bracketing. The length call sizes the buffer."""
    name = swift_ident(stem_of(func.c_name))
    lines = [
        doc_line(func),
        f"public func {name}(_ n: Int) throws -> [Int32] {{",
        "    let length = try bracketingLength(n)",
        "    var out = [Int32](repeating: 0, count: max(length, 1))",
        "    let writtenP = UnsafeMutablePointer<Int>.allocate(capacity: 1)",
        "    writtenP.initialize(to: 0)",
        "    defer { writtenP.deinitialize(count: 1); writtenP.deallocate() }",
        *detail_block(),
        "    let code = out.withUnsafeMutableBufferPointer { outP in",
        f"        {func.c_name}(n, outP.baseAddress!, length, writtenP, detailP)",
        "    }",
        "    try AlgebraError.throwIfNeeded(code, detailP.pointee)",
        "    return Array(out.prefix(writtenP.pointee))",
        "}",
        "",
    ]
    api = Api(name, [("n", "Int")], "[Int32]", func.c_name)
    return lines, api, None


def emit_next(func: Func) -> tuple[list[str], Api, None]:
    """Emit the step to the next bracketing."""
    lines = [
        doc_line(func),
        "public func nextBracketing(_ word: [Int32]) throws -> NextBracketing {",
        "    var copy = word.isEmpty ? [Int32(0)] : word",
        "    let moreP = UnsafeMutablePointer<Int32>.allocate(capacity: 1)",
        "    moreP.initialize(to: 0)",
        "    defer { moreP.deinitialize(count: 1); moreP.deallocate() }",
        *detail_block(),
        "    let code = copy.withUnsafeMutableBufferPointer { wordP in",
        "        rm_algebras_next_bracketing(",
        "            wordP.baseAddress!, word.count, moreP, detailP)",
        "    }",
        "    try AlgebraError.throwIfNeeded(code, detailP.pointee)",
        "    let kept = word.isEmpty ? [] : copy",
        "    return NextBracketing(word: kept, more: moreP.pointee != 0)",
        "}",
        "",
    ]
    api = Api("nextBracketing", [("word", "[Int32]")], "NextBracketing", func.c_name)
    return lines, api, None


def emit_big_ratio(func: Func) -> tuple[list[str], Api, None]:
    """Emit a decimal big-fraction call. Ask for the size, then fill."""
    name = swift_ident(stem_of(func.c_name))
    two = func.c_name.endswith("_quotient")
    params = "[_ x: String, _ y: String]" if two else "[_ x: String]"
    inputs = [("x", "String"), ("y", "String")] if two else [("x", "String")]
    lines = [
        doc_line(func),
        f"public func {name}({params[1:-1]}) throws -> String {{",
        "    let neededP = UnsafeMutablePointer<Int>.allocate(capacity: 1)",
        "    neededP.initialize(to: 0)",
        "    defer { neededP.deinitialize(count: 1); neededP.deallocate() }",
        *detail_block(),
        "    var dummy = [CChar](repeating: 0, count: 1)",
        "    let probe = x.withCString { xP in",
    ]
    if two:
        lines += [
            "        y.withCString { yP in",
            "            dummy.withUnsafeMutableBufferPointer { outP in",
            f"                {func.c_name}(",
            "                    xP, yP, outP.baseAddress!, 0, neededP, detailP)",
            "            }",
            "        }",
        ]
    else:
        lines += [
            "        dummy.withUnsafeMutableBufferPointer { outP in",
            f"            {func.c_name}(xP, outP.baseAddress!, 0, neededP, detailP)",
            "        }",
        ]
    lines += [
        "    }",
        "    try AlgebraError.throwIfNeeded(probe, detailP.pointee)",
        "    let cap = neededP.pointee",
        '    if cap <= 1 { return "" }',
        "    var buf = [CChar](repeating: 0, count: cap)",
        "    let code = x.withCString { xP in",
    ]
    if two:
        lines += [
            "        y.withCString { yP in",
            "            buf.withUnsafeMutableBufferPointer { outP in",
            f"                {func.c_name}(",
            "                    xP, yP, outP.baseAddress!, cap, neededP, detailP)",
            "            }",
            "        }",
        ]
    else:
        lines += [
            "        buf.withUnsafeMutableBufferPointer { outP in",
            f"            {func.c_name}(xP, outP.baseAddress!, cap, neededP, detailP)",
            "        }",
        ]
    lines += [
        "    }",
        "    try AlgebraError.throwIfNeeded(code, detailP.pointee)",
        "    let bytes = buf.prefix { $0 != 0 }.map { UInt8(bitPattern: $0) }",
        "    return String(decoding: bytes, as: UTF8.self)",
        "}",
        "",
    ]
    return lines, Api(name, inputs, "String", func.c_name), None


def emit_uncertain_product(func: Func) -> tuple[list[str], Api, None]:
    """Emit mul or a quotient that carries a covariance."""
    name = swift_ident(stem_of(func.c_name))
    lines = [
        doc_line(func),
        f"public func {name}(",
        "    _ sig: [Int8], _ a: [Double], _ covA: [Double],",
        "    _ b: [Double], _ covB: [Double]",
        ") throws -> UncertainResult {",
        "    let dim = 1 << sig.count",
        "    let square = dim * dim",
        '    if a.count != dim { throw AlgebraError.invalid("a", 1, "the length must match") }',
        '    if b.count != dim { throw AlgebraError.invalid("b", 3, "the length must match") }',
        "    if covA.count != square {",
        '        throw AlgebraError.invalid("covA", 2, "the length must match")',
        "    }",
        "    if covB.count != square {",
        '        throw AlgebraError.invalid("covB", 4, "the length must match")',
        "    }",
        "    let holdSig = sig.isEmpty ? [Int8(0)] : sig",
        "    var out = [Double](repeating: 0, count: max(dim, 1))",
        "    var cov = [Double](repeating: 0, count: max(square, 1))",
        *detail_block(),
        "    let code = holdSig.withUnsafeBufferPointer { sigP in",
        "        a.withUnsafeBufferPointer { aP in",
        "            covA.withUnsafeBufferPointer { caP in",
        "                b.withUnsafeBufferPointer { bP in",
        "                    covB.withUnsafeBufferPointer { cbP in",
        "                        out.withUnsafeMutableBufferPointer { outP in",
        "                            cov.withUnsafeMutableBufferPointer { covP in",
        f"                                {func.c_name}(",
        "                                    sigP.baseAddress!, sig.count,",
        "                                    aP.baseAddress!, caP.baseAddress!,",
        "                                    bP.baseAddress!, cbP.baseAddress!,",
        "                                    outP.baseAddress!, covP.baseAddress!, detailP)",
        "                            }",
        "                        }",
        "                    }",
        "                }",
        "            }",
        "        }",
        "    }",
        "    try AlgebraError.throwIfNeeded(code, detailP.pointee)",
        "    return UncertainResult(",
        "        value: Array(out.prefix(dim)), covariance: Array(cov.prefix(square)))",
        "}",
        "",
    ]
    api = Api(
        name,
        [
            ("sig", "[Int8]"),
            ("a", "[Double]"),
            ("covA", "[Double]"),
            ("b", "[Double]"),
            ("covB", "[Double]"),
        ],
        "UncertainResult",
        func.c_name,
    )
    return lines, api, None


def emit_evaluate_u(func: Func) -> tuple[list[str], Api, None]:
    """Emit an uncertain postfix evaluation."""
    lines = [
        doc_line(func),
        "public func evaluateU(",
        "    _ sig: [Int8], _ steps: [Int32], _ inputs: [Double],",
        "    _ covs: [Double], _ inputCount: Int",
        ") throws -> UncertainResult {",
        "    let dim = 1 << sig.count",
        "    let square = dim * dim",
        "    let holdSig = sig.isEmpty ? [Int8(0)] : sig",
        "    let holdSteps = steps.isEmpty ? [Int32(0)] : steps",
        "    let holdIn = inputs.isEmpty ? [0.0] : inputs",
        "    let holdCov = covs.isEmpty ? [0.0] : covs",
        "    var out = [Double](repeating: 0, count: max(dim, 1))",
        "    var cov = [Double](repeating: 0, count: max(square, 1))",
        *detail_block(),
        "    let code = holdSig.withUnsafeBufferPointer { sigP in",
        "        holdSteps.withUnsafeBufferPointer { stepP in",
        "            holdIn.withUnsafeBufferPointer { inP in",
        "                holdCov.withUnsafeBufferPointer { covInP in",
        "                    out.withUnsafeMutableBufferPointer { outP in",
        "                        cov.withUnsafeMutableBufferPointer { covP in",
        "                            rm_algebras_evaluate_u(",
        "                                sigP.baseAddress!, sig.count,",
        "                                stepP.baseAddress!, steps.count,",
        "                                inP.baseAddress!, covInP.baseAddress!, inputCount,",
        "                                outP.baseAddress!, covP.baseAddress!, detailP)",
        "                        }",
        "                    }",
        "                }",
        "            }",
        "        }",
        "    }",
        "    try AlgebraError.throwIfNeeded(code, detailP.pointee)",
        "    return UncertainResult(",
        "        value: Array(out.prefix(dim)), covariance: Array(cov.prefix(square)))",
        "}",
        "",
    ]
    api = Api(
        "evaluateU",
        [
            ("sig", "[Int8]"),
            ("steps", "[Int32]"),
            ("inputs", "[Double]"),
            ("covs", "[Double]"),
            ("inputCount", "Int"),
        ],
        "UncertainResult",
        func.c_name,
    )
    return lines, api, None


def emit_mean(func: Func) -> tuple[list[str], Api, None]:
    """Emit the mean rotation. quaternions holds 4 values per weight."""
    lines = [
        doc_line(func),
        signature(
            "meanRotation",
            [("quaternions", "[Double]"), ("weights", "[Double]")],
            "[Double]",
            throws=True,
        )
        + " {",
        "    let count = weights.count",
        "    if quaternions.count != count * 4 {",
        (
            '        throw AlgebraError.invalid("quaternions", 0, '
            '"the length must be 4 times the weights")'
        ),
        "    }",
        "    let holdQ = quaternions.isEmpty ? [0.0] : quaternions",
        "    let holdW = weights.isEmpty ? [0.0] : weights",
        "    var out = [Double](repeating: 0, count: 4)",
        *detail_block(),
        "    let code = holdQ.withUnsafeBufferPointer { qP in",
        "        holdW.withUnsafeBufferPointer { wP in",
        "            out.withUnsafeMutableBufferPointer { outP in",
        "                rm_algebras_mean_rotation(",
        "                    qP.baseAddress!, wP.baseAddress!, count,",
        "                    outP.baseAddress!, detailP)",
        "            }",
        "        }",
        "    }",
        "    try AlgebraError.throwIfNeeded(code, detailP.pointee)",
        "    return out",
        "}",
        "",
    ]
    api = Api(
        "meanRotation",
        [("quaternions", "[Double]"), ("weights", "[Double]")],
        "[Double]",
        func.c_name,
    )
    return lines, api, None


def emit_special_lists(func: Func) -> tuple[list[str], Api, None] | None:
    """Emit a zero-divisor list, or None for another name."""
    name = func.c_name
    if name == "rm_algebras_two_term_zero_divisors":
        return emit_pairs(func)
    if name == "rm_algebras_two_term_zero_divisor_planes":
        return emit_planes(func)
    if name == "rm_algebras_two_term_zero_divisor_count":
        return emit_plane_count(func)
    return None


def emit_special_each(func: Func) -> tuple[list[str], Api, None] | None:
    """Emit an annihilator or an enumeration, or None for another name."""
    name = func.c_name
    if name == "rm_algebras_annihilator_in":
        return emit_annihilator(func, floats=False)
    if name == "rm_algebras_annihilator_float_in":
        return emit_annihilator(func, floats=True)
    if name == "rm_algebras_hurwitz_for_each":
        return emit_each(func, hurwitz=True)
    if name == "rm_algebras_octonion_for_each":
        return emit_each(func, hurwitz=False)
    return None


def emit_special_bracket(func: Func) -> tuple[list[str], Api, None] | None:
    """Emit a bracketing, or None for another name."""
    name = func.c_name
    if name in {
        "rm_algebras_left_bracketing",
        "rm_algebras_right_bracketing",
        "rm_algebras_balanced_bracketing",
    }:
        return emit_bracketing(func)
    if name == "rm_algebras_next_bracketing":
        return emit_next(func)
    return None


def emit_special_ratio(func: Func) -> tuple[list[str], Api, None] | None:
    """Emit a big fraction or an uncertain product, or None for another name."""
    name = func.c_name
    if name in {"rm_algebras_big_ratio_normalize", "rm_algebras_big_ratio_quotient"}:
        return emit_big_ratio(func)
    if name in {"rm_algebras_mul_u", "rm_algebras_div_left_u", "rm_algebras_div_right_u"}:
        return emit_uncertain_product(func)
    if name == "rm_algebras_evaluate_u":
        return emit_evaluate_u(func)
    return None


def emit_special_mean(func: Func) -> tuple[list[str], Api, None] | None:
    """Emit the mean rotation, or None for another name."""
    if func.c_name == "rm_algebras_mean_rotation":
        return emit_mean(func)
    return None


def emit_special(func: Func) -> tuple[list[str], Api, tuple[str, list[str]] | None]:
    """Emit one function whose buffers the default path cannot size."""
    emitters = (
        emit_special_lists,
        emit_special_each,
        emit_special_bracket,
        emit_special_ratio,
        emit_special_mean,
    )
    for emitter in emitters:
        made = emitter(func)
        if made is not None:
            return made
    fail(f"the special function has no emitter: {func.c_name}")
    return [], Api("", [], "", func.c_name), None


def as_float_type(kind: str) -> str:
    """Return the Float form of a parameter type."""
    if kind == "Double":
        return "Float"
    if kind == "[Double]":
        return "[Float]"
    return kind


def as_float_arg(ident: str, kind: str) -> str:
    """Return one argument of the Double call."""
    if kind == "Double":
        return f"Double({ident})"
    if kind == "[Double]":
        return f"{ident}.map {{ Double($0) }}"
    return ident


SQUARE_LIMIT = "Float.greatestFiniteMagnitude.squareRoot()"


def float_square_lines(api: Api) -> list[str]:
    """Reject a finite Float whose square does not fit in Float.

    These two calls square coefficients. A Float overload that widens to
    Double would hide an overflow that cancels, so the guard runs first.
    """
    if api.swift not in {"norm", "splitQuaternionKind"}:
        return []
    lines: list[str] = []
    for ident, kind in api.params:
        if kind == "[Double]":
            test = f"$0.isFinite && $0.magnitude > {SQUARE_LIMIT}"
            lines.append(f"    if {ident}.contains(where: {{ {test} }}) {{")
            lines.append("        throw AlgebraError.notFinite()")
            lines.append("    }")
        elif kind == "Double":
            test = f"{ident}.isFinite && {ident}.magnitude > {SQUARE_LIMIT}"
            lines.append(f"    if {test} {{")
            lines.append("        throw AlgebraError.notFinite()")
            lines.append("    }")
    return lines


def float_result(result: str) -> tuple[str, str]:
    """Return the Float result type and its return line."""
    if result == "[Double]":
        return "[Float]", "return try floatValues(wide)"
    if result == "Double":
        return "Float", "return try floatValue(wide)"
    return result, "return wide"


def promote_one(api: Api, taken: set[tuple[str, tuple[str, ...]]]) -> tuple[list[str], Api] | None:
    """Return a Float overload that calls the Double function."""
    if api.c_name.endswith("_f32"):
        return None
    kinds = [kind for _ident, kind in api.params]
    if "Double" not in kinds and "[Double]" not in kinds:
        return None
    new_params = [(ident, as_float_type(kind)) for ident, kind in api.params]
    key = (api.swift, tuple(kind for _ident, kind in new_params))
    if key in taken:
        return None
    taken.add(key)
    result, tail = float_result(api.result)
    args = [as_float_arg(ident, kind) for ident, kind in api.params]
    lines = [
        "/// Float form. A result that does not fit in Float has no value.",
        signature(api.swift, new_params, result, throws=True) + " {",
    ]
    lines.extend(float_square_lines(api))
    lines.extend(
        [
            f"    let wide = try {api.swift}({', '.join(args)})",
            f"    {tail}",
            "}",
            "",
        ]
    )
    return lines, Api(api.swift, new_params, result, api.c_name + " float")


def float_overloads(apis: list[Api]) -> tuple[list[str], list[Api]]:
    """Add a Float overload for each Double function that does not already have one."""
    taken = {(api.swift, tuple(kind for _ident, kind in api.params)) for api in apis}
    lines: list[str] = []
    made: list[Api] = []
    for api in apis:
        item = promote_one(api, taken)
        if item is None:
            continue
        extra, new_api = item
        lines.extend(extra)
        made.append(new_api)
    return lines, made


def build_functions(funcs: list[Func]) -> str:
    """Return Functions.swift."""
    bodies: list[str] = []
    structs: list[str] = []
    apis: list[Api] = []
    seen: set[str] = set()
    for func in funcs:
        require_sizes(func)
        if func.c_name in {
            "rm_algebras_version",
            "rm_algebras_error_kind",
            "rm_algebras_error_kind_name",
        }:
            lines, api = emit_version_group(func)
            struct = None
        elif func.c_name in SPECIALS:
            lines, api, struct = emit_special(func)
        else:
            lines, api, struct = emit_default(func)
        bodies.extend(lines)
        if api is not None:
            apis.append(api)
        if struct is not None and struct[0] not in seen:
            seen.add(struct[0])
            structs.extend(struct[1])
    extra, _more = float_overloads(apis)
    bodies.extend(extra)
    text = "\n".join([*banner(), *structs, *bodies]) + "\n"
    missing = [item.c_name for item in funcs if f"{item.c_name}(" not in text]
    if missing:
        fail("a wrapper does not call " + ", ".join(missing[:8]))
    return text


def root_names(lib: str) -> list[str]:
    """Return the lowercase function names that the crate root re-exports."""
    names: list[str] = []
    for body in re.findall(r"^pub use [\w:]+::(\{[^}]*\}|\w+);", lib, re.MULTILINE | re.DOTALL):
        names.extend(item for item in re.findall(r"\w+", body) if item[0].islower())
    return names


def plain_map(text: str, names: list[str]) -> dict[str, str]:
    """Return the In plain words paragraph of each root function."""
    parts = re.split(r"^(#{1,6}) +(.+)$", text, flags=re.MULTILINE)
    sections: dict[str, str] = {}
    for index in range(1, len(parts) - 2, 3):
        words = re.findall(r"\w+", parts[index + 1])
        if words:
            sections[words[0].replace("_", "").lower()] = parts[index + 2]
    found: dict[str, str] = {}
    for name in names:
        key = name.replace("_", "").lower()
        match = PLAIN.search(sections.get(key, ""))
        if match is not None:
            found[name] = match.group(0).strip()
    return found


def table_rows(funcs: list[Func]) -> list[str]:
    """Return one markdown row for each function family."""
    groups: dict[str, list[Func]] = {}
    order: list[str] = []
    for func in funcs:
        key = family_of(func.c_name)
        if key not in groups:
            order.append(key)
            groups[key] = []
        groups[key].append(func)
    rows = [
        "| Function | Inputs | Result |",
        "| --- | --- | --- |",
    ]
    for key in order:
        members = groups[key]
        base = members[0]
        for item in members:
            stem = item.c_name.removeprefix("rm_algebras_")
            if stem.endswith(("_f32", "_u", "_float_in")):
                continue
            base = item
            break
        label = rust_name(base.c_name).replace("|", "/")
        inputs = ", ".join(
            swift_ident(param.name)
            for param in base.params
            if is_public_input(param)
        )
        if not inputs:
            inputs = "none"
        unit = unit_text(base.comment).replace("|", "/")
        forms = ""
        stems = [item.c_name for item in members]
        if any(name.endswith(("_f32", "_float_in")) for name in stems):
            forms += " The float form uses this line."
        if any(name.endswith("_u") for name in stems):
            forms += " The uncertain form uses this line."
        if "bulk" in label or "batch" in label:
            forms += " This is a bulk or batch call."
        rows.append(
            f"| `{label}` | {inputs} ({unit}) | result ({unit}).{forms} |"
        )
    return rows


def page_text(funcs: list[Func], existing: str, lib: str, functions_md: str) -> str:
    """Return the Swift page. Keep the title, the Languages line and the footer."""
    title = existing.splitlines()[0] if existing else "# algebras"
    languages = ""
    for line in existing.splitlines():
        if line.startswith("**Languages:**"):
            languages = line
            break
    if not languages:
        fail("the Swift page has no Languages line")
    mark = existing.rfind("\n---\n")
    if mark < 0:
        fail("the Swift page has no footer")
    footer = existing[mark + 1 :]
    if not footer.endswith("\n"):
        footer += "\n"
    names = root_names(lib)
    paragraphs = plain_map(functions_md, names)
    sections: list[str] = []
    for name in names:
        para = paragraphs.get(name)
        if para is None:
            sections.append(f"Not in this language: {name}")
            sections.append("")
            continue
        sections.append(f"### {name}")
        sections.append("")
        sections.append(para)
        sections.append("")
    body = "\n".join(
        [
            title,
            "",
            languages,
            "",
            "This package calls the C library of algebras from Swift 6 on Linux.",
            "It multiplies quaternions, octonions, sedenions and the other algebras",
            "of the library, and it reads an error when a call cannot return a value.",
            "The parts for iPhone and Mac are not in this release.",
            "",
            "## Install",
            "",
            "Build the C library, then add a path dependency on the `swift` folder.",
            "",
            "```text",
            "cargo build --release --offline --locked -p ricemath-algebras-capi",
            "```",
            "",
            "In `Package.swift`, depend on the `swift` folder of this repository:",
            "",
            "```swift",
            '.package(path: "../swift")',
            "```",
            "",
            "Link the shared library when you build a program.",
            "Pass `-Xlinker -L` and `-Xlinker -rpath` with the folder",
            "that holds `libricemath_algebras_capi.so`.",
            "",
            "## Example",
            "",
            "This program multiplies two complex numbers and then inverts zero.",
            "",
            "```swift",
            "import RiceMathAlgebras",
            "",
            "let product = try mul([-1], [1.0, 2.0], [3.0, 4.0])",
            'print("(1 + 2i)(3 + 4i) = \\(product)")',
            "do {",
            "    _ = try inverse([-1], [0.0, 0.0])",
            "} catch let error as AlgebraError {",
            '    print("kind: \\(error.kind)")',
            '    print("message: \\(error.message)")',
            "}",
            "```",
            "",
            "```text",
            "(1 + 2i)(3 + 4i) = [-5.0, 10.0]",
            "kind: noValue",
            "message: noValue: the element is 0",
            "```",
            "",
            "## How to read an error",
            "",
            "A failed call throws `AlgebraError`.",
            "Read `kind` first. The names are `invalidInput`, `noValue`,",
            "`nullPointer`, `panic` and `unknown`.",
            "Then read `field` and `reason`.",
            "`position` is the input index, or -1 when the code has no index.",
            "Some errors also set `expected`, `found`, `index`,",
            "`expectedValue` and `foundValue`.",
            "`message` joins the kind and the reason.",
            "",
            "## How to read a standard deviation",
            "",
            "Calls such as `mulU` return `UncertainResult`.",
            "`value` is the result.",
            "`covariance` is the covariance matrix, row by row.",
            "`standardDeviations` is the square root of each diagonal entry.",
            "Read `note` with the deviations:",
            "",
            "> The standard deviation is one sigma. It is not a sure bound.",
            "> The first derivative leaves out a small second-order term.",
            "",
            "## Functions",
            "",
            START,
            *table_rows(funcs),
            END,
            "",
            *sections,
            "## Release notes",
            "",
            "This release adds the Swift package for Linux.",
            "It calls the C library. It has no iPhone or Mac parts.",
            "",
            footer.rstrip("\n"),
        ]
    )
    return body + "\n"


def render(root: pathlib.Path) -> dict[pathlib.Path, str]:
    """Build the three generated texts."""
    funcs = read_headers(root)
    page = page_text(
        funcs,
        (root / PAGE).read_text(),
        (root / "src/lib.rs").read_text(),
        (root / "docs/pages/functions.md").read_text(),
    )
    return {
        SUPPORT: "\n".join(support_lines()) + "\n",
        FUNCTIONS: build_functions(funcs),
        PAGE: page,
    }


def main() -> None:
    """Write the Swift sources, or fail when --check finds a difference."""
    check = "--check" in sys.argv[1:]
    files = render(ROOT)
    if check:
        stale = [
            str(path)
            for path, text in files.items()
            if not (ROOT / path).is_file() or (ROOT / path).read_text() != text
        ]
        if stale:
            message = "gen_swift: difference in " + ", ".join(stale)
            print(message)
            sys.exit(1)
        count = files[FUNCTIONS].count("\npublic func ")
        print(f"gen_swift: {count} functions, up to date")
        return
    for path, text in files.items():
        dest = ROOT / path
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(text)
    count = files[FUNCTIONS].count("\npublic func ")
    print(f"gen_swift: wrote {count} functions")


if __name__ == "__main__":
    main()
