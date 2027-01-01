"""Write the Kotlin wrapper files, the list of C functions with no wrapper and the page table.

The wrapper is a thin layer over the Java classes. The text comes from the Java source
`java/src/main/java/com/ricemath/algebras/Algebras.java`, the C headers and `java/README.md`.
Run from any folder: python3 -I tools/gen_kotlin.py
Use --check to compare the files on disk with the new text; a difference is an error.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/algebras/Algebras.java"
KT_DIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/algebras/kotlin"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
BEGIN = "<!-- functions:begin (written by tools/gen_kotlin.py) -->"
END = "<!-- functions:end -->"
HEADERS = [
    "capi/include/ricemath_algebras.h",
    "capi/include/ricemath_algebras_exact.h",
    "capi/include/ricemath_algebras_octonion.h",
]
BANNER = "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.\n"
SIMPLE = {
    "byte[]": "ByteArray",
    "short[]": "ShortArray",
    "int[]": "IntArray",
    "long[]": "LongArray",
    "float[]": "FloatArray",
    "double[]": "DoubleArray",
    "boolean": "Boolean",
    "int": "Int",
    "long": "Long",
    "float": "Float",
    "double": "Double",
    "String": "String",
    "Ratio": "Ratio",
    "java.math.BigInteger": "BigInteger",
    "java.util.Optional<Boolean>": "Boolean?",
    "BasisProduct": "BasisProduct",
    "DivRem": "DivRem",
    "ExpDerivation": "ExpDerivation",
    "EulerAngles": "EulerAngles",
}
KEYWORDS = {"in", "is", "fun", "val", "var", "object", "when", "as", "typeof"}
METHOD = re.compile(
    r"/\*\*((?:(?!\*/).)*)\*/\s*public static ([\w.<>\[\]]+) (\w+)\(([^)]*)\)\s*\{",
    re.DOTALL,
)
HEADER_FN = re.compile(r"^[A-Za-z_][\w \*]*?\b(rm_algebras_\w+)\(", re.MULTILINE)
ALIASES = {"octonion_table_product": "tableProduct"}
REASONS = {
    "error_kind": "The binding turns each status code into an ErrorKind.",
    "error_kind_name": "The binding turns each status code into an ErrorKind.",
}
DEFAULT_REASON = "The Java package has no method for this function."
TYPES_KT = """package com.ricemath.algebras.kotlin

/**
 * The result of a division with remainder.
 *
 * @property quotient the quotient: whole numbers (doubled coordinates)
 * @property remainder the remainder: whole numbers (doubled coordinates)
 */
public data class DivRem(val quotient: LongArray, val remainder: LongArray)

/**
 * The result of the exponential of a derivation.
 *
 * @property matrix the matrix of 8 by 8: 64 numbers row by row
 * @property defect how far the matrix is from an automorphism, 0 for an exact one
 */
public data class ExpDerivation(val matrix: DoubleArray, val defect: Double)

/**
 * The angles and singularity flag of an Euler rotation conversion.
 *
 * @property angles the three angles in radians, in the requested order
 * @property gimbal true at gimbal lock, where the third angle is set to zero
 */
public data class EulerAngles(val angles: DoubleArray, val gimbal: Boolean)

/**
 * The sign and the index of the product of two basis elements.
 *
 * @property sign the sign, -1 or 1 (no unit)
 * @property index the index of the basis element (no unit)
 */
public data class BasisProduct(val sign: Int, val index: Long)

/**
 * A value with its covariance matrix.
 * The standard deviation of part `i` is the square root of `covariance[i * value.size + i]`.
 *
 * @property value the value: the parts of the element
 * @property covariance the covariance matrix, row by row: value.size squared numbers
 */
public data class Uncertain(val value: DoubleArray, val covariance: DoubleArray)
"""


@dataclass
class Method:
    """A public static method of the Java class."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    doc: str


def camel(snake: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    head, *rest = snake.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in rest)


def kotlin_type(java: str) -> str:
    """Return the Kotlin type of a Java type."""
    if java in SIMPLE:
        return SIMPLE[java]
    if java.endswith("[]"):
        return f"Array<{kotlin_type(java[:-2])}>"
    message = f"unknown Java type {java}"
    raise ValueError(message)


def parse_methods(text: str) -> list[Method]:
    """Read the documented public static methods of the Java class."""
    found: list[Method] = []
    for m in METHOD.finditer(text):
        params: list[tuple[str, str]] = []
        for part in filter(None, (p.strip() for p in m.group(4).split(","))):
            kind, _, pname = part.rpartition(" ")
            params.append((kind.strip(), pname))
        found.append(Method(m.group(3), m.group(2), params, m.group(1)))
    return found


