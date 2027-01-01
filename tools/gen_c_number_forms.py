"""Generate C number forms and coverage notes from the shared number-form index."""

import ast
import csv
import re
import runpy
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PREFIX = "rm_algebras_"
RUST = {
    "double": "f64",
    "float": "f32",
    "int8_t": "i8",
    "int32_t": "i32",
    "int64_t": "i64",
    "size_t": "usize",
    "RmAlgebrasErrorDetail": "RmAlgebrasErrorDetail",
}
Param = tuple[str, str, bool, bool]
FIXED = runpy.run_path(str(ROOT / "tools/gen_swift.py"))["FIXED"]
# The C boundary reads two quaternions, as documented by its arr::<4> calls.
FIXED["rm_algebras_angle_between", "a"] = 4
FIXED["rm_algebras_angle_between", "b"] = 4
EXACT_NAMES = {
    "rm_algebras_quaternion_mul",
    "rm_algebras_octonion_mul",
    "rm_algebras_split_octonion_mul",
}


def declarations() -> tuple[dict[str, list[Param]], str]:
    """Read the existing declarations, without generated number forms."""
    text = "".join(
        p.read_text().split("/* @generated number forms */")[0]
        for p in sorted((ROOT / "capi/include").glob("*.h"))
    )
    found = {}
    for name, args in re.findall(r"^int32_t (rm_algebras_\w+)\(([^;]*)\);", text, re.MULTILINE):
        if name.endswith(("_ratio", "_i64")) or (name.endswith("_f32") and name[:-4] in text):
            continue
        params = []
        for arg in args.split(","):
            m = re.fullmatch(r"\s*(const )?(\w+)\s*(\*)?\s*(\w+)\s*", arg)
            if not m:
                break
            const, typ, ptr, var = m.groups()
            params.append((var, typ, bool(ptr), bool(const)))
        else:
            found[name] = params
    return found, text


def length(name: str, params: list[Param], var: str) -> str:
    """Return the explicit length or the fixed width of a C buffer."""
    names = {p[0] for p in params}
    if var + "_len" in names:
        return var + "_len"
    if var.startswith("out"):
        return str(FIXED.get((name, var), 1))
    return str(FIXED[name, var])


def rust_type(p: Param, form: str) -> str:
    """Translate a supported declaration to its Rust boundary type."""
    _, typ, ptr, const = p
    scalar = (
        {"f32": "f32", "ratio": "RmRatio", "i64": "i64"}[form]
        if typ == "double" and const
        else RUST[typ]
    )
    if typ == "double" and not ptr:
        scalar = {"f32": "f32", "ratio": "RmRatio", "i64": "i64"}[form]
    if typ == "double" and ptr and not const and form == "f32":
        scalar = "f32"
    return ("*const " if const else "*mut ") + scalar if ptr else scalar


