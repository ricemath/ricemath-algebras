"""Generate JavaScript number-form metadata and declarations from the shared index."""

import ast
import csv
import json
import re
import runpy
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
C = runpy.run_path(str(ROOT / "tools/gen_c_number_forms.py"))
GROUPS = {
    "TABLE": "Functions",
    "OCTONION_TABLE": "OctonionFunctions",
    "DIVISION_TABLE": "DivisionFunctions",
    "BRACKET_TABLE": "BracketFunctions",
    "LARGE_TABLE": "LargeFunctions",
}


def binding(
    member: str, args: str, name: str, dts: str, decls: dict
) -> tuple[list[int], list[str], str] | None:
    """Return real input positions, declarations and result for a present binding."""
    params = decls.get("rm_algebras_" + name, [])
    real_names = {p[0] for p in params if p[1] == "double" and (not p[2] or p[3])}
    spec = [a.split(":") for a in args.split(",")] if args else []
    indices = [i for i, (n, _) in enumerate(spec) if n in real_names]
    if name.startswith("division_moufang_"):
        indices = list(range(1, 4))
    signature = re.search(r"^  " + member + r"\((.*?)\): (.*?);$", dts, re.MULTILINE)
    if not signature or not any(p[1] == "double" for p in params):
        return None
    declarations = signature[1].split(", ") if signature[1] else []
    if len(declarations) != len(spec):
        return None
    return indices, declarations, signature[2]


def methods_for(row: dict[str, str], member: str, info: tuple) -> tuple[list, list]:
    """Emit forms whose columns are present, retaining the original output shape."""
    indices, declarations, result = info
    methods, forms = [], []
    for column, suffix in (("f32", "F32"), ("ratio", "Ratio")):
        if row[column] == "-":
            continue
        if column == "ratio" and row[column] != "rounded":
            sys.exit("exact ratio output needs a new wire adapter: " + row["function"])
        typed = declarations.copy()
        if column == "ratio":
            for i in indices:
                var, typ = typed[i].split(": ")
                typed[i] = var + ": " + ("RatioInput" if typ == "number" else "RatioInputs")
        methods.append(f"  {member}{suffix}({', '.join(typed)}): {result};")
        forms.append(suffix)
    return methods, forms


def group(table: str, js: str, dts: str, rows: list, decls: dict) -> tuple[dict, str, set]:
    """Generate metadata and methods for one wire group."""
    match = re.search(r"const " + table + r" = \[(.*?)\n\];", js, re.DOTALL)
    if match is None:
        sys.exit("missing JavaScript wire table: " + table)
    block = match[1]
    metadata, methods, covered = {}, [], set()
    for member, name, args, _ in re.findall(r"\['(\w+)', '(\w+)', '([^']*)', '(\w+)'\]", block):
        row = next(
            (r for r in rows if name in (r["module"] + "_" + r["function"], r["function"])),
            None,
        )
        if row is None:
            continue
        info = binding(member, args, name, dts, decls)
        if info is None:
            continue
        declarations, forms = methods_for(row, member, info)
        methods.extend(declarations)
        covered.update(
            (row["module"], row["function"], "f32" if f == "F32" else "ratio") for f in forms
        )
        if forms:
            metadata[table + ":" + member] = [info[0], forms]
    code = f"export interface Number{GROUPS[table]} {{\n" + "\n".join(methods) + "\n}"
    return metadata, code, covered


def exception(row: dict[str, str]) -> str:
    """Explain the layout of functions outside the numeric wire tables."""
    if row["module"] == "interval":
        return "Interval endpoints and guaranteed bounds need interval-specific conversion."
    if "exact" in row["module"] or "exact" in row["function"]:
        return "The exact coefficient wire uses numerator and denominator lists, not real inputs."
    return "This function has no member in the present JavaScript wire tables."


