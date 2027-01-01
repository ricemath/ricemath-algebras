"""Generate the MATLAB/Octave gateway table and wrappers from the C header.

Usage: python3 -I tools/matlab/gen_mex.py [--check | --list | --list-skipped]
With no option the files under matlab/generated/ are written.
"""

import difflib
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "include" / "ricemath_algebras.h"
OUT = ROOT / "matlab" / "generated"
WRAP = OUT / "+ricemath" / "+algebras"
PREFIX = "rm_algebras_"
FIXED = {"error_kind", "error_kind_name", "version"}
WORDS = {"two": 2, "four": 4, "seven": 7}
DECL = re.compile(
    r"^/\* (.*) \*/\n(?:const )?[\w ]+?\s*\*?(rm_algebras_\w+)\((.*)\);$", re.MULTILINE
)
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"


@dataclass
class SliceFunc:
    """One C function whose arguments are slices; the gateway passes vectors."""

    name: str
    cname: str
    doc: str
    kinds: str
    out: str
    call: list[str]


SLICE_OUTS = {
    ("double *out", "size_t out_len"): "RM_OUT_ELEM",
    ("double *out",): "RM_OUT_ONE",
    ("int32_t *out",): "RM_OUT_ONE",
    ("int8_t *out_sign", "size_t *out_index"): "RM_OUT_PAIR",
    ("int8_t (*out)[6]", "size_t out_len", "size_t *out_count"): "RM_OUT_ZD",
}


@dataclass
class Func:
    """One C function that the gateway binds."""

    name: str
    cname: str
    doc: str
    args: list[tuple[str, int]] = field(default_factory=list)
    scalars: set[str] = field(default_factory=set)
    call: list[tuple[str, str]] = field(default_factory=list)
    out_type: str = ""
    out_size: int = 0


def doc_size(doc: str) -> int | None:
    """Return the fixed element size that the C comment states, or None."""
    found = re.search(r"lengths must be (\d+)", doc)
    if found:
        return int(found.group(1))
    found = re.search(r"exactly (\w+) doubles", doc)
    if found and found.group(1) in WORDS:
        return WORDS[found.group(1)]
    return None


def classify(func: Func, param: str, names: list[str]) -> str | None:
    """Add one C parameter to `func`; return the reason to skip the function, or None."""
    tokens = param.replace("*", " * ").split()
    var = tokens[-1]
    pointer = tokens[-2:-1] == ["*"]
    size = doc_size(func.doc)
    reason = None
    if "(" in param:
        reason = "caller buffer " + var
    elif var.endswith("_len") and var[:-4] in names:
        func.call.append(("len", var[:-4]))
    elif pointer and tokens[0] == "const" and tokens[1] == "double":
        reason = "slice argument " + var if size is None else None
        func.args.append((var, size or 0))
        func.call.append(("in", var))
    elif pointer and tokens[0] == "const":
        reason = "slice argument " + var
    elif pointer and var == "out":
        scalar = tokens[0] in ("int8_t", "int32_t")
        reason = "caller buffer out" if size is None and not scalar else None
        func.out_type, func.out_size = tokens[0], 1 if scalar else size or 0
        func.call.append(("out", var))
    elif tokens[0] == "double" and not pointer:
        func.args.append((var, 1))
        func.scalars.add(var)
        func.call.append(("in", var))
    else:
        reason = "unsupported argument " + var
    return reason


def parse_slice(name: str, cname: str, doc: str, plist: list[str]) -> SliceFunc | None:
    """Return the slice form of a function, or None when its arguments are not supported."""
    if len(plist) < 3 or not re.fullmatch(r"const int8_t \*(sig|gammas)", plist[0]):
        return None
    kinds, call, pos, nvec, nsca = "", ["in->sig", "in->sig_len"], 2, 0, 0
    while pos < len(plist):
        tokens = plist[pos].split()
        if plist[pos].startswith("const double *") and pos + 1 < len(plist):
            kinds += "v"
            call += [f"in->v[{nvec}]", f"in->v_len[{nvec}]"]
            nvec, pos = nvec + 1, pos + 2
        elif tokens[:1] == ["double"] and not plist[pos].startswith("double *"):
            kinds += "s"
            call.append(f"in->s[{nsca}]")
            nsca, pos = nsca + 1, pos + 1
        elif tokens[:1] == ["size_t"] and "*" not in plist[pos]:
            kinds += "i"
            call.append(f"(size_t)in->s[{nsca}]")
            nsca, pos = nsca + 1, pos + 1
        else:
            break
    out = SLICE_OUTS.get(tuple(" ".join(p.split()) for p in plist[pos:]))
    if out is None or nvec > 3 or nsca > 2:
        return None
    if out == "RM_OUT_ELEM" and name.endswith("_mul_matrix"):
        out = "RM_OUT_MAT"
    return SliceFunc(name, cname, doc, kinds, out, call)