def wrapper(name: str, params: list[Param], form: str) -> str:
    """Emit an exported boundary using the shared stack conversion helpers."""
    signature = ", ".join(f"{p[0]}: {rust_type(p, form)}" for p in params)
    checks = ", ".join(
        f'({v}.is_null(), {i}, "{v}")'
        for i, (v, _, ptr, _) in enumerate(params)
        if ptr and v != "detail"
    )
    lines = [
        f"/// `{name}` with `{form}` inputs; rounded ratio results stay double.",
        "///",
        "/// # Safety",
        "/// Pointers must be valid for their declared lengths; detail may be null.",
        "#[unsafe(no_mangle)]",
        f'pub unsafe extern "C" fn {name}_{form}({signature}) -> i32 {{',
        "    let result = (|| {",
        f"        check(&[{checks}])?;",
    ]
    args, outputs = [], []
    for p in params:
        var, typ, ptr, const = p
        if var == "detail":
            args.append("&raw mut inner_detail")
        elif typ != "double":
            args.append(var)
        elif not ptr:
            lines.append(f'        let {var}_wide = {var}.wide("{var}")?;')
            args.append(var + "_wide")
        else:
            count = length(name, params, var)
            lines.append(f'        let {var}_slots = count({count}, "{var}")?;')
            if const:
                lines += [
                    (
                        "        // SAFETY: the caller guarantees the checked pointer's "
                        "declared length."
                    ),
                    f'        let {var}_wide = unsafe {{ load({var}, {var}_slots, "{var}") }}?;',
                ]
            else:
                lines.append(f"        let mut {var}_wide = workspace();")
                outputs.append(var)
            args.append(f"{var}_wide.as_{'ptr' if const else 'mut_ptr'}()")
    lines += [
        "        let mut inner_detail = RmAlgebrasErrorDetail::zero();",
        "        // SAFETY: all pointers and converted buffer lengths satisfy the plain contract.",
        f"        let code = unsafe {{ super::{name}({', '.join(args)}) }};",
        "        if code != 0 { return Ok((code, inner_detail)); }",
    ]
    output_type = "f32" if form == "f32" else "f64"
    for var in outputs:
        lines.append(f'        validate::<{output_type}>(&{var}_wide, {var}_slots, "{var}")?;')
    for var in outputs:
        lines += [
            (
                "        // SAFETY: output pointer is valid; every output "
                "conversion passed validation."
            ),
            f"        unsafe {{ store({var}, &{var}_wide, {var}_slots); }}",
        ]
    lines += [
        "        Ok((0, inner_detail))",
        "    })();",
        "    // SAFETY: detail is null or valid for one write by the caller's contract.",
        "    unsafe { complete(result, detail) }",
        "}",
    ]
    text = "\n".join(lines) + "\n"
    if name in EXACT_NAMES:
        text = '#[cfg(feature = "exact")]\n' + text
    return (
        text.replace("ca_wide", "left_covariance")
        .replace("cb_wide", "right_covariance")
        .replace("ca_slots", "left_count")
        .replace("cb_slots", "right_count")
    )


HELPERS = r"""//! @generated by `tools/gen_c_number_forms.py`. Do not edit.
use super::{Fault, RmAlgebrasErrorDetail};
use ricemath_algebras::Float;
const CAPACITY: usize = 4096;
fn workspace() -> [f64; CAPACITY] { core::array::from_fn(|_| f64::NAN) }
/// A signed fraction. A zero denominator is invalid.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmRatio {
    /// Numerator.
    pub num: i64,
    /// Denominator.
    pub den: i64,
}
fn failure(field: &'static str, reason: &'static str) -> Fault {
    Fault { code: super::RM_ALGEBRAS_NO_VALUE, field, reason }
}
fn count(value: usize, field: &'static str) -> Result<usize, Fault> {
    if value > CAPACITY { return Err(failure(field, "buffer exceeds the conversion workspace")); }
    Ok(value)
}
fn check(checks: &[(bool, usize, &'static str)]) -> Result<(), Fault> {
    for &(null, position, field) in checks {
        if null { return Err(Fault::null(position, field)); }
    }
    Ok(())
}
trait Input: Copy {
    fn wide(self, field: &'static str) -> Result<f64, Fault>;
}
impl Input for f32 {
    fn wide(self, _field: &'static str) -> Result<f64, Fault> { Ok(f64::from(self)) }
}
impl Input for i64 {
    fn wide(self, field: &'static str) -> Result<f64, Fault> { convert(self, 1, field) }
}
impl Input for RmRatio {
    fn wide(self, field: &'static str) -> Result<f64, Fault> { convert(self.num, self.den, field) }
}
fn convert(num: i64, den: i64, field: &'static str) -> Result<f64, Fault> {
    use ricemath_algebras::ExactNumber;
    if den == 0 { return Err(failure(field, "zero denominator")); }
    let numerator = i128::from(num);
    let denominator = i128::from(den);
    if numerator % denominator == 0 {
        let whole = numerator / denominator;
        let size = whole.unsigned_abs();
        if 128 - size.leading_zeros() > 53 + size.trailing_zeros() {
            return Err(failure(field, "integer is not exactly representable in f64"));
        }
    }
    (num, den).to_f64().ok_or_else(|| failure(field, "invalid ratio"))
}
unsafe fn load<T: Input>(ptr: *const T, count: usize, field: &'static str)
    -> Result<[f64; CAPACITY], Fault>
{
    let mut values = workspace();
    // SAFETY: the boundary checks null and count; the caller guarantees pointer validity.
    let input = unsafe { core::slice::from_raw_parts(ptr, count) };
    for (dst, src) in values.iter_mut().zip(input) { *dst = src.wide(field)?; }
    Ok(values)
}
trait Output: Copy {
    fn narrow(value: f64) -> Self;
    fn valid(value: f64) -> bool;
}
impl Output for f64 {
    fn narrow(value: f64) -> Self { value }
    fn valid(_value: f64) -> bool { true }
}
impl Output for f32 {
    fn narrow(value: f64) -> Self { <Self as Float>::from_f64(value) }
    fn valid(value: f64) -> bool { Self::narrow(value).is_finite() }
}
fn validate<T: Output>(values: &[f64], count: usize, field: &'static str) -> Result<(), Fault> {
    if values.iter().take(count).any(|x| !x.is_nan() && !T::valid(*x)) {
        return Err(failure(field, "result exceeds f32 range"));
    }
    Ok(())
}
unsafe fn store<T: Output>(ptr: *mut T, values: &[f64], count: usize) {
    // SAFETY: the boundary checked null and count; the caller guarantees pointer validity.
    let target = unsafe { core::slice::from_raw_parts_mut(ptr, count) };
    // The checked core writes finite results. A NaN sentinel marks an unwritten output slot.
    for (dst, value) in target.iter_mut().zip(values) {
        if !value.is_nan() { *dst = T::narrow(*value); }
    }
}
unsafe fn complete(result: Result<(i32, RmAlgebrasErrorDetail), Fault>,
    detail: *mut RmAlgebrasErrorDetail) -> i32
{
    match result {
        Ok((code, value)) => {
            if !detail.is_null() {
                // SAFETY: detail is non-null and valid for one write by the caller's contract.
                unsafe { detail.write(value); }
            }
            code
        }
        // SAFETY: detail is null or valid for one write by the caller's contract.
        Err(fault) => unsafe { super::finish(Err(fault), detail) },
    }
}
"""


