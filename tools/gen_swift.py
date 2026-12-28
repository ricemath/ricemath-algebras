#!/usr/bin/env python3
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
FUNC_LINE = re.compile(r"^(?:int32_t|const char \*)\s+(rm_algebras_\w+)\s*\((.*)\)\s*;\s*$")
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
        stem = stem[3:]
    elif stem.startswith("division_"):
        stem = stem[9:]
    if stem.endswith("_f32"):
        stem = stem[:-4]
    return stem


def rust_name(c_name: str) -> str:
    """Return the Rust-style name used by the function page."""
    return stem_of(c_name)


def family_of(c_name: str) -> str:
    """Group a float or uncertain form with its base function."""
    stem = c_name.removeprefix("rm_algebras_")
    if stem.endswith("_f32"):
        stem = stem[:-4]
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
        return Param(match.group(1), "int8_t", False, True, paired, True)
    const = part.startswith("const ")
    body = part[6:].strip() if const else part
    if body.startswith("RmAlgebrasElementCallback"):
        return Param("callback", "callback", True, True, False, False, hidden=True)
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
    return Param(name, c_type, const, pointer, paired, False, hidden)


def absorb(parts: list[str]) -> list[Param]:
    """Pair each pointer with its length and drop the detail pointer."""
    params: list[Param] = []
    index = 0
    while index < len(parts):
        part = parts[index]
        if part.startswith("RmAlgebrasErrorDetail") or part.startswith("void *"):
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
                if line == "" or line.startswith("#") or line.startswith("typedef"):
                    sticky = ""
                elif line.startswith("extern") or line in {"{", "}"}:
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


def result_type(func: Func, outputs: list[Param]) -> str:
    """Return the Swift result type of a default function."""
    names = {param.name for param in outputs}
    if names <= {"sign", "index", "out_sign", "out_index"} and len(outputs) == 2:
        return "BasisProduct"
    if names == {"quotient", "remainder"}:
        return "DivRem"
    if names <= {"out", "cov_out"} and "cov_out" in names:
        return "UncertainResult"
    if len(outputs) == 1:
        param = outputs[0]
        if param.array6:
            return "[[Int8]]"
        if param.pointer and (param.paired or (func.c_name, param.name) in FIXED):
            if func.c_name in BOOL_NAMES and param.c_type == "int32_t":
                return "Bool"
            return array_type(param.c_type)
        if func.c_name in BOOL_NAMES and param.c_type == "int32_t":
            return "Bool"
        return swift_scalar(param.c_type)
    return swift_ident(stem_of(func.c_name)) + "Result"


def input_params(func: Func) -> list[tuple[str, str]]:
    """Return the public Swift parameters of a default function."""
    items: list[tuple[str, str]] = []
    for param in func.params:
        if param.hidden or not param.const:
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

    /// Build an invalid-input error.
    static func invalid(_ field: String, _ position: Int, _ reason: String) -> AlgebraError {
        AlgebraError(
            kind: .invalidInput, position: position, field: field, reason: reason,
            expected: nil, found: nil, index: nil, expectedValue: nil, foundValue: nil)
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
        self.standardDeviations = standardDeviations(covariance, valueCount: value.count)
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
            "    guard let text = rm_algebras_version() else { return \"\" }",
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
        "    guard let text = rm_algebras_error_kind_name(code) else { return \"unknown\" }",
        "    return String(cString: text)",
        "}",
        "",
    ]
    return lines, Api("errorKindName", [("code", "Int32")], "String", func.c_name)


def buffer_zero(c_type: str) -> str:
    """Return a Swift dummy element for an empty buffer."""
    if c_type == "RmAlgebrasRatio":
        return "RmAlgebrasRatio()"
    if c_type == "RmAlgebrasInterval":
        return "RmAlgebrasInterval()"
    return "0"