def parse(text: str) -> tuple[list[Func], list[SliceFunc], list[tuple[str, str]]]:
    """Return the bound functions, the slice functions and the skipped ones with the reason."""
    bound, sliced, skipped = [], [], []
    for doc, cname, params in DECL.findall(text):
        name = cname[len(PREFIX) :]
        if name.endswith(("_f32", "_ratio", "_i64")) and (
            PREFIX + name.rsplit("_", 1)[0] + "(" in text
        ):
            skipped.append((name, "the forms of this language come with its own task"))
            continue
        if name in FIXED:
            continue
        func = Func(name, cname, doc)
        plist = [p.strip() for p in params.split(",")]
        names = [p.split()[-1].lstrip("*") for p in plist]
        reasons = [classify(func, p, names) for p in plist[:-1]]
        why = next((r for r in reasons if r), None)
        if why is None and not func.out_type:
            why = "no output argument"
        slice_form = parse_slice(name, cname, doc, plist[:-1]) if why else None
        if slice_form:
            sliced.append(slice_form)
        elif why:
            skipped.append((name, why))
        else:
            bound.append(func)
    return bound, sliced, skipped


def shim(func: Func) -> str:
    """Return the C shim that maps the flat input array to the arguments of one C function."""
    offsets, pos = {}, 0
    for var, size in func.args:
        offsets[var] = pos
        pos += size
    sizes = dict(func.args)
    sizes["out"] = func.out_size
    parts = []
    for kind, var in func.call:
        if kind == "len":
            parts.append(str(sizes[var]))
        elif kind == "out":
            parts.append("out" if func.out_type == "double" else "&tmp")
        elif var in func.scalars:
            parts.append(f"in[{offsets[var]}]")
        else:
            parts.append(f"&in[{offsets[var]}]")
    call = f"{func.cname}({', '.join(parts)}, detail)"
    head = (
        f"static int32_t shim_{func.name}(const double *in, double *out, "
        "RmAlgebrasErrorDetail *detail)\n{\n"
    )
    if func.out_type == "double":
        return head + f"    return {call};\n}}\n"
    return head + (
        f"    {func.out_type} tmp = 0;\n    const int32_t code = {call};\n"
        "    out[0] = (double)tmp;\n    return code;\n}\n"
    )


def slice_shim(func: SliceFunc) -> str:
    """Return the C shim of one slice function."""
    head = (
        f"static int32_t sl_{func.name}(const RmSliceIn *in, RmSliceOut *res, "
        "RmAlgebrasErrorDetail *detail)\n{\n"
    )
    args = ", ".join(func.call)
    if func.out in ("RM_OUT_ELEM", "RM_OUT_MAT"):
        return head + f"    return {func.cname}({args}, res->out, res->cap, detail);\n}}\n"
    if func.out == "RM_OUT_ZD":
        return head + (
            f"    return {func.cname}({args}, res->zd, res->cap, &res->count, detail);\n}}\n"
        )
    if func.out == "RM_OUT_PAIR":
        return head + (
            "    int8_t sign = 0;\n    size_t index = 0;\n"
            f"    const int32_t code = {func.cname}({args}, &sign, &index, detail);\n"
            "    res->out[0] = (double)sign;\n    res->out[1] = (double)index;\n"
            "    return code;\n}\n"
        )
    if func.name.startswith("is_"):
        return head + (
            f"    int32_t tmp = 0;\n    const int32_t code = {func.cname}({args}, &tmp, detail);\n"
            "    res->out[0] = (double)tmp;\n    return code;\n}\n"
        )
    return head + f"    return {func.cname}({args}, res->out, detail);\n}}\n"


def table(bound: list[Func], sliced: list[SliceFunc]) -> str:
    """Return the text of the gateway table header."""
    lines = ["/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */", ""]
    lines.extend(shim(func) for func in bound)
    lines.append("static const RmEntry rm_table[] = {")
    for func in bound:
        sizes = ", ".join(str(s) for _, s in func.args)
        entry = f'"{func.name}", {len(func.args)}, {{{sizes}}}, {func.out_size}, shim_{func.name}'
        lines.append(f"    {{{entry}}},")
    lines += ["};", f"#define RM_TABLE_LEN {len(bound)}", ""]
    lines.extend(slice_shim(func) for func in sliced)
    lines.append("static const RmSliceEntry rm_slice_table[] = {")
    for func in sliced:
        lines.append(f'    {{"{func.name}", "{func.kinds}", {func.out}, sl_{func.name}}},')
    lines += ["};", f"#define RM_SLICE_LEN {len(sliced)}", ""]
    return "\n".join(lines)