def flatten_sample(value: object) -> list[Fraction]:
    """Flatten a numeric fixed array without evaluating source expressions."""
    if isinstance(value, list):
        return [item for child in value for item in flatten_sample(child)]
    return [Fraction(str(value))] if isinstance(value, (int, float)) else []


def sample_lists(example: str) -> list[list[Fraction]]:
    """Read nested numeric arrays from the indexed Rust example."""
    values = []
    for match in re.finditer(r"&\[", example):
        start, end, depth = match.end() - 1, match.end(), 1
        while end < len(example) and depth:
            depth += (example[end] == "[") - (example[end] == "]")
            end += 1
        clean = re.sub(r"_(?:f32|f64|i32|i64)", "", example[start:end])
        repeat = re.fullmatch(r"\[([^;]+);\s*(\d+)\]", clean)
        try:
            value = (
                [ast.literal_eval(repeat[1])] * int(repeat[2])
                if repeat
                else ast.literal_eval(clean)
            )
            values.append(flatten_sample(value))
        except (SyntaxError, ValueError):
            values.append([])
    return values


def example_input(var: str, given: list[Fraction], width: int, form: str) -> list[str]:
    """Build a compact input array, preserving indexed fractions."""
    sample = (given + [Fraction(0)] * width)[:width]
    if not given and sample:
        sample[0] = Fraction(1)
    if form == "i64":
        sample = [Fraction(int(v)) for v in sample]
    floats = [repr(float(v)) for v in sample]
    value = "[" + ", ".join(floats) + "]"
    if form == "f32":
        return [
            f"        const VALUES_{var.upper()}: [f64; {width}] = {value};",
            f"        let {var}_input = VALUES_{var.upper()}.map(<f32 as Float>::from_f64);",
            f"        let {var}_plain = {var}_input.map(f64::from);",
        ]
    source = (
        [f"RmRatio {{ num: {v.numerator}, den: {v.denominator} }}" for v in sample]
        if form == "ratio"
        else [str(int(v)) for v in sample]
    )
    return [
        f"        let {var}_input = [{', '.join(source)}];",
        f"        let {var}_plain = {value};",
    ]


