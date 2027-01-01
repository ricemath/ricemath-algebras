"""Generate the PHP package files that depend on the C headers.

Usage: python3 -I tools/gen_php.py [--check]

Without an argument the files are written. With --check nothing is written and the exit code
is 1 when a file is missing or different. The files are php/src/declarations.h,
php/src/Algebras.php, php/not-in-this-package.tsv and the function table of php/README.md
(between two marker comments).
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
INCLUDE = ROOT / "capi" / "include"
HEADERS = ["ricemath_algebras.h", "ricemath_algebras_exact.h", "ricemath_algebras_octonion.h"]
PHP_DIR = ROOT / "php"
MARK_BEGIN = "<!-- function table: begin -->"
MARK_END = "<!-- function table: end -->"
PLAIN_BEGIN = "<!-- plain words: begin -->"
PLAIN_END = "<!-- plain words: end -->"
PLAIN_RE = re.compile(r"^\*\*In plain words:\*\*[^\n]*(?:\n(?!\n)[^\n]*)*", re.MULTILINE)
RATIO_REASON = "The exact fraction has 128-bit integers, which the FFI of PHP cannot declare."
CALLBACK_REASON = (
    "The C library calls a function for each element. Use the count function and the unit function."
)
SIZE_REASON = (
    "The size of the result is known only after the call. A PHP call needs a two-step form."
)
SKIP = {
    "hurwitz_for_each": CALLBACK_REASON,
    "octonion_for_each": CALLBACK_REASON,
    "annihilator_in": SIZE_REASON,
    "annihilator_float_in": SIZE_REASON,
    "two_term_zero_divisors": SIZE_REASON,
    "two_term_zero_divisor_planes": SIZE_REASON,
    "big_ratio_normalize": SIZE_REASON,
    "big_ratio_quotient": SIZE_REASON,
    "next_bracketing": "The word is an input and an output. A PHP call needs a copy of the word.",
}
# Sizes of the pointers that have no length argument: function -> {name: PHP expression}.
FIXED = {
    "cross7": {"u": "7", "v": "7", "out": "7"},
    "split_polar": {"z": "2", "out": "2"},
    "to_null_basis": {"z": "2", "out": "2"},
    "from_null_basis": {"p": "2", "out": "2"},
    "split_sqrt": {"z": "2", "out": "2"},
    "split_sin": {"z": "2", "out": "2"},
    "split_cos": {"z": "2", "out": "2"},
    "split_quaternion_to_matrix": {"q": "4", "out": "4"},
    "split_quaternion_from_matrix": {"m": "4", "out": "4"},
    "split_from_polar": {"out": "2"},
    "split_quaternion_kind": {"q": "4"},
    "derivation_matrix": {"a": "8", "b": "8", "out": "64"},
    "is_derivation": {"m": "64"},
    "is_automorphism": {"m": "64"},
    "derivation_basis": {"out": "896"},
    "automorphism_from_triple": {"u": "24", "out": "64"},
    "triality_matrices": {"u": "24", "out": "192"},
    "triality_identity_holds": {"u": "24", "x": "8", "y": "8"},
    "derivation_defect": {"m": "64"},
    "automorphism_defect": {"m": "64"},
    "automorphism_from_triple_float": {"u": "24", "out": "64"},
    "exp_derivation": {"d": "64", "out_m": "64"},
    "rotate": {"q": "4", "v": "3", "out": "3"},
    "rotation_to_matrix": {"q": "4", "out": "9"},
    "from_axis_angle": {"axis": "3", "out": "4"},
    "angle_between": {"a": "4", "b": "4"},
    "slerp": {"a": "4", "b": "4", "out": "4"},
    "rotate_u": {"q": "4", "cq": "9", "v": "3", "cv": "9", "out": "3", "cov_out": "9"},
    "compose_u": {"a": "4", "ca": "9", "b": "4", "cb": "9", "out": "4", "cov_out": "9"},
    "inverse_rotation_u": {"q": "4", "cq": "9", "out": "4", "cov_out": "9"},
    "rotation_from_matrix": {"matrix": "9", "out": "4"},
    "to_axis_angle": {"q": "4", "axis": "3"},
    "from_rotation_vector": {"vector": "3", "out": "4"},
    "to_rotation_vector": {"q": "4", "out": "3"},
    "from_euler": {"angles": "3", "out": "4"},
    "to_euler": {"q": "4", "angles": "3"},
    "mean_rotation": {"quaternions": "4*$n", "weights": "$n", "out": "4"},
    "evaluate_u": {"inputs": "$input_count*$dim", "covs": "$input_count*$dim*$dim"},
}
# Sizes of the outputs that have a length argument; the default is the size of the first input.
OUT_LEN = {
    "left_mul_matrix": "$dim*$dim",
    "right_mul_matrix": "$dim*$dim",
    "annihilator_angles": "4",
    "zero_divisor_from_octonions": "16",
    "left_bracketing": "2*$n-1",
    "right_bracketing": "2*$n-1",
    "balanced_bracketing": "2*$n-1",
    "evaluate_interval": "$dim",
    "product_all_orders_interval": "$dim",
}
SCRATCH = {"work": "self::largeWorkLen(count($a))+1"}
SCRATCH_ZD = "self::zeroDivisorWorkLen(count($sig))+1"
HW_ELEMENT = {"x", "a", "b", "num", "den", "p", "quotient", "remainder"}
FLAG_NAMES = ("is_", "_holds")
PHP_TYPE = {
    "double": "float",
    "float": "float",
    "int64_t": "int",
    "int32_t": "int",
    "int8_t": "int",
    "uint8_t": "int",
    "uint64_t": "int",
    "size_t": "int",
}
UNIT_WORDS = (
    ("radians", "radians"),
    ("unitless", "none"),
    ("dimensionless", "none"),
)


@dataclass
class Param:
    """One C parameter."""

    ctype: str
    name: str
    ptr: bool = False
    const: bool = False
    rows: bool = False


@dataclass
class Func:
    """One C function of a header."""

    name: str
    ret: str
    params: list[Param]
    comment: str
    header: str
    detail: bool = True


def fail(text: str) -> None:
    """Print the text and stop with exit code 1."""
    sys.stderr.write(f"gen_php: {text}\n")
    sys.exit(1)


def parse_param(text: str) -> Param:
    """Parse one parameter of a C declaration."""
    text = text.strip()
    rows = re.fullmatch(r"(\w+) \(\*(\w+)\)\[(\d+)\]", text)
    if rows:
        return Param(f"{rows.group(1)}[{rows.group(3)}]", rows.group(2), ptr=True, rows=True)
    m = re.fullmatch(r"(const )?([\w ]+?)\s*(\*)?\s*(\w+)", text)
    if m is None:
        fail(f"cannot read the parameter {text!r}")
        raise SystemExit(1)
    return Param(m.group(2), m.group(4), ptr=bool(m.group(3)), const=bool(m.group(1)))


def parse_header(name: str) -> list[Func]:
    """Return the functions of one header."""
    text = (INCLUDE / name).read_text()
    found = []
    pattern = re.compile(
        r"^(int32_t|const char \*)\s*rm_algebras_(\w+)\((.*?)\);", re.MULTILINE | re.DOTALL
    )
    for m in pattern.finditer(text):
        before = text[: m.start()]
        c = re.search(r"/\*((?:(?!\*/).)*)\*/\s*$", before, re.DOTALL)
        comment = " ".join(c.group(1).split()).strip(" *") if c else ""
        body = m.group(3).strip()
        params = [] if body == "void" else [parse_param(p) for p in body.split(",")]
        has_detail = any(p.name == "detail" for p in params)
        params = [p for p in params if p.name != "detail"]
        found.append(Func(m.group(2), m.group(1).strip(), params, comment, name, has_detail))
    return found


def all_functions() -> list[Func]:
    """Return the functions of the three headers."""
    funcs: list[Func] = []
    for h in HEADERS:
        funcs += parse_header(h)
    return funcs


def declarations(funcs: list[Func]) -> str:
    """Return the declarations for FFI::cdef."""
    out = [
        "// DO NOT EDIT. Made by tools/gen_php.py from the headers of capi/include.",
        "// Declarations for the FFI of PHP. The 128-bit fraction is not declared.",
        "",
        "typedef struct RmAlgebrasErrorDetail {",
        "    int32_t code;",
        "    uint32_t set;",
        "    uint64_t expected;",
        "    uint64_t found;",
        "    uint64_t index;",
        "    double expected_value;",
        "    double found_value;",
        "    char field[32];",
        "    char reason[128];",
        "} RmAlgebrasErrorDetail;",
        "typedef struct rm_ratio { int64_t num; int64_t den; } rm_ratio;",
        "typedef struct RmAlgebrasInterval {",
        "    double lo;",
        "    double hi;",
        "} RmAlgebrasInterval;",
        "typedef void (*RmAlgebrasElementCallback)(const int64_t *element, void *ctx);",
        "",
    ]
    for f in funcs:
        if any(p.ctype == "RmAlgebrasRatio" for p in f.params):
            continue
        args = [c_param(p) for p in f.params]
        if f.detail:
            args.append("RmAlgebrasErrorDetail *detail")
        out.append(f"{f.ret} rm_algebras_{f.name}({', '.join(args) or 'void'});")
    return "\n".join(out).replace("* rm_", "*rm_") + "\n"


def c_param(p: Param) -> str:
    """Return the C text of a parameter."""
    if p.rows:
        base = p.ctype.split("[")[0]
        return f"{base} (*{p.name})[{p.ctype.split('[')[1]}"
    star = " *" if p.ptr else " "
    return f"{'const ' if p.const else ''}{p.ctype}{star}{p.name}".replace("  ", " ")


def camel(name: str) -> str:
    """Return the lowerCamelCase method name of a C name."""
    short = re.sub(r"^(cd_|division_)", "", name)
    head, *rest = short.split("_")
    return head + "".join(w[:1].upper() + w[1:] for w in rest)


def skip_reason(f: Func) -> str | None:
    """Return the reason that a function has no wrapper, or None."""
    if f.name.endswith(("_f32", "_ratio", "_i64")) and (
        f"rm_algebras_{f.name.rsplit('_', 1)[0]}("
        in "".join((INCLUDE / h).read_text() for h in HEADERS)
    ):
        return "the forms of this language come with its own task"
    if any(p.ctype == "RmAlgebrasRatio" for p in f.params):
        return RATIO_REASON
    return SKIP.get(f.name)


def has_len(f: Func, p: Param) -> bool:
    """Tell whether a pointer parameter has a length parameter after it."""
    return any(q.name == p.name + "_len" for q in f.params)


def is_len(f: Func, p: Param) -> bool:
    """Tell whether a parameter is the length of a pointer parameter."""
    return p.name.endswith("_len") and any(q.name == p.name[:-4] and q.ptr for q in f.params)


def hw_names(funcs: list[Func]) -> set[str]:
    """Return the names of the Hurwitz and octonion functions with fixed element sizes."""
    names = []
    for f in funcs:
        if f.header != HEADERS[2]:
            continue
        if f.name == "zero_divisor_work_len":
            break
        names.append(f.name)
    return set(names)


def fixed_expr(f: Func, p: Param, hw: set[str]) -> str | None:
    """Return the PHP size expression of a pointer without a length, or None for a scalar."""
    table = FIXED.get(f.name, {})
    if p.name in table:
        return table[p.name]
    if f.name in hw:
        size = "4" if "hurwitz" in f.name else "8"
        scalar_out = re.search(r"(norm|count)$|^is_", f.name)
        if p.name in HW_ELEMENT or (p.name == "out" and not scalar_out):
            return size
        return None
    sized = p.const or f.name.endswith("_u")
    if sized and any(q.name in ("sig", "gammas") for q in f.params):
        return "$dim*$dim" if p.name.startswith("cov") else "$dim"
    return None


def first_input(f: Func) -> str:
    """Return the name of the first input array that has a length."""
    for p in f.params:
        if p.ptr and p.const and has_len(f, p) and p.name not in ("sig", "gammas", "steps"):
            return p.name
    return "sig"


def php_name(p: Param) -> str:
    """Return the PHP variable name of a parameter."""
    return "$" + p.name


def is_output(p: Param) -> bool:
    """Tell whether a parameter is an output buffer."""
    return p.ptr and not p.const and p.name != "ctx" and p.ctype != "void"


def php_params(f: Func) -> list[str]:
    """Return the PHP parameter list of a wrapper."""
    out = []
    for p in f.params:
        if is_len(f, p) or is_output(p) or p.name in ("callback", "ctx"):
            continue
        if p.name == "side_code":
            out.append("string $side")
        elif p.ptr and p.ctype == "char":
            out.append(f"string {php_name(p)}")
        elif p.ptr:
            out.append(f"array {php_name(p)}")
        else:
            out.append(f"{PHP_TYPE[p.ctype]} {php_name(p)}")
    return out


@dataclass
class Plan:
    """The generated code of one wrapper."""

    lines: list[str] = field(default_factory=list)
    args: list[str] = field(default_factory=list)
    outs: list[tuple[str, str, str | None]] = field(default_factory=list)


def plan_input(f: Func, p: Param, pos: int, hw: set[str]) -> tuple[list[str], str]:
    """Return the setup lines and the call argument of an input pointer."""
    var = php_name(p)
    cvar = "$c_" + p.name
    size = None if has_len(f, p) else fixed_expr(f, p, hw)
    if p.ctype == "char":
        return [f"{cvar} = {var};"], cvar
    lim = "null" if size is None else size
    line = f"{cvar} = Runtime::vec('{p.ctype}', {var}, '{p.name}', {pos}, {lim});"
    return [line], cvar


def plan_output(f: Func, p: Param, hw: set[str]) -> tuple[list[str], str | None]:
    """Return the setup lines and the size expression of an output pointer."""
    cvar = "$o_" + p.name
    if p.name == "work":
        size = SCRATCH_ZD if f.name.endswith("_in") else SCRATCH["work"]
        return [f"$n_work = {size};", f"{cvar} = Runtime::buf('{p.ctype}', $n_work);"], size
    if has_len(f, p):
        size = OUT_LEN.get(f.name) or f"count(${first_input(f)})"
        if f.name in OUT_LEN or has_sig(f):
            size = OUT_LEN.get(f.name, f"count(${first_input(f)})")
        lines = [f"$n_{p.name} = {size};", f"{cvar} = Runtime::buf('{p.ctype}', $n_{p.name});"]
        return lines, f"$n_{p.name}"
    size = fixed_expr(f, p, hw)
    if size is None:
        return [f"{cvar} = Runtime::buf('{p.ctype}', 1);"], None
    lines = [f"$n_{p.name} = {size};", f"{cvar} = Runtime::buf('{p.ctype}', $n_{p.name});"]
    return lines, f"$n_{p.name}"


def has_sig(f: Func) -> bool:
    """Tell whether a function has a signature parameter."""
    return any(p.name in ("sig", "gammas") for p in f.params)


def build_plan(f: Func, hw: set[str]) -> Plan:
    """Make the plan of one wrapper."""
    plan = Plan()
    if has_sig(f):
        sig = "sig" if any(p.name == "sig" for p in f.params) else "gammas"
        plan.lines.append(f"$dim = 1 << count(${sig});")
    pos = 0
    for p in f.params:
        if is_len(f, p):
            continue
        if p.name in ("callback", "ctx"):
            continue
        if is_output(p):
            lines, size = plan_output(f, p, hw)
            plan.lines += lines
            plan.args.append("$o_" + p.name)
            if p.name != "work":
                plan.outs.append((p.name, p.ctype, size))
        elif p.name == "side_code":
            plan.args.append("Runtime::side($side)")
        elif p.ptr:
            lines, arg = plan_input(f, p, pos, hw)
            plan.lines += lines
            plan.args.append(arg)
        else:
            plan.args.append(php_name(p))
        pos += 1
    return plan


def call_args(f: Func, plan: Plan) -> str:
    """Return the argument list of the C call, with the length arguments."""
    out = []
    mapped = iter(plan.args)
    for p in f.params:
        if p.name in ("callback", "ctx"):
            continue
        if is_len(f, p):
            base = p.name[:-4]
            target = next(q for q in f.params if q.name == base)
            out.append(f"$n_{base}" if is_output(target) else f"count(${base})")
        else:
            out.append(next(mapped))
    return ", ".join(out)


def read_expr(name: str, ctype: str, size: str | None, *, flag: bool) -> str:
    """Return the PHP expression that reads one output."""
    cvar = "$o_" + name
    if size is None:
        return f"{cvar}[0] !== 0" if flag else f"{cvar}[0]"
    return f"Runtime::read({cvar}, {size}, '{ctype}')"


def return_type(f: Func, plan: Plan, *, flag: bool) -> str:
    """Return the PHP return type of a wrapper."""
    if not f.detail:
        return "string" if f.ret != "int32_t" else "int"
    if len(plan.outs) != 1:
        return "Outputs"
    _name, ctype, size = plan.outs[0]
    if size is not None:
        return "array"
    return "bool" if flag else PHP_TYPE.get(ctype, "array")


def is_flag(f: Func) -> bool:
    """Tell whether the single output of a function is a 0 or 1 flag."""
    return f.name.startswith(FLAG_NAMES[0]) or f.name.endswith(FLAG_NAMES[1])


def wrapper(f: Func, hw: set[str]) -> list[str]:
    """Return the PHP source lines of one wrapper method."""
    plan = build_plan(f, hw)
    flag = is_flag(f)
    ret = return_type(f, plan, flag=flag)
    doc = f.comment.replace("*/", "") or f"The C function rm_algebras_{f.name}."
    head = [f"    /** {doc} */"]
    sig = f"    public static function {camel(f.name)}({', '.join(php_params(f))}): {ret}"
    head.extend((sig, "    {"))
    body = ["$f = Runtime::ffi();"]
    if f.detail:
        body.append("$d = $f->new('RmAlgebrasErrorDetail');")
    body += plan.lines
    args = call_args(f, plan)
    sep = ", " if args else ""
    if not f.detail:
        call = f"$f->rm_algebras_{f.name}({args})"
        body.append(f"return Runtime::text({call});" if ret == "string" else f"return {call};")
    else:
        body.append(f"Runtime::check($f->rm_algebras_{f.name}({args}{sep}FFI::addr($d)), $d);")
        body += return_lines(plan, ret, flag=flag)
    return head + ["        " + ln for ln in body] + ["    }", ""]


def return_lines(plan: Plan, ret: str, *, flag: bool) -> list[str]:
    """Return the lines that read the outputs."""
    reads = [(n, read_expr(n, t, s, flag=flag)) for n, t, s in plan.outs]
    visible = [(n, e) for n, e in reads if n != "work"]
    if ret == "Outputs":
        pairs = ", ".join(f"'{n}' => {e}" for n, e in visible)
        return [f"return new Outputs([{pairs}]);"]
    if not visible:
        return ["return;"]
    return [f"return {visible[0][1]};"]


def php_source(funcs: list[Func]) -> str:
    """Return the text of php/src/Algebras.php."""
    hw = hw_names(funcs)
    lines = [
        "<?php",
        "// DO NOT EDIT. Made by tools/gen_php.py from the headers of capi/include.",
        "// One static method for each function of the C library.",
        "",
        "declare(strict_types=1);",
        "",
        "namespace RiceMath\\Algebras;",
        "",
        "use FFI;",
        "",
        "/** The functions of the C library, one static method each. */",
        "final class Algebras",
        "{",
    ]
    seen: set[str] = set()
    for f in funcs:
        if skip_reason(f):
            continue
        name = camel(f.name)
        if name in seen:
            fail(f"two functions have the method name {name}")
        seen.add(name)
        lines += wrapper(f, hw)
    lines[-1:] = ["}", ""]
    return "\n".join(lines)


def tsv_text(funcs: list[Func]) -> str:
    """Return the text of php/not-in-this-package.tsv."""
    rows = [f"{f.name}\t{r}" for f in funcs if (r := skip_reason(f))]
    return "\n".join(rows) + "\n"


def unit_of(f: Func) -> str:
    """Return the unit words of a function from its comment."""
    for word, unit in UNIT_WORDS:
        if word in f.comment:
            return unit
    m = re.search(r"unit: ([^)]*)\)", f.comment)
    return m.group(1) if m else "none"


def table_text(funcs: list[Func]) -> str:
    """Return the function table of the page."""
    rows = [
        "| Method | Inputs | Result | Unit |",
        "| --- | --- | --- | --- |",
    ]
    hw = hw_names(funcs)
    for f in funcs:
        if skip_reason(f):
            continue
        plan = build_plan(f, hw)
        ins = ", ".join(p.split(" ", 1)[1] for p in php_params(f)) or "none"
        flag = is_flag(f)
        res = return_type(f, plan, flag=flag)
        rows.append(f"| `{camel(f.name)}` | `{ins}` | `{res}` | {unit_of(f)} |")
    return "\n".join(rows) + "\n"


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def plain_text(funcs: list[Func]) -> str:
    """Return the sections with the plain words of functions.md and the list of the others."""
    text = (ROOT / "docs" / "pages" / "functions.md").read_text()
    parts = re.split(r"^### +`?(\w+)`?[^\n]*$", text, flags=re.MULTILINE)
    paras: dict[str, str] = {}
    for i in range(1, len(parts) - 1, 2):
        found = PLAIN_RE.search(parts[i + 1])
        if found:
            paras[norm(parts[i])] = found.group(0).strip()
    mine = {norm(camel(f.name)): camel(f.name) for f in funcs if not skip_reason(f)}
    out = []
    for key in sorted(mine):
        if key in paras:
            out += [f"### {mine[key]}", "", paras[key], ""]
    left = sorted(k for k in paras if k not in mine)
    out.append("Not in this language: " + ", ".join(left))
    return "\n".join(out) + "\n"


def between(current: str, begin: str, end: str, body: str) -> str:
    """Return the text with the body between two marker lines."""
    a = current.find(begin)
    b = current.find(end)
    if a < 0 or b < 0:
        return current
    return current[: a + len(begin)] + "\n\n" + body + "\n" + current[b:]


def readme_text(current: str, funcs: list[Func]) -> str:
    """Return the page with the generated parts between the markers."""
    page = between(current, MARK_BEGIN, MARK_END, table_text(funcs))
    return between(page, PLAIN_BEGIN, PLAIN_END, plain_text(funcs))


def targets(funcs: list[Func]) -> dict[Path, str]:
    """Return the generated files and their text."""
    readme = PHP_DIR / "README.md"
    current = readme.read_text() if readme.exists() else ""
    return {
        PHP_DIR / "src" / "declarations.h": declarations(funcs),
        PHP_DIR / "src" / "Algebras.php": php_source(funcs),
        PHP_DIR / "not-in-this-package.tsv": tsv_text(funcs),
        readme: readme_text(current, funcs),
    }


def main() -> int:
    """Write the files, or check them with --check."""
    funcs = all_functions()
    if not funcs:
        fail("no function in the headers")
    check = "--check" in sys.argv[1:]
    bad = 0
    for path, text in targets(funcs).items():
        old = path.read_text() if path.exists() else None
        if old == text:
            continue
        if check:
            sys.stderr.write(f"gen_php: {path.relative_to(ROOT)} is not up to date\n")
            bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)
    return bad


if __name__ == "__main__":
    sys.exit(main())