def wrapper(func: Func) -> str:
    """Return the text of the wrapper file of one function."""
    args = ", ".join(v for v, _ in func.args)
    unit_found = re.search(r"\((\w+)\)", func.doc)
    unit = unit_found.group(1) if unit_found else "as in the C library comment"
    first = func.doc.rstrip(".")
    lines = [
        f"function [out, varargout] = {func.name}({args})",
        f"%{func.name.upper()} {first[0].upper() + first[1:]}.",
        f"%   out = ricemath.algebras.{func.name}({args})",
        "%",
        "%   Inputs (real arrays, converted to double; broadcast over elements):",
    ]
    for var, size in func.args:
        shape = "scalar" if size == 1 else f"{size}-by-N, one element per column"
        lines.append(f"%     {var}  {shape}; units: {unit}.")
    shape = "scalar per element" if func.out_size == 1 else f"{func.out_size}-by-N"
    call_args = "".join(", " + a for a, _ in func.args)
    lines += [
        "%",
        "%   Outputs:",
        f"%     out  {shape}; units: {unit}.",
        "%",
        "%   Errors: one output throws; [out, err] returns C error details or empty err.",
        "%",
        f"%   {COPYRIGHT}",
        f"  [out, varargout{{1:nargout - 1}}] = ricemath_algebras_call('{func.name}'{call_args});",
        "end",
        "",
    ]
    return "\n".join(lines)


def slice_wrapper(func: SliceFunc) -> str:
    """Return the text of the wrapper file of one slice function."""
    names = ["sig" if i == 0 else f"x{i}" for i in range(len(func.kinds) + 1)]
    args = ", ".join(names)
    first = func.doc.rstrip(".")
    lines = [
        f"function [out, varargout] = {func.name}({args})",
        f"%{func.name.upper()} {first[0].upper() + first[1:]}.",
        f"%   out = ricemath.algebras.{func.name}({args})",
        "%",
        "%   Inputs (real vectors, converted to double; an empty vector is allowed):",
        "%     sig  signature gammas, each -1, 0 or 1, at most six; units: unitless.",
    ]
    for name, kind in zip(names[1:], func.kinds, strict=True):
        what = "element coefficients, real part first" if kind == "v" else "scalar"
        lines.append(f"%     {name}  {what}; units: as in the C library comment.")
    shape = {
        "RM_OUT_ELEM": "column vector of 2^numel(sig) coefficients",
        "RM_OUT_MAT": "column vector of the matrix, row-major, (2^numel(sig))^2 values",
        "RM_OUT_ONE": "scalar",
        "RM_OUT_PAIR": "column vector [sign; index]",
        "RM_OUT_ZD": "column vector of the entries [i,j,s,k,l,t], one entry after the other",
    }[func.out]
    lines += [
        "%",
        "%   Outputs:",
        f"%     out  {shape}.",
        "%",
        "%   Errors: one output throws; [out, err] returns C error details or empty err.",
        "%",
        f"%   {COPYRIGHT}",
        f"  [out, varargout{{1:nargout - 1}}] = ricemath_algebras_call('{func.name}', {args});",
        "end",
        "",
    ]
    return "\n".join(lines)


def version_wrapper() -> str:
    """Return the text of the wrapper of `version`."""
    return "\n".join(
        [
            "function out = version()",
            "%VERSION Version of the ricemath-algebras library as text.",
            "%   out = ricemath.algebras.version()",
            "%",
            "%   Inputs: none.",
            "%   Outputs:",
            "%     out  char row vector.",
            "%   Errors: none.",
            "%",
            f"%   {COPYRIGHT}",
            "  out = ricemath_algebras_call('version');",
            "end",
            "",
        ]
    )


def build() -> tuple[dict[Path, str], list[str], list[tuple[str, str]]]:
    """Return the generated files, the bound names and the skipped functions."""
    bound, sliced, skipped = parse(HEADER.read_text(encoding="utf-8"))
    files = {
        OUT / "ricemath_algebras_mex_table.h": table(bound, sliced),
        OUT / "miss_hit.cfg": "enable: false\n",
        WRAP / "version.m": version_wrapper(),
    }
    for func in bound:
        files[WRAP / (func.name + ".m")] = wrapper(func)
    for func in sliced:
        files[WRAP / (func.name + ".m")] = slice_wrapper(func)
    return files, ["version"] + [f.name for f in bound + sliced], skipped


def check(files: dict[Path, str]) -> int:
    """Compare the files in memory with the disk; print a diff and return 1 on a difference."""
    bad: list[str] = []
    for path, text in sorted(files.items()):
        have = path.read_text(encoding="utf-8") if path.exists() else ""
        if have != text:
            diff = difflib.unified_diff(
                have.splitlines(), text.splitlines(), str(path), "generated", lineterm=""
            )
            bad.extend(diff)
    for path in sorted(OUT.rglob("*")):
        if path.is_file() and path not in files:
            bad.extend(
                difflib.unified_diff(
                    path.read_text(encoding="utf-8").splitlines(),
                    [],
                    str(path),
                    "removed stale file",
                    lineterm="",
                )
            )
    if bad:
        print("\n".join(bad))
        return 1
    return 0


def main(argv: list[str]) -> int:
    """Run the command line."""
    files, names, skipped = build()
    if "--list" in argv:
        print("\n".join(names))
    elif "--list-skipped" in argv:
        print("\n".join(f"{n}: {why}" for n, why in skipped))
    elif "--check" in argv:
        return check(files)
    else:
        for path, text in files.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