def example_parameter(
    p: Param, form: str, scalar: Fraction = Fraction(1, 2)
) -> tuple[list[str], str, str]:
    """Return setup and call arguments for a scalar or nonnumeric pointer."""
    var, typ, ptr, const = p
    if var == "detail":
        return [], "core::ptr::null_mut()", "core::ptr::null_mut()"
    if typ == "double":
        scalar = Fraction(int(scalar)) if form == "i64" else scalar
        converted = {
            "f32": repr(float(scalar)) + "_f32",
            "ratio": f"RmRatio {{ num: {scalar.numerator}, den: {scalar.denominator} }}",
            "i64": str(int(scalar)) + "_i64",
        }[form]
        plain = f"f64::from({converted})" if form == "f32" else repr(float(scalar))
        return [], plain, converted
    if ptr and const:
        return (
            [f"        let {var}_data = [-1_i8];"],
            f"{var}_data.as_ptr()",
            f"{var}_data.as_ptr()",
        )
    if ptr:
        kind = RUST[typ]
        return (
            [
                f"        let mut {var}_plain = 0_{kind};",
                f"        let mut {var}_result = 0_{kind};",
            ],
            f"&raw mut {var}_plain",
            f"&raw mut {var}_result",
        )
    value = (
        "1"
        if var.endswith("sig_len") or var == "gammas_len"
        else "2"
        if var.endswith("_len")
        else "0"
    )
    return [], value, value


def examples(name: str, params: list[Param], form: str, example: str) -> str:
    """Generate a separate call comparison for every exported form."""
    lists = sample_lists(example)
    if example.lstrip().startswith("&[") and any(p[1] == "int8_t" for p in params):
        lists = lists[1:]
    values = iter(lists)
    scalar_text = re.sub(r"&(?:mut )?\[[^]]*\]|&Signature::\w+", "", example)
    scalar_values = iter(
        Fraction(re.sub(r"_f(?:32|64)", "", part.strip()))
        for part in scalar_text.split(",")
        if re.fullmatch(r"[\d.eE_+ -]+(?:_f64|_f32)?", part.strip()) and part.strip()
    )
    setup, plain, converted, outputs = [], [], [], []
    for p in params:
        var, typ, ptr, const = p
        if typ != "double" or not ptr:
            scalar = next(scalar_values, Fraction(1, 2)) if typ == "double" else Fraction(0)
            lines, original, new = example_parameter(p, form, scalar)
            setup += lines
            plain.append(original)
            converted.append(new)
            continue
        size = length(name, params, var)
        width = int(size) if size.isdecimal() else 2
        if const:
            setup += example_input(var, next(values, []), width, form)
        else:
            result = "f32" if form == "f32" else "f64"
            setup += [
                f"        let mut {var}_plain = [0.0_f64; {width}];",
                f"        let mut {var}_result = [0.0_{result}; {width}];",
            ]
            outputs.append(var)
        plain.append(f"{var}_plain.as_{'ptr' if const else 'mut_ptr'}()")
        converted.append(
            f"{var}_{'input' if const else 'result'}.as_{'ptr' if const else 'mut_ptr'}()"
        )
    # Constants live outside the function so large fixed arrays do not obscure its steps.
    constants = [line for line in setup if "const VALUES_" in line]
    setup = [line for line in setup if "const VALUES_" not in line]
    constant_prefix = name.upper() + "_" + form.upper() + "_"
    setup = [line.replace("VALUES_", constant_prefix) for line in setup]
    constants = [line.replace("VALUES_", constant_prefix) for line in constants]
    lines = [
        *constants,
        "    #[test]",
        f"    fn {name}_{form}_example() {{",
        *setup,
        "        // SAFETY: generated arrays and scalar outputs have their declared sizes.",
        f"        let expected = unsafe {{ super::super::{name}({', '.join(plain)}) }};",
        "        // SAFETY: the form uses the same lengths and separate valid output buffers.",
        f"        let got = unsafe {{ {name}_{form}({', '.join(converted)}) }};",
        "        assert_eq!(got, expected);",
        "        if got == 0 {",
    ]
    for var in outputs:
        value = "<f32 as Float>::from_f64(b)" if form == "f32" else "b"
        lines += [
            f"            for (a, b) in {var}_result.iter().zip({var}_plain) {{",
            f"                assert_eq!(a.to_bits(), {value}.to_bits());",
            "            }",
        ]
    flags = [
        v
        for v, typ, ptr, const in params
        if ptr and not const and typ != "double" and v != "detail"
    ]
    lines += [f"            assert_eq!({var}_result, {var}_plain);" for var in flags]
    lines += ["        }", "    }"]
    text = "\n".join(lines) + "\n"
    return text.replace("ca_", "left_covariance_").replace("cb_", "right_covariance_")