def indexed_examples() -> dict[str, list]:
    """Read input examples from the shared index without making reference values."""
    parser = runpy.run_path(str(ROOT / "tools/gen_number_forms.py"))
    signatures = {
        "REAL": [],
        "COMPLEX": [-1],
        "QUATERNION": [-1, -1],
        "OCTONION": [-1, -1, -1],
        "SEDENION": [-1, -1, -1, -1],
        "SPLIT_COMPLEX": [1],
        "DUAL": [0],
        "SPLIT_QUATERNION": [-1, 1],
    }
    examples = {}
    rows = csv.DictReader((ROOT / "docs/number-forms.tsv").open(), delimiter="\t")
    for row in rows:
        if not row["example"]:
            continue
        try:
            values = [
                example_arg(a, parser, signatures)
                for a in parser["split_top"](row["example"])
                if not a.startswith("&mut ")
            ]
        except (ValueError, SyntaxError, KeyError):
            continue
        examples[row["module"] + "::" + row["function"]] = values
    return examples


def example_arg(arg: str, parser: dict, signatures: dict) -> object:
    """Translate one numeric Rust example argument into a JavaScript input."""
    if arg.startswith("&Signature::"):
        return signatures[arg.removeprefix("&Signature::")]
    if arg.startswith("Side::"):
        return int(arg.endswith("Right"))
    clean = re.sub(r"_(?:f64|f32|i64|i32)", "", arg.removeprefix("&"))
    repeat = re.fullmatch(r"\[([^;]+);\s*(\d+)\]", clean)
    if repeat:
        return [float(repeat[1])] * int(repeat[2])
    if clean.startswith("["):
        return [float(v) for v in C["flatten_sample"](ast.literal_eval(clean))]
    value = parser["number"](clean)
    if value is None:
        raise ValueError(clean)
    return float(value)


def build() -> dict[Path, str]:
    """Match existing wrapper members to indexed functions and real C arguments."""
    js = (ROOT / "wasm/js/algebras.js").read_text()
    dts = (ROOT / "wasm/js/algebras.d.ts").read_text()
    decls, _ = C["declarations"]()
    rows = list(csv.DictReader((ROOT / "docs/number-forms.tsv").open(), delimiter="\t"))
    metadata, interfaces, covered = {}, [], set()
    for table in GROUPS:
        data, code, seen = group(table, js, dts, rows, decls)
        metadata.update(data)
        interfaces.append(code)
        covered.update(seen)
    notes = [
        f"| `{r['module']}::{r['function']}` | `{col}` | {exception(r)} |"
        for r in rows
        for col in ("f32", "ratio")
        if r[col] != "-" and (r["module"], r["function"], col) not in covered
    ]
    metadata_js = (
        "// @generated by tools/gen_wasm_number_forms.py; do not edit.\n"
        "/** @type {Record<string, [number[], string[]]>} */\nexport const NUMBER_FORMS = "
        + json.dumps(metadata, indent=2)
        + ";\n"
    )
    imports = sorted(
        set(re.findall(r"\b(?:Element|Dual|Numbers|DerivationExp)\b", "\n".join(interfaces)))
    )
    types = (
        "// @generated by tools/gen_wasm_number_forms.py; do not edit.\n"
        "import type { "
        + ", ".join(imports)
        + " } from './algebras.js';\n"
        + "export type RatioInput = bigint | Readonly<{ num: bigint; den: bigint }>;\n"
        + "export type RatioInputs = ReadonlyArray<RatioInput>;\n"
        + "\n".join(interfaces)
        + "\n"
    )
    page = (
        "<!-- @generated by tools/gen_wasm_number_forms.py; do not edit. -->\n\n"
        "# JavaScript number-form exceptions\n\n"
        "Forms marked `-` in docs/number-forms.tsv are absent. "
        "The remaining signatures have these wire constraints:\n\n"
        "| Function | Form | Reason |\n| --- | --- | --- |\n" + "\n".join(notes) + "\n"
    )
    return {
        ROOT / "wasm/js/number-forms.js": metadata_js,
        ROOT / "wasm/js/number-forms.d.ts": types,
        ROOT / "docs/number-forms-wasm.md": page,
        ROOT / "wasm/tests/number-examples.mjs": (
            "// @generated by tools/gen_wasm_number_forms.py; do not edit.\n"
            "export const EXAMPLES = " + json.dumps(indexed_examples(), indent=2) + ";\n"
        ),
    }


def main() -> None:
    """Write generated files or check for drift."""
    for path, text in build().items():
        if "--write" in sys.argv:
            path.write_text(text)
        elif not path.exists() or path.read_text() != text:
            sys.exit(f"stale generated file: {path.relative_to(ROOT)}")
    print("wasm number forms: generated files agree")


if __name__ == "__main__":
    main()