def kdoc(doc: str) -> str:
    """Turn a Javadoc comment into a KDoc comment."""
    lines = [re.sub(r"^\s*\* ?", "", ln) for ln in doc.strip().splitlines()]
    body = "\n".join(lines)
    body = re.sub(r"\{@code ([^}]*)\}", r"`\1`", body)
    body = re.sub(r"\{@link ([^}]*)\}", r"[\1]", body)
    body = re.sub(r"</?p>", "", body).replace("/*", "/ *").replace("side0", "side")
    out = [ln.rstrip() for ln in body.splitlines() if ln.strip()]
    tagged = [ln for ln in out if not ln.startswith("@") or ln.split()[0] in ("@param", "@return")]
    return "    /**\n" + "\n".join(f"     * {ln}" for ln in tagged) + "\n     */\n"


def header_names() -> list[str]:
    """Return the C function names of the three headers, in file order."""
    names: list[str] = []
    for header in HEADERS:
        names += HEADER_FN.findall((ROOT / header).read_text())
    return names


def java_name(c_name: str) -> str:
    """Return the name of the Java method that wraps a C function."""
    short = c_name.removeprefix("rm_algebras_")
    if short in ALIASES:
        return ALIASES[short]
    short = re.sub(r"^(cd_|division_)", "", short)
    return camel(re.sub(r"_f32$", "", short))


def call_text(m: Method, params: str) -> str:
    """Return the Kotlin expression of the body of a wrapper."""
    java = f"JavaAlgebras.{m.name}({params})"
    record_fields = {
        "DivRem": "it.quotient(), it.remainder()",
        "ExpDerivation": "it.matrix(), it.defect()",
        "EulerAngles": "it.angles(), it.gimbal()",
        "BasisProduct": "it.sign(), it.index()",
    }
    if m.ret in record_fields:
        return f"{java}.let {{ {m.ret}({record_fields[m.ret]}) }}"
    if m.ret == "java.util.Optional<Boolean>":
        return f"{java}.orElse(null)"
    if m.name.endswith("U") and m.ret == "double[][]":
        return f"{java}.let {{ Uncertain(it[0], it[1]) }}"
    return java


def result_type(m: Method) -> str:
    """Return the Kotlin result type of a wrapper."""
    if m.name.endswith("U") and m.ret == "double[][]":
        return "Uncertain"
    return kotlin_type(m.ret)


def wrapper(m: Method) -> str:
    """Return the Kotlin text of one wrapper function."""
    args: list[str] = []
    calls: list[str] = []
    for kind, pname in m.params:
        kname = "side" if pname == "side0" else pname
        kname = f"`{kname}`" if kname in KEYWORDS else kname
        default = ' = "left"' if pname == "side0" else ""
        args.append(f"{kname}: {kotlin_type(kind)}{default}")
        calls.append(kname)
    head = f"    @JvmStatic\n    public fun {m.name}({', '.join(args)}): {result_type(m)} =\n"
    return kdoc(m.doc) + head + f"        {call_text(m, ', '.join(calls))}\n"


def algebras_kt(methods: list[Method]) -> str:
    """Return the text of Algebras.kt."""
    body = "\n".join(wrapper(m) for m in methods)
    imports = ["import com.ricemath.algebras.Algebras as JavaAlgebras"]
    if "Ratio" in body.replace("com.ricemath", ""):
        imports.append("import com.ricemath.algebras.Ratio")
    if "BigInteger" in body:
        imports.append("import java.math.BigInteger")
    head = BANNER + "package com.ricemath.algebras.kotlin\n\n" + "\n".join(sorted(imports)) + "\n\n"
    doc = (
        "/**\n * The functions of the library. Each function calls the Java class "
        "`com.ricemath.algebras.Algebras`\n * and does no calculation of its own. "
        "A call that the library rejects throws\n"
        " * `com.ricemath.algebras.AlgebrasException`.\n */\n"
    )
    return head + doc + "public object Algebras {\n" + body + "}\n"


def types_kt() -> str:
    """Return the text of Types.kt."""
    return BANNER + TYPES_KT


def tsv_text(wrapped: set[str]) -> str:
    """Return the lines of the C functions that no wrapper calls."""
    rows = ["function\treason"]
    for c_name in header_names():
        short = c_name.removeprefix("rm_algebras_")
        if c_name + "(" in (ROOT / "capi/include/number_forms.inc").read_text():
            rows.append(f"{c_name}\tthe forms of this language come with its own task")
        elif java_name(c_name) not in wrapped:
            rows.append(f"{c_name}\t{REASONS.get(short, DEFAULT_REASON)}")
    return "\n".join(rows) + "\n"


def java_sections() -> dict[str, str]:
    """Map each function name to its section of java/README.md."""
    text = (ROOT / "java/README.md").read_text()
    functions = text.split("\n### Functions without a Java method\n", 1)[1]
    sections: dict[str, str] = {}
    for part in re.split(r"^### ", functions, flags=re.MULTILINE)[1:]:
        head, _, body = part.partition("\n")
        sections[head.strip()] = body.split("\n## ")[0].rstrip() + "\n"
    return sections