def emit_default(func: Func) -> tuple[list[str], Api, tuple[str, list[str]] | None]:
    """Emit one ordinary wrapper."""
    outputs = [param for param in func.params if param.pointer and not param.const and not param.hidden]
    inputs = input_params(func)
    name = swift_ident(stem_of(func.c_name))
    result = result_type(func, outputs)
    lines = [doc_line(func), signature(name, inputs, result, throws=True) + " {"]
    position = 0
    for param in func.params:
        if not param.const or param.hidden:
            continue
        fixed = FIXED.get((func.c_name, param.name))
        if fixed is not None and param.pointer:
            ident = swift_ident(param.name)
            reason = f"the length must be {fixed}"
            lines.append(f"    if {ident}.count != {fixed} {{")
            lines.append(f'        throw AlgebraError.invalid("{ident}", {position}, "{reason}")')
            lines.append("    }")
        position += 1
    binds: list[str] = []
    args: list[str] = []
    index = 0
    produced: list[tuple[str, str]] = []
    for param in func.params:
        if param.hidden and param.name == "work":
            kind = swift_scalar(param.c_type)
            if "large" in func.c_name:
                lines.append("    let workCount = try largeWorkLen(a.count)")
            else:
                lines.append("    let workCount = try zeroDivisorWorkLen(sig.count)")
            lines.append(f"    var work = [{kind}](repeating: 0, count: max(workCount, 1))")
            binds.append(f"work.withUnsafeMutableBufferPointer {{ p{index} in")
            args.append(f"p{index}.baseAddress")
            args.append("workCount")
            index += 1
            continue
        if param.hidden:
            continue
        ident = swift_ident(param.name)
        fixed = FIXED.get((func.c_name, param.name))
        if param.pointer and param.const:
            holder = f"hold{index}"
            if param.c_type == "RmAlgebrasRatio":
                lines.append(
                    f"    var {holder} = [RmAlgebrasRatio]("
                    f"repeating: RmAlgebrasRatio(), count: max({ident}.count, 1))"
                )
                lines.append(f"    fillRatios({ident}, &{holder})")
            elif param.c_type == "RmAlgebrasInterval":
                lines.append(f"    var {holder} = fillIntervals({ident})")
            elif param.c_type == "char":
                binds.append(f"{ident}.withCString {{ p{index} in")
                args.append(f"p{index}")
                index += 1
                continue
            else:
                lines.append(f"    var {holder} = {ident}")
                lines.append(f"    if {holder}.isEmpty {{ {holder} = [{buffer_zero(param.c_type)}] }}")
            binds.append(f"{holder}.withUnsafeBufferPointer {{ p{index} in")
            args.append(f"p{index}.baseAddress")
            if param.paired:
                args.append(f"{ident}.count")
            index += 1
            continue
        if not param.pointer:
            args.append(ident)
            continue
        count_expr = str(fixed) if fixed is not None else out_count_expr(func, param)
        if fixed is None and not param.paired:
            kind = swift_scalar(param.c_type)
            local = f"{ident}P"
            lines.append(f"    let {local} = UnsafeMutablePointer<{kind}>.allocate(capacity: 1)")
            lines.append(f"    {local}.initialize(to: 0)")
            lines.append(f"    defer {{ {local}.deinitialize(count: 1); {local}.deallocate() }}")
            args.append(local)
            produced.append((param.name, f"{local}.pointee"))
            continue
        holder = f"out{index}"
        if param.c_type == "RmAlgebrasRatio":
            lines.append(
                f"    var {holder} = [RmAlgebrasRatio]("
                f"repeating: RmAlgebrasRatio(), count: max({count_expr}, 1))"
            )
        elif param.c_type == "RmAlgebrasInterval":
            lines.append(
                f"    var {holder} = [RmAlgebrasInterval]("
                f"repeating: RmAlgebrasInterval(), count: max({count_expr}, 1))"
            )
        else:
            kind = swift_scalar(param.c_type)
            lines.append(
                f"    var {holder} = [{kind}](repeating: 0, count: max({count_expr}, 1))"
            )
        binds.append(f"{holder}.withUnsafeMutableBufferPointer {{ p{index} in")
        args.append(f"p{index}.baseAddress")
        if param.paired:
            args.append(count_expr)
        if param.c_type == "RmAlgebrasRatio":
            produced.append((param.name, f"takeRatios({holder}, {count_expr})"))
        elif param.c_type == "RmAlgebrasInterval":
            produced.append((param.name, f"takeIntervals({holder}, {count_expr})"))
        elif fixed is None:
            produced.append((param.name, f"Array({holder}.prefix({count_expr}))"))
        else:
            produced.append((param.name, holder))
        index += 1
    lines.extend(alloc_detail())
    args.append("detailP")
    call = f"{func.c_name}({', '.join(args)})"
    lines.extend(nest_call(binds, call))
    lines.append("    try AlgebraError.throwIfNeeded(code, detailP.pointee)")
    lines.extend(return_lines(result, produced))
    lines.append("}")
    lines.append("")
    struct: tuple[str, list[str]] | None = None
    if result.endswith("Result") and result not in {"UncertainResult"}:
        fields = [(swift_ident(key), value_type(expr)) for key, expr in produced]
        struct = (result, struct_lines(result, fields))
    api = Api(name, inputs, result, func.c_name)
    return lines, api, struct


def value_type(expr: str) -> str:
    """Guess a Swift type from a result expression. Used only for struct fields."""
    if expr.startswith("takeRatios"):
        return "[Ratio]"
    if expr.startswith("takeIntervals"):
        return "[Interval]"
    if expr.startswith("Array") or expr.startswith("out"):
        return "[Double]"
    if expr.endswith(".pointee"):
        return "Double"
    return "Double"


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


def return_lines(result: str, produced: list[tuple[str, str]]) -> list[str]:
    """Return the lines that build the Swift result."""
    values = {name: expr for name, expr in produced}
    if result == "BasisProduct":
        sign = values.get("out_sign", values.get("sign", "0"))
        index = values.get("out_index", values.get("index", "0"))
        return [f"    return BasisProduct(sign: {sign}, index: Int({index}))"]
    if result == "DivRem":
        return [
            "    return DivRem(quotient: "
            + values.get("quotient", "[]")
            + ", remainder: "
            + values.get("remainder", "[]")
            + ")"
        ]
    if result == "UncertainResult":
        return [
            "    return UncertainResult(value: "
            + values.get("out", "[]")
            + ", covariance: "
            + values.get("cov_out", "[]")
            + ")"
        ]
    if result == "Bool":
        expr = produced[0][1]
        return [f"    return {expr} != 0"]
    if result.endswith("Result"):
        args = ", ".join(f"{swift_ident(name)}: {expr}" for name, expr in produced)
        return [f"    return {result}({args})"]
    if not produced:
        return []
    expr = produced[0][1]
    if result == "Int" and expr.endswith(".pointee"):
        return [f"    return Int({expr})"]
    if result.startswith("["):
        return [f"    return {expr}"]
    return [f"    return {expr}"]