def unsupported_reason(name: str | None, params: list[Param]) -> str:
    """Explain the exact layout constraint of an indexed function."""
    if name is None:
        return "The C binding has no flat numeric-buffer entry point under this Rust name."
    structured = [p[1] for p in params if p[1] not in RUST]
    if structured:
        return f"The C structure `{structured[0]}` needs its own typed adapter."
    if not any(p[1] == "double" for p in params):
        return "The C entry uses exact or interval values rather than real scalar buffers."
    if any(p[0] in ("work", "out_count") for p in params):
        return "The caller workspace or variable result needs a separate workspace adapter."
    return "The C fixed-array input has no declared length or registered buffer layout."


def build() -> tuple[str, str, str]:
    """Generate only indexed forms supported by the current C parameter layout."""
    decls, text = declarations()
    rows = list(csv.DictReader((ROOT / "docs/number-forms.tsv").open(), delimiter="\t"))
    code, header, notes = (
        HELPERS,
        [
            "/* @generated number forms */",
            "typedef struct rm_ratio { int64_t num; int64_t den; } rm_ratio;",
        ],
        [],
    )
    tests = '#[cfg(all(test, feature = "exact"))]\nmod examples {\nuse super::*;\n'
    for row in rows:
        if row["ratio"] not in {"-", "rounded"}:
            sys.exit(
                "an exact C result needs a checked rm_ratio output adapter: " + row["function"]
            )
        candidates = [PREFIX + row["module"] + "_" + row["function"], PREFIX + row["function"]]
        name = next((n for n in candidates if n in decls), None)
        params = decls[name] if name is not None else []
        supported = (
            name
            and any(p[1] == "double" for p in params)
            and all(p[1] in RUST for p in params)
            and not any(p[0] in ("work", "out_count") for p in params)
        )
        # Fixed C arrays and structures without a length need an explicit layout adapter.
        supported = supported and all(
            not (p[1] == "double" and p[2] and p[0] + "_len" not in {x[0] for x in params})
            or p[0] == "out"
            or (name, p[0]) in FIXED
            for p in params
        )
        for form, column in (("f32", "f32"), ("ratio", "ratio"), ("i64", "integer")):
            if row[column] == "-":
                continue
            if not supported or name is None:
                why = unsupported_reason(name, params)
                notes.append(f"| `{row['module']}::{row['function']}` | `{form}` | {why} |")
                continue
            if name + "_" + form + "(" in text:
                continue
            code += wrapper(name, params, form)
            tests += examples(name, params, form, row["example"])
            args = []
            for p in params:
                typ = rust_type(p, form).replace("*const ", "const ").replace("*mut ", "")
                ptr = "*" if p[2] else ""
                typ = typ.replace("RmRatio", "rm_ratio")
                for c, rust in RUST.items():
                    typ = re.sub(r"\b" + rust + r"\b", c, typ)
                args.append(f"{typ} {ptr}{p[0]}")
            header.extend(
                (
                    f"/* Number form of {name}. */",
                    f"int32_t {name}_{form}({', '.join(args)});",
                )
            )
    page = (
        """## Number types

The plain functions take `double`. For example, the norm of complex `[2, 0]` is `4`.
The `_f32` forms take and return `float`; `rm_algebras_cd_norm_f32` on `[2, 0]` returns `4.0f`.
They calculate through the plain function and check the result before narrowing to float.
The `_ratio` forms take `rm_ratio { num, den }` for each real input.
A denominator of zero is an error.
The index currently marks the available ratio forms as rounded.
Real results stay `double`; property flags and counts keep their original integer types.
For example, `rm_algebras_cd_norm_ratio` on `[{2,1}, {0,1}]` returns `4.0`.
The `_i64` forms take `int64_t` real inputs and return the same output as `_ratio`:
`rm_algebras_cd_norm_i64` on `[2, 0]` returns `4.0`.
C silently converts an integer to double, including integers above 2^53;
these forms check the integer
before conversion. The integer 2^53 + 1 is an error.
Every `int32_t` fits an `_i64` input without loss.
Caller-owned buffers need no allocation. Conversion buffers hold at most 4096
components per argument;
a larger buffer is refused. A result outside the finite float range is an error
and leaves outputs unchanged.
<!-- example -->
```c
int8_t signature[] = {-1};
float single_input[] = {2.0f, 0.5f};
rm_ratio ratio_input[] = {{2, 1}, {1, 2}};
int64_t integer_input[] = {2, 0};
float single_norm = 0.0f;
double ratio_norm = 0.0, integer_norm = 0.0;
if (rm_algebras_cd_norm_f32(signature, 1, single_input, 2, &single_norm, NULL) ||
    rm_algebras_cd_norm_ratio(signature, 1, ratio_input, 2, &ratio_norm, NULL) ||
    rm_algebras_cd_norm_i64(signature, 1, integer_input, 2, &integer_norm, NULL)) abort();
printf("f32=%.2f ratio=%.2f i64=%.2f\\n", (double)single_norm, ratio_norm, integer_norm);
```

```text
f32=4.25 ratio=4.25 i64=4.00
```

Forms marked `-` in the shared index are absent here too. The remaining layout exceptions are below.

| Function | Form | Reason |
| --- | --- | --- |
"""
        + "\n".join(notes)
        + "\n"
    )
    code += tests + "}\n"
    return code, "\n".join(header) + "\n", page