def signature(m: Method) -> str:
    """Return the Kotlin signature of a wrapper as one line."""
    args = ", ".join(f"{'side' if p == 'side0' else p}: {kotlin_type(k)}" for k, p in m.params)
    return f"{m.name}({args}): {result_type(m)}"


def section(name: str, group: list[Method], body: str) -> str:
    """Return the page section of one function."""
    lines = "\n".join(f"**Kotlin:** `{signature(m)}`\n" for m in group).rstrip() + "\n"
    body = re.sub(r"^\*\*Java:\*\* .*$", lambda _: lines.rstrip(), body, flags=re.MULTILINE)
    if name == "version":
        body = re.sub(
            r"^\*\*In plain words:\*\*.*$",
            "**In plain words:** Gives the version of the C library that the package uses.",
            body,
            flags=re.MULTILINE,
        )
    body = body.replace("`side0`", "`side`").replace("Java", "Kotlin")
    return f"### {name}\n{body}"


def short_doc(m: Method, tag: str) -> str:
    """Return the text of the first tag of a Javadoc comment, for a table cell."""
    lines = [re.sub(r"^\s*\* ?", "", ln) for ln in m.doc.strip().splitlines()]
    text = " ".join(lines)
    if tag == "@return":
        found = re.search(r"@return (.*?)(?= @\w+|$)", text)
        return found.group(1) if found else ""
    parts = re.findall(r"@param (\w+) (.*?)(?= @\w+|$)", text)
    return "; ".join(f"{'side' if n == 'side0' else n}: {t}" for n, t in parts)


def cell(text: str) -> str:
    """Return text that is safe inside a table cell."""
    return re.sub(r"\{@\w+ ([^}]*)\}", r"`\1`", text).replace("|", "/").replace("<", "&lt;")


def table_rows(groups: dict[str, list[Method]]) -> list[str]:
    """Return one table line for each function; the float form shares the line."""
    by_java: dict[str, str] = {}
    for c_name in header_names():
        if c_name + "(" in (ROOT / "capi/include/number_forms.inc").read_text():
            continue
        by_java.setdefault(java_name(c_name), c_name)
    rows = ["| Function | C function | Inputs | Result | Forms |", "|---|---|---|---|---|"]
    for name, group in groups.items():
        first = group[0]
        forms = "Double, Float" if len(group) > 1 else "Double"
        c_name = by_java.get(name, "")
        rows.append(
            f"| `{name}` | `{c_name}` | {cell(short_doc(first, '@param'))} | "
            f"{cell(short_doc(first, '@return'))} | {forms} |"
        )
    return rows


def page_block(groups: dict[str, list[Method]], tsv: str) -> str:
    """Return the text between the two marker comments of the page."""
    secs = java_sections()
    out = [BEGIN, "", *table_rows(groups), ""]
    out += ["### Functions without a Kotlin function", ""]
    out += ["These functions of the C library have no Kotlin function. Reason for each:", ""]
    for line in tsv.splitlines()[1:]:
        c_name, _, reason = line.partition("\t")
        out.append(f"- `{c_name}`: {reason}")
    out.append("")
    for name, group in groups.items():
        out += [section(name, group, secs[name]) if name in secs else f"### {name}\n", ""]
    out.append(END)
    return "\n".join(out)


def group_methods(methods: list[Method]) -> dict[str, list[Method]]:
    """Group the methods by name, sorted by name, so an overload shares its line."""
    groups: dict[str, list[Method]] = {}
    for m in methods:
        groups.setdefault(m.name, []).append(m)
    return dict(sorted(groups.items(), key=lambda kv: kv[0].lower()))


def new_page(groups: dict[str, list[Method]], tsv: str) -> str:
    """Return the page text with the new block between the markers."""
    text = PAGE.read_text()
    start = text.index(BEGIN)
    stop = text.index(END) + len(END)
    return text[:start] + page_block(groups, tsv) + text[stop:]


def outputs() -> dict[Path, str]:
    """Return the new text of each generated file."""
    methods = parse_methods(JAVA.read_text())
    tsv = tsv_text({m.name for m in methods})
    return {
        KT_DIR / "Algebras.kt": algebras_kt(methods),
        KT_DIR / "Types.kt": types_kt(),
        TSV: tsv,
        PAGE: new_page(group_methods(methods), tsv),
    }


def main() -> int:
    """Write the files, or with --check compare them."""
    files = outputs()
    if "--check" in sys.argv:
        bad = [p for p, t in files.items() if not p.exists() or p.read_text() != t]
        for path in bad:
            name = path.relative_to(ROOT)
            sys.stderr.write(f"gen_kotlin.py: {name} differs from the generated text\n")
        return 1 if bad else 0
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