def main() -> None:
    """Write or check deterministic generated files and the page section."""
    code, header, page = build()
    result = subprocess.run(
        ["/usr/bin/env", "rustfmt", "--edition", "2024", "--emit", "stdout"],
        input=code,
        text=True,
        capture_output=True,
        check=True,
    )
    outputs = {
        ROOT / "capi/src/number_forms.rs": result.stdout,
        ROOT / "capi/include/number_forms.inc": header,
        ROOT
        / "capi/README.md": "<!-- @generated by tools/gen_c_number_forms.py -->\n# C library\n\n"
        + page,
    }
    path = ROOT / "docs/c-api.md"
    text = path.read_text()
    section = "<!-- number types: begin -->\n" + page + "<!-- number types: end -->"
    if "<!-- number types: begin -->" in text:
        text = re.sub(
            r"<!-- number types: begin -->.*?<!-- number types: end -->",
            lambda _match: section,
            text,
            count=1,
            flags=re.DOTALL,
        )
    elif "## Number types\n" in text:
        text = re.sub(
            r"^## Number types\n.*?(?=^## |\Z)",
            lambda _match: section + "\n\n",
            text,
            count=1,
            flags=re.MULTILINE | re.DOTALL,
        )
    else:
        text = text.replace("## Accuracy\n", section + "\n\n## Accuracy\n", 1)
    outputs[path] = text.rstrip() + "\n"
    bad = []
    for path, value in outputs.items():
        if "--check" in sys.argv:
            if not path.exists() or path.read_text() != value:
                bad.append(str(path.relative_to(ROOT)))
        else:
            path.write_text(value)
    if bad:
        sys.exit("not current: " + ", ".join(bad))


if __name__ == "__main__":
    main()
