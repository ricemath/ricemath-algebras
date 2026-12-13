"""Build README.md, the runner crate and the test module. Usage: gen_readme.py run|build ROOT"""
import pathlib, re, subprocess, sys

ROOT = pathlib.Path(sys.argv[2]).resolve()
B = "https://github.com/ricemath/ricemath-algebras/blob/main/"
sys.path.insert(0, str(ROOT / "tools"))
import check_pages as cp

fm = (ROOT / "docs/pages/functions.md").read_text()
old = subprocess.run(["git", "show", "HEAD~1:README.md"], cwd=ROOT, capture_output=True, text=True).stdout
if "## Other languages" not in old:
    old = subprocess.run(["git", "show", "HEAD:README.md"], cwd=ROOT, capture_output=True, text=True).stdout
src = "".join(p.read_text() for p in sorted((ROOT / "src").glob("*.rs")))

FM = {}
for m in re.finditer(r"^### `?(\w+)`?\n(.*?)(?=^#{2,3} |\Z|^---)", fm, re.M | re.S):
    name, body = m.group(1), m.group(2)

    def field(label, body=body):
        f = re.search(r"^\*\*" + re.escape(label) + r"\*\*\s*(.*?)(?=\n\n\*\*|\n\n#|\Z)", body, re.M | re.S)
        return f.group(1).strip() if f else None

    FM[name] = dict(plain=cp.PLAIN.search(body).group(0).strip(), result=field("Result:"),
                    fails=field("It fails when:"), method=field("Method:"))

ACC = {}
for line in old.splitlines():
    c = [x.strip() for x in line.strip().strip("|").split("|")]
    if line.startswith("| `") and len(c) == 6:
        ACC[c[0].strip("`")] = (c[3], c[4], c[5])

MODS = {}
for f in sorted((ROOT / "src").glob("*.rs")):
    for n in re.findall(r"^pub fn (\w+)", f.read_text(), re.M):
        MODS[n] = f.stem
ROOTFN = cp.root_functions((ROOT / "src/lib.rs").read_text())


def signature(name):
    m = re.search(r"^pub fn " + name + r"\b(.*?)\{\s*$", src, re.M | re.S)
    text = re.sub(r"\s+", " ", m.group(1)).strip()
    text = text.replace("( ", "(").replace(", )", ")").replace(",)", ")")
    return "pub fn " + name + text


def params(sig):
    inner = re.search(r"\((.*)\) ->", sig).group(1)
    out, depth, cur = [], 0, ""
    for ch in inner:
        if ch in "[<(":
            depth += 1
        if ch in "]>)":
            depth -= 1
        if ch == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += ch
    if cur.strip():
        out.append(cur.strip())
    return [tuple(x.split(": ", 1)) for x in out]


N1 = "1 (none)"


def meta(fn, p, t):
    ang = fn in ("dual_sin", "dual_cos", "dual_tan", "sin", "cos")
    if p == "sig":
        return N1, "The algebra.", "0 to 6 doublings. Then n = `sig.dim()` is 1 to 64."
    if p == "out" and fn.endswith("_mul_matrix"):
        return N1, "Room for the matrix.", "At least n * n values, with n = `sig.dim()`."
    if p == "out" and fn == "two_term_zero_divisors":
        return "none", "Room for the pairs. Each pair is `[i, j, s, k, l, t]`.", "Any length, also 0. A short slice keeps the first pairs only."
    if p == "out":
        return N1, "Room for the answer.", "At least n values, with n = `sig.dim()`. The function writes the first n."
    if p in ("i", "j"):
        return "none", "The number of a basic block.", "From 0 up to `sig.dim() - 1`."
    if p in ("u", "v"):
        return N1, "A vector of 7 coefficients, in the order e1 to e7.", "All finite."
    if p == "rho":
        return N1, "The radius.", "Finite and 0 or more."
    if p == "phi":
        return "1 (hyperbolic angle)", "The hyperbolic angle, also called rapidity.", "Finite."
    if p == "p":
        if fn == "from_null_basis":
            return N1, "The two null coordinates `[p0, p1]`.", "Both finite."
        return N1, "The power.", "Finite."
    if p == "q":
        return N1, "A split quaternion, 4 coefficients.", "All finite."
    if p == "m":
        return N1, "A 2 by 2 real matrix, 4 entries in row order `[m00, m01, m10, m11]`.", "All finite."
    if p == "z" and ("[T; 2]" in t or "[S; 2]" in t):
        lim = {"split_polar": "Finite, with `z0 > abs(z1)`.", "split_sqrt": "Finite, with `z0 >= abs(z1)`."}.get(fn, "Both finite.")
        return N1, "A split-complex number `[z0, z1]`.", lim
    if p == "x" and "[T; 2]" in t:
        dom = {"dual_sqrt": "value > 0", "dual_powf": "value > 0", "dual_asin": "abs(value) < 1",
               "dual_acos": "abs(value) < 1", "dual_acosh": "value > 1", "dual_atanh": "abs(value) < 1",
               "dual_ln_1p": "value > -1"}.get(fn)
        lim = "Both finite" + (f", and {dom}." if dom else ".")
        return ("rad for the value" if ang else N1), "A dual number `[value, slope]`.", lim
    return ("rad for the real part" if ang else N1), "An element.", "Exactly n = `sig.dim()` finite coefficients."


H = {}


def add(name, plain, result, fails, method):
    H[name] = dict(plain="**In plain words:** " + plain, result=result, fails=fails, method=method)


SIGBAD = "an input has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`)."
for nm, what, meth in [
    ("moufang_left", "left", "`z (x (z y)) - ((z x) z) y`"),
    ("moufang_right", "right", "`((y z) x) z - y (z (x z))`"),
    ("moufang_middle", "middle", "`(z x)(y z) - (z (x y)) z`"),
]:
    add(nm, f"Measures how far three elements are from the {what} Moufang rule. The answer is zero when the rule holds. Use it to test octonions and other algebras that are not associative.",
        "The defect of the identity, written into `out`.", SIGBAD,
        f"Computes both sides of the {what} Moufang identity with checked products and subtracts them: {meth}.")
for nm, what, dom, meth in [
    ("dual_asin", "inverse sine", "The value must be between -1 and 1, and not equal to either.", "the slope of the inverse sine is one over the square root of one minus the value squared"),
    ("dual_acos", "inverse cosine", "The value must be between -1 and 1, and not equal to either.", "the slope of the inverse cosine is minus one over the square root of one minus the value squared"),
    ("dual_asinh", "inverse hyperbolic sine", "", "the slope of the inverse hyperbolic sine is one over the square root of the value squared plus one"),
    ("dual_acosh", "inverse hyperbolic cosine", "The value must be greater than 1.", "the slope of the inverse hyperbolic cosine is one over the square root of the value squared minus one"),
    ("dual_atanh", "inverse hyperbolic tangent", "The value must be between -1 and 1, and not equal to either.", "the slope of the inverse hyperbolic tangent is one over one minus the value squared"),
    ("dual_exp_m1", "exponential minus one", "", "the slope of the exponential is the exponential"),
    ("dual_ln_1p", "logarithm of one plus the value", "The value must be greater than -1.", "the slope of the logarithm of one plus the value is one over one plus the value"),
]:
    add(nm, f"Gives the {what} of a number and its slope. Use it when you need the {what} and its derivative in one call." + (" " + dom if dom else ""),
        "A dual number `[f(value), f'(value) * slope]`.",
        "an input is NaN or infinity (`InvalidInput`); the value is outside its domain, or a step gives no finite number (`NoValue`).",
        f"Uses the rule that {meth}.")
for nm, w in [("sin", "sine"), ("cos", "cosine"), ("sinh", "hyperbolic sine"), ("cosh", "hyperbolic cosine")]:
    add(nm, f"Gives the {w} of an element. Use it when the argument is a quaternion, an octonion or another element, not a plain number.",
        "The " + w + ", written into `out`.",
        "`a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a step gives no finite number (`NoValue`).",
        "Splits the element into its real part and its vector part, and applies the addition formula for the " + w + " with the norm of the vector part.")
for nm, w, d, meth in [("split_sqrt", "square root", " `z0` must be at least `abs(z1)`.", "Takes the square root in the null basis, part by part, and converts back."),
                       ("split_sin", "sine", "", "Uses the circular addition formula with the hyperbolic functions of the second part."),
                       ("split_cos", "cosine", "", "Uses the circular addition formula with the hyperbolic functions of the second part.")]:
    add(nm, f"Gives the {w} of a split-complex number.{d} Use it for functions of split-complex numbers.",
        f"The {w} as `[r0, r1]`.",
        "an input is NaN or infinity (`InvalidInput`); " + ("`z0` is less than `abs(z1)`, or " if nm == "split_sqrt" else "") + "a step gives no finite number (`NoValue`).",
        meth)
add("two_term_zero_divisors", "Finds pairs of two-term elements whose product is zero. A zero divisor is a nonzero element that gives zero when you multiply it by another nonzero element. Use it to study sedenions and split algebras.",
    "The total number of pairs, as `usize`. The function writes each pair as `[i, j, s, k, l, t]`, which stands for `(e_i + s e_j)(e_k + t e_l) = 0`, with `i < j`, `k < l` and signs `s`, `t` of 1 or -1. It writes only as many pairs as `out` has room for, and it still counts all of them.",
    "none. This function returns no `Error`.",
    "Tries each pair of two-term elements in the order `i, j, s, k, l, t` and tests the product with exact sign arithmetic. It searches only two-term elements, not every possible zero divisor.")
add("is_zero_divisor_pair", "Tells you if two nonzero elements multiply to zero. Use it to check a candidate pair of zero divisors.",
    "`true` if the product `a b` is zero. It is `false` when `a` or `b` is zero.",
    "`a` or `b` has the wrong length or holds NaN or infinity (`InvalidInput`, the message names `a` first, then `b`); a product or sum gets too big for the type (`NoValue`).",
    "Multiplies `a` and `b` with checked arithmetic and tests each coefficient for exact zero.")
FM.update(H)

E = {}


def e(name, imports, body):
    E[name] = (imports, body)


e("basis_product", "Signature, basis_product", ['let (sign, index) = basis_product(&Signature::QUATERNION, 1, 2)?; // i j', 'println!("sign = {sign}, index = {index}");'])
e("mul", "Signature, mul", ["let sig = Signature::QUATERNION;", "let i = [0_i64, 1, 0, 0];", "let j = [0_i64, 0, 1, 0];", "let mut out = [0_i64; 4];", "mul(&sig, &i, &j, &mut out)?;", 'println!("{out:?}");'])
e("conj", "Signature, conj", ["let a = [1_i64, 2, 3, 4];", "let mut out = [0_i64; 4];", "conj(&Signature::QUATERNION, &a, &mut out)?;", 'println!("{out:?}");'])
e("norm", "Signature, norm", ["let a = [1_i64, 2, 3, 4];", 'println!("{}", norm(&Signature::QUATERNION, &a)?);'])
e("inverse", "Signature, inverse", ["let a = [1.0_f64, 2.0, 2.0, 4.0];", "let mut out = [0.0_f64; 4];", "inverse(&Signature::QUATERNION, &a, &mut out)?;", 'println!("{out:?}");'])
for nm in ("div_right", "div_left"):
    e(nm, f"Signature, {nm}", ["let a = [1.0_f64, 2.0, 0.0, 0.0];", "let b = [0.0_f64, 1.0, 0.0, 0.0];", "let mut out = [0.0_f64; 4];", f"{nm}(&Signature::QUATERNION, &a, &b, &mut out)?;", 'println!("{out:?}");'])
e("commutator", "Signature, commutator", ["let i = [0_i64, 1, 0, 0];", "let j = [0_i64, 0, 1, 0];", "let mut out = [0_i64; 4];", "commutator(&Signature::QUATERNION, &i, &j, &mut out)?;", 'println!("{out:?}");'])
e("associator", "Signature, associator", ["let a = [0_i64, 1, 0, 0, 0, 0, 0, 0];", "let b = [0_i64, 0, 1, 0, 0, 0, 0, 0];", "let c = [0_i64, 0, 0, 0, 1, 0, 0, 0];", "let mut out = [0_i64; 8];", "associator(&Signature::OCTONION, &a, &b, &c, &mut out)?;", 'println!("{out:?}");'])
for nm in ["is_commutative", "is_associative", "is_alternative", "is_flexible", "is_composition"]:
    e(nm, f"Signature, {nm}", [f'println!("quaternion: {{}}", {nm}(&Signature::QUATERNION));', f'println!("octonion: {{}}", {nm}(&Signature::OCTONION));'])
e("exp", "Signature, exp", ["let a = [0.0_f64, core::f64::consts::FRAC_PI_2, 0.0, 0.0]; // pi/2 along i", "let mut out = [0.0_f64; 4];", "exp(&Signature::QUATERNION, &a, &mut out)?;", 'println!("{out:?}");'])
e("ln", "Signature, ln", ["let a = [1.0_f64, 1.0, 0.0, 0.0];", "let mut out = [0.0_f64; 4];", "ln(&Signature::QUATERNION, &a, &mut out)?;", 'println!("{out:?}");'])
e("powf", "Signature, powf", ["let a = [1.0_f64, 1.0, 0.0, 0.0];", "let mut out = [0.0_f64; 4];", "powf(&Signature::QUATERNION, &a, 2.0, &mut out)?;", 'println!("{out:?}");'])
e("split_polar", "split_polar", ["let z = [2.0_f64, 1.0];", 'println!("{:?}", split_polar(&z)?);'])
e("split_from_polar", "split_from_polar", ['println!("{:?}", split_from_polar(3.0_f64.sqrt(), 0.5)?);'])
e("to_null_basis", "to_null_basis", ["let z = [3_i64, 1];", 'println!("{:?}", to_null_basis(&z)?);'])
e("from_null_basis", "from_null_basis", ["let p = [4.0_f64, 2.0];", 'println!("{:?}", from_null_basis(&p)?);'])
e("split_quaternion_to_matrix", "split_quaternion_to_matrix", ["let q = [1_i64, 2, 3, 4];", 'println!("{:?}", split_quaternion_to_matrix(&q)?);'])
e("split_quaternion_from_matrix", "split_quaternion_from_matrix", ["let m = [5.0_f64, 5.0, 1.0, -3.0];", 'println!("{:?}", split_quaternion_from_matrix(&m)?);'])
e("split_quaternion_kind", "split_quaternion_kind", ["let q = [1_i64, 2, 3, 4];", 'println!("{}", split_quaternion_kind(&q)?);'])
for nm, v, p in [("dual_sin", "[0.5_f64, 1.0]", None), ("dual_cos", "[0.5_f64, 1.0]", None), ("dual_tan", "[0.5_f64, 1.0]", None),
                 ("dual_sinh", "[0.5_f64, 1.0]", None), ("dual_cosh", "[0.5_f64, 1.0]", None), ("dual_tanh", "[0.5_f64, 1.0]", None),
                 ("dual_atan", "[0.5_f64, 1.0]", None), ("dual_sqrt", "[4.0_f64, 1.0]", None), ("dual_powf", "[2.0_f64, 1.0]", "3.0"),
                 ("dual_asin", "[0.5_f64, 1.0]", None), ("dual_acos", "[0.5_f64, 1.0]", None), ("dual_asinh", "[0.5_f64, 1.0]", None),
                 ("dual_acosh", "[2.0_f64, 1.0]", None), ("dual_atanh", "[0.5_f64, 1.0]", None), ("dual_exp_m1", "[0.5_f64, 1.0]", None),
                 ("dual_ln_1p", "[0.5_f64, 1.0]", None)]:
    call = f"{nm}(&x, {p})?" if p else f"{nm}(&x)?"
    imp = nm if nm in ROOTFN else f"dual::{nm}"
    e(nm, imp, [f"let x = {v}; // value, slope", f'println!("{{:?}}", {call});'])
e("left_mul_matrix", "Signature, left_mul_matrix", ["let i = [0_i64, 1, 0, 0];", "let mut out = [0_i64; 16];", "left_mul_matrix(&Signature::QUATERNION, &i, &mut out)?;", 'println!("{out:?}");'])
e("right_mul_matrix", "Signature, right_mul_matrix", ["let i = [0_i64, 1, 0, 0];", "let mut out = [0_i64; 16];", "right_mul_matrix(&Signature::QUATERNION, &i, &mut out)?;", 'println!("{out:?}");'])
e("cross7", "cross7", ["let u = [1_i64, 0, 0, 0, 0, 0, 0];", "let v = [0_i64, 1, 0, 0, 0, 0, 0];", 'println!("{:?}", cross7(&u, &v)?);'])
for nm in ["moufang_left", "moufang_right", "moufang_middle"]:
    e(nm, f"Signature, division::{nm}", ["let x = [0_i64, 1, 0, 0, 0, 0, 0, 0];", "let y = [0_i64, 0, 1, 0, 0, 0, 0, 0];", "let z = [1_i64, 1, 0, 0, 0, 0, 0, 0];", "let mut out = [0_i64; 8];", f"{nm}(&Signature::OCTONION, &x, &y, &z, &mut out)?;", 'println!("{out:?}");'])
for nm in ["sin", "cos", "sinh", "cosh"]:
    e(nm, f"Signature, exp_log::{nm}", ["let a = [0.5_f64, 1.0, 0.0, 0.0];", "let mut out = [0.0_f64; 4];", f"{nm}(&Signature::QUATERNION, &a, &mut out)?;", 'println!("{out:?}");'])
e("split_sqrt", "split_complex::split_sqrt", ["let z = [5.0_f64, 3.0];", 'println!("{:?}", split_sqrt(&z)?);'])
e("split_sin", "split_complex::split_sin", ["let z = [0.5_f64, 0.25];", 'println!("{:?}", split_sin(&z)?);'])
e("split_cos", "split_complex::split_cos", ["let z = [0.5_f64, 0.25];", 'println!("{:?}", split_cos(&z)?);'])
e("two_term_zero_divisors", "Signature, matrix::two_term_zero_divisors", ["let mut pairs = [[0_i8; 6]; 4];", "let count = two_term_zero_divisors(&Signature::SPLIT_COMPLEX, &mut pairs);", 'println!("count = {count}");', 'println!("first pair = {:?}", pairs[0]);'])
e("is_zero_divisor_pair", "Signature, matrix::is_zero_divisor_pair", ["let a = [1_i64, 1];", "let b = [1_i64, -1];", 'println!("{}", is_zero_divisor_pair(&Signature::SPLIT_COMPLEX, &a, &b)?);'])

QS1 = ["use ricemath_algebras::{Signature, mul, norm};", "", "fn main() -> Result<(), ricemath_algebras::Error> {",
       "    let sig = Signature::QUATERNION;", "    let i = [0_i64, 1, 0, 0];", "    let j = [0_i64, 0, 1, 0];", "    let mut product = [0_i64; 4];",
       "    mul(&sig, &i, &j, &mut product)?; // i j = k", '    println!("i j = {product:?}");',
       '    println!("norm = {}", norm(&sig, &product)?);',
       "    // A split-complex number can have norm 0 and not be zero.",
       '    println!("null element norm = {}", norm(&Signature::SPLIT_COMPLEX, &[1_i64, 1])?);', "    Ok(())", "}"]
QS2 = ["use ricemath_algebras::{Signature, norm};", "", "fn main() {", "    let sig = Signature::QUATERNION;",
       "    let too_short = [1_i64, 2, 3]; // A quaternion has 4 parts.", "    match norm(&sig, &too_short) {",
       '        Ok(value) => println!("norm = {value}"),', '        Err(error) => println!("error: {error}"),', "    }", "}"]
GROUPS = [("Products and norms", ["basis_product", "mul", "conj", "norm"]),
          ("Division and algebra tests", ["inverse", "div_right", "div_left", "commutator", "associator", "moufang_left", "moufang_right", "moufang_middle", "is_commutative", "is_associative", "is_alternative", "is_flexible", "is_composition"]),
          ("Exponentials, logarithms and powers", ["exp", "ln", "powf", "sin", "cos", "sinh", "cosh"]),
          ("Split-complex numbers", ["split_polar", "split_from_polar", "to_null_basis", "from_null_basis", "split_sqrt", "split_sin", "split_cos"]),
          ("Split quaternions", ["split_quaternion_to_matrix", "split_quaternion_from_matrix", "split_quaternion_kind"]),
          ("Dual numbers and derivatives", ["dual_sin", "dual_cos", "dual_tan", "dual_sinh", "dual_cosh", "dual_tanh", "dual_atan", "dual_sqrt", "dual_powf", "dual_asin", "dual_acos", "dual_asinh", "dual_acosh", "dual_atanh", "dual_exp_m1", "dual_ln_1p"]),
          ("Matrices, cross product and zero divisors", ["left_mul_matrix", "right_mul_matrix", "cross7", "two_term_zero_divisors", "is_zero_divisor_pair"])]
FLAT = [n for _, ns in GROUPS for n in ns]
assert sorted(FLAT) == sorted(E.keys()), set(FLAT) ^ set(E)
assert len(FLAT) == 55
EXORDER = ["quick_start_1", "quick_start_2"] + FLAT


def body_lines(name):
    imports, body = E[name]
    return [f"use ricemath_algebras::{{{imports}}};"] + body + (["Ok(())"] if fallible(name) else [])


def fallible(name):
    return any("?" in line for line in E[name][1])


UNW = {True: ".unwrap()", False: ""}


def runner():
    out = ["#![allow(unused)]", "use ricemath_algebras::Error;"]
    for n in FLAT:
        out.append(f"fn ex_{n}() -> Result<(), Error> {{" if fallible(n) else f"fn ex_{n}() {{")
        out += ["    " + line for line in body_lines(n)]
        out.append("}")
    out.append("mod qs1 {\n" + "\n".join(QS1) + "\npub fn go() { main().unwrap(); }\n}\nmod qs2 {\n" + "\n".join(QS2) + "\npub fn go() { main(); }\n}")
    out.append("fn main() {")
    out.append('    println!("=== quick_start_1"); qs1::go();')
    out.append('    println!("=== quick_start_2"); qs2::go();')
    for n in FLAT:
        out.append(f'    println!("=== {n}"); ex_{n}(){UNW[fallible(n)]};')
    out.append("}")
    return "\n".join(out)


if sys.argv[1] == "run":
    d = pathlib.Path("/tmp/runner")
    (d / "src").mkdir(parents=True, exist_ok=True)
    (d / "Cargo.toml").write_text(f'[package]\nname="runner"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nricemath-algebras={{path="{ROOT}"}}\n')
    (d / "src/main.rs").write_text(runner())
    if (ROOT / "Cargo.lock").exists():
        (d / "Cargo.lock").write_text((ROOT / "Cargo.lock").read_text())
    r = subprocess.run(["cargo", "run", "--offline", "-q"], cwd=d, capture_output=True, text=True)
    print(r.stderr[-3000:])
    (d / "out.txt").write_text(r.stdout)
    print(r.stdout[:800])
    sys.exit(0)

raw = pathlib.Path("/tmp/runner/out.txt").read_text()
OUT = {}
for part in raw.split("=== ")[1:]:
    k, _, v = part.partition("\n")
    OUT[k] = v.rstrip("\n")
assert set(OUT) == set(EXORDER), set(OUT) ^ set(EXORDER)


def row(c):
    return "| " + " | ".join(c) + " |"


def fn_section(n):
    sig = signature(n)
    d = FM[n]
    gen = "S" if "<S:" in sig else ("T" if "<T:" in sig else None)
    lines = [f"### `{n}`", "", "- " + d["plain"]]
    mod = MODS[n]
    where = "" if n in ROOTFN else f" Import it from the `{mod}` module: `ricemath_algebras::{mod}::{n}`."
    gtxt = {"S": " `S` is `i64`, `f32` or `f64`.", "T": " `T` is `f32` or `f64`.", None: ""}[gen]
    lines.append("- **Call:**" + gtxt + where)
    lines += ["", "  ```rust,ignore", "  " + sig, "  ```", "", "- **Inputs:**", "", "  " + row(["Name", "Type", "Unit", "Meaning", "Limits"]), "  |---|---|---|---|---|"]
    for p, t in params(sig):
        u, mn, lim = meta(n, p, t)
        lines.append("  " + row([f"`{p}`", f"`{t}`".replace("|", "\\|"), u, mn, lim]))
    lines.append("")
    ret = re.search(r"-> (.*)$", sig).group(1).strip()
    lines.append(f"- **Result:** `{ret}`. The unit is 1 (none), except where the text says rad. {d['result']}")
    if n == "basis_product":
        lines.append("  The first value is the sign: 1, -1 or 0. The second value is the number of the result block.")
    if n == "split_quaternion_kind":
        lines.append("  The code is `1` for elliptic, `0` for parabolic and `-1` for hyperbolic. It comes from the sign of the vector norm.")
    fails = d["fails"]
    fix = "" if fails.startswith("none") else " To fix it, change the input that the message names and call again."
    lines.append(f"- **Errors:** The function can give `Error` in these cases: {fails}{fix}")
    lines.append("- **Example:** This call uses realistic values. It prints the text below the code.")
    lines += ["", "  ```rust"] + ["  " + line for line in body_lines(n)] + ["  ```", "", "  ```text"] + ["  " + line for line in OUT[n].splitlines()] + ["  ```", ""]
    lines.append("- **Method:** " + d["method"])
    if n == "basis_product":
        lines.append("- **About `Signature`:** It picks the algebra. Use a named constant (`REAL`, `COMPLEX`, `QUATERNION`, `OCTONION`, `SEDENION`, `SPLIT_COMPLEX`, `DUAL`, `SPLIT_QUATERNION`, `SPLIT_OCTONION`) or make one with `Signature::new(&gammas)` or `Signature::standard(levels)`. It has no public field. `gammas()`, `levels()` and `dim()` read it. `MAX_LEVELS` is 6 and `MAX_DIM` is 64.")
        lines.append("- **About `Error`:** It is a non-exhaustive enum. The variant `InvalidInput { name, reason }` has two fields: `name` is the input that failed and `reason` says why. The variant `NoValue { reason }` has one field, `reason`. Both print with `{}`.")
    if n in ACC:
        ex_, f64_, f32_ = ACC[n]

        def fmt(x):
            return "no measurement" if x in ("—", "-") else x.replace(" / ", " of at most ")

        lines.append(f"- **Accuracy:** exact rows equal to the reference: {ex_ if ex_ not in ('—', '-') else 'not applicable'}. Largest `f64` error: {fmt(f64_)}. Largest `f32` error: {fmt(f32_)}. The unit is `epsilon * scale` (see Accuracy).")
    lines.append("")
    return "\n".join(lines)


def first_sentence(n):
    p = FM[n]["plain"].replace("**In plain words:** ", "")
    return re.split(r"(?<=\.) ", p)[0]


ACCURACY = """## Accuracy

The library was compared with independent values from exact arithmetic and from 60-digit and 90-digit calculations. The check covers all 55 functions.

- It replays 1,453 integer rows (1,249 equal the reference value, 204 give an expected error), 1,244 `f32` rows and 1,255 `f64` rows (313 expected errors each).
- The first 36 functions have 1,387 integer rows (1,195 equal, 192 expected errors), 971 `f32` rows and 982 `f64` rows (242 expected errors each).
- The reference values come from exact fraction arithmetic and from the Python package mpmath at 60 digits. 70 integer rows also have a second value from sympy or Python complex numbers where that is possible.
- A second, independent set of checks uses other basis rules, identities and 90-digit methods. The library tests also check algebra identities.
- More tables give extra integer and float rows for the 19 functions that came later. The report replays these rows too.

A float component passes when `abs(result - reference) <= k * epsilon * scale`. Each row has its own scale and factor `k`.
The largest errors are 1.279 (`f32`) and 1.898 (`f64`), in units of `epsilon * scale`.
These numbers are measurements of the test rows. They are not a bound for all inputs.

- [The validation report](""" + B + """docs/validation-report.json) lists every measurement.
- [examples/validation_report.rs](""" + B + """examples/validation_report.rs) shows the replay details. One documented exception is a matrix row with the smallest `i64`.
- [tools/gate.sh](""" + B + """tools/gate.sh) checks the report, tests both feature modes and builds the documentation.
"""


def build_readme():
    L = ["# ricemath-algebras", "", cp.LANGUAGES, ""]
    m = re.search(r"^## In plain words\n\n(.*?)(?=\n## )", fm, re.M | re.S)
    L += [m.group(1).strip(), ""]
    L += ["- `no_std` support: the `std` feature is on by default and is optional.",
          "- No allocation and no unsafe code.",
          "- Coefficient types: checked `i64`, `f32` and `f64`.",
          "- Elementary functions use `libm`, so a function gives the same bits on every platform.",
          "- All coefficients are dimensionless (unit `1`). Angles are in radians (`rad`).", ""]
    L += ["## Install", "", "Run this command in your project:", "", "```sh", "cargo add ricemath-algebras", "```", "",
          "Or add this line to the `[dependencies]` section of your Cargo.toml:", "", "```toml", 'ricemath-algebras = "0.1"', "```", "",
          "- The newest release is 0.1.1.",
          "- It needs Rust 1.85 or later (edition 2024).",
          "- It works on every platform that Rust supports. It has no operating system code.",
          "- For `no_std`, add `default-features = false` to the dependency.",
          "- Import line: `use ricemath_algebras::{Signature, mul, norm};`. Functions that are not at the crate root have a module path, for example `ricemath_algebras::dual::dual_asin`.", "",
          "### Other languages", "",
          "The same functions exist in other languages. Each page has its own install steps.", "",
          "- Python: PyPI package `pyrmathalgebras`, release 0.1.1. See [docs/python.md](" + B + "docs/python.md).",
          "- JavaScript and TypeScript: npm package `@ricemath/algebras`, release 0.1.1 (Node 22 or later). See [docs/wasm.md](" + B + "docs/wasm.md).",
          "- Go: no release yet, so `go get` does not work yet. Build it from a checkout with `cd go` and `go build ./...`. See [docs/go.md](" + B + "docs/go.md).",
          "- C: in this repository, in no package registry. Build it from a checkout. See [docs/c-api.md](" + B + "docs/c-api.md).",
          "- Perl: in this repository, in no package registry. Build it from a checkout. See [docs/perl.md](" + B + "docs/perl.md).",
          "- MATLAB and Octave: in this repository, in no package registry. Build it from a checkout. See [docs/matlab.md](" + B + "docs/matlab.md).",
          "- Excel: in this repository, in no package registry. Build it from a checkout. See [docs/excel.md](" + B + "docs/excel.md) and [docs/excel-xll.md](" + B + "docs/excel-xll.md).", ""]
    L += ["## Quick start", "", "This program multiplies two quaternion units and finds the norm of the product. It also shows that a split-complex number can have norm 0:", "",
          "```rust"] + QS1 + ["```", "", "It prints:", "", "```text", OUT["quick_start_1"], "```", "",
          "This program gives an error. The element has 3 parts, but a quaternion needs 4:", "", "```rust"] + QS2 + ["```", "", "It prints:", "", "```text", OUT["quick_start_2"], "```", ""]
    L += ["## Functions", "",
          "The crate has 55 public functions. The first 36 are at the crate root. The other 19 have a module path in their section.", "",
          "- `sig` selects the algebra. An element has `n = sig.dim()` coefficients in basis order. The real coefficient is first.",
          "- Functions with an `out` argument write the result there. They return `Result<(), Error>`.",
          "- Other numeric functions return `Result<value, Error>`.",
          "- The five property predicates take only `sig`. They return `bool` directly.",
          "- `n = sig.dim()` is at most 64, with at most six gammas in {-1, 0, 1}.",
          "- Element slices have n coefficients. Element outputs hold at least n values.",
          "- Float inputs must be finite.",
          "- Dual functions return `[f(a), b f'(a)]`. Their real domains also apply (`tan` excludes poles).",
          "- The logarithm domain excludes zero and negative reals. Let `q = N(v)` and `t = sqrt(abs(q))`. Then `ln` requires `r > t` for q < 0 and `r > 0` for q = 0.", "",
          "Guides for common tasks:", ""]
    for line in old.splitlines():
        if line.startswith("- [") and "(docs/guide/" in line:
            L.append(line.replace("](docs/", "](" + B + "docs/"))
    L += ["", "Start at the [guide index and “Which function do I need?” map](" + B + "docs/guide/index.md).", "", "### Index", "",
          "| Function | What it does |", "|---|---|"]
    for n in FLAT:
        L.append(f"| [`{n}`](#{n}) | {first_sentence(n)} |")
    L.append("")
    for g, ns in GROUPS:
        L += [f"**{g}**", ""]
        for n in ns:
            L.append(fn_section(n))
    L += ["## Errors", "",
          "`Error` is a non-exhaustive enum with two variants:", "",
          "- `InvalidInput { name, reason }`: an invalid signature, basis index, element length, output capacity, or nonfinite float input. A negative `rho` in `split_from_polar` also gives this variant. The functions check inputs in argument order.",
          "- `NoValue { reason }`: an integer overflow, a nonfinite arithmetic result, or an operation outside its mathematical domain. Examples are a zero-norm inverse, a split polar form outside the right sector, and `dual_sqrt` or `dual_powf` with a nonpositive real part.", "",
          "For `ln`, zero and negative real elements have no value. With a negative vector norm, the real part must be larger than the vector magnitude. With a zero vector norm, the real part must be positive. `powf` has the same limits.",
          "Checked arithmetic can reject an intermediate value that overflows, even if a different order of operations would fit.",
          "After an error, do not use the contents of the output.", "",
          "## Number types", "",
          "`Signature` supports up to `MAX_LEVELS = 6` doublings (`MAX_DIM = 64`). Each gamma is in `{-1, 0, 1}`.",
          "Use a named signature such as `QUATERNION`, `OCTONION`, `SPLIT_COMPLEX` or `DUAL`, or make one with `Signature::new`.", "",
          "`Scalar` supports checked `i64`, `f32` and `f64`. `Float` supports `f32` and `f64`. Division, elementary functions and conversions that need halves use `Float`.",
          "Calculations use the caller type, including the `libm` f32 entry points.",
          "`ln` converts `core::f64::consts::LN_2` to the caller type before it multiplies. `powf` has the same step.",
          "No current formula uses published f64 approximation coefficients that need promoted evaluation.",
          "Promotion is necessary only for a formula that identifies such coefficients, not for every elementary function.", "",
          "Select the float precision with typed inputs such as `[0.0_f32; 2]` or `[0.0_f64; 2]`.",
          "Dual arrays store `[a, b]`. The result is `[f(a), b f'(a)]`. Use `b = 1` to get the derivative itself.",
          "Element slices must have exactly `sig.dim()` coefficients. Output slices must hold at least that many values, or `n*n` values for multiplication matrices.",
          "Fixed-array functions use the lengths in their signatures.", "",
          "The crate allocates nothing and forbids unsafe code. It uses `libm` through `Float` for elementary functions.", "",
          ACCURACY,
          "## Sources", "",
          "The code is new. It follows the mathematics of the Cayley-Dickson construction. No code of another algebra library was read, copied or ported.",
          "The test values come from the Python packages mpmath, numpy and sympy. Their documentation was used. The authors did not read their source code.",
          "The books and papers that the function records cite are R. D. Schafer, *An Introduction to Nonassociative Algebras*, and J. C. Baez, *The Octonions*, *Bulletin of the AMS* (2002).",
          "The table of citations, with what was read for each, is in [PROVENANCE.md](" + B + "PROVENANCE.md). Where that table says `none`, no text of the source was read.", "",
          "Licence: `MIT OR Apache-2.0`, as declared in [Cargo.toml](" + B + "Cargo.toml). See [NOTICE](" + B + "NOTICE).", "",
          "## Release notes", "", "Newest first. The full list is in [CHANGELOG.md](" + B + "CHANGELOG.md).", "",
          "### Next release", "", "- The README has a section for every function, with an example and its printed result.", "",
          "### 0.1.1 (2026-12-08)", "", "- The README of the crate is written for users: what the crate does, how to install it and an example.", "",
          "### 0.1.0 (2026-12-07)", "", "- First release of the crate `ricemath-algebras` on crates.io.",
          "- Algebras: `Signature` picks an algebra with up to 6 doublings (up to 64 parts). The coefficient types are `i64`, `f32` and `f64`, with checked operations.",
          "- Products and norms, algebra tests, division, exponentials, split-complex numbers, split quaternions, dual numbers, matrices and the 7D cross product.",
          "- All 36 functions are at the crate root. The crate has no allocation and no unsafe code. It works with `no_std`. `libm` is the only dependency.", "",
          "## Help", "", "Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-algebras/issues).", "",
          cp.FOOTER, ""]
    return "\n".join(L)


def test_module():
    t = ["", "mod readme_examples {",
         "    //! Runs each README example and compares its output with the block after it.",
         "    use core::cell::RefCell;",
         "    use core::fmt::Write as _;",
         "    use ricemath_algebras::Error;", "",
         "    thread_local! {", "        static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };", "    }", "",
         "    fn push(args: core::fmt::Arguments<'_>) {",
         "        OUTPUT.with(|text| {",
         "            let _ = writeln!(text.borrow_mut(), \"{args}\");",
         "        });", "    }", "",
         "    // The example text uses println!. This macro keeps each line for the comparison.",
         "    macro_rules! println {", "        ($($arg:tt)*) => {", "            push(format_args!($($arg)*))", "        };", "    }", ""]
    for qn, qs, tail in (("quick_start_1", QS1, ["main()"]), ("quick_start_2", QS2, [])):
        t.append(f"    mod {qn} {{")
        t += ["        use super::push;", "        macro_rules! println { ($($arg:tt)*) => { push(format_args!($($arg)*)) }; }"]
        t += ["        " + line if line else "" for line in qs]
        if tail:
            t += ["        pub(super) fn run() -> Result<(), ricemath_algebras::Error> {"] + ["            " + x for x in tail] + ["        }", "    }", ""]
        else:
            t += ["        pub(super) fn run() {", "            main();", "        }", "    }", ""]
    for n in FLAT:
        t.append(f"    fn ex_{n}() -> Result<(), Error> {{" if fallible(n) else f"    fn ex_{n}() {{")
        t += ["        " + line for line in body_lines(n)]
        t += ["    }", ""]
    t.append("    type Example = (&'static str, fn() -> Result<(), Error>);")
    t.append(f"    pub(crate) const EXAMPLES: [Example; {len(EXORDER)}] = [")
    t.append('        ("quick_start_1", quick_start_1::run),')
    t.append('        ("quick_start_2", || { quick_start_2::run(); Ok(()) }),')
    for n in FLAT:
        t.append(f'        ("{n}", ex_{n}),' if fallible(n) else f'        ("{n}", || {{ ex_{n}(); Ok(()) }}),')
    t.append("    ];")
    t += ["", "    #[test]",
          "    fn every_readme_example_prints_the_block_after_it() -> Result<(), Box<dyn core::error::Error>> {",
          "        // Given each README Rust block, when its copy runs, then it prints the text block after it.",
          "        let mut rest = include_str!(\"../README.md\");",
          "        let mut count = 0;",
          "        while let Some((_, tail)) = rest.split_once(\"```rust\\n\") {",
          "            let (_, after) = tail.split_once(\"```text\\n\").ok_or(\"no output block\")?;",
          "            let (expected, next) = after.split_once(\"```\").ok_or(\"unclosed output block\")?;",
          "            let (name, run) = EXAMPLES.get(count).ok_or(\"more blocks than examples\")?;",
          "            OUTPUT.with(|text| text.borrow_mut().clear());",
          "            run()?;",
          "            let printed = OUTPUT.with(|text| text.borrow().clone());",
          "            let lines = |text: &str| text.lines().map(|line| line.trim().to_owned()).filter(|line| !line.is_empty()).collect::<Vec<_>>();",
          "            assert_eq!(lines(&printed), lines(expected), \"{name}\");",
          "            count += 1;",
          "            rest = next;",
          "        }",
          "        assert_eq!(count, EXAMPLES.len());",
          "        Ok(())", "    }", "}", ""]
    return "\n".join(t)


# the call blocks in the README are rust blocks without an output block; label them text-free
readme = build_readme()
(ROOT / "README.md").write_text(readme)
dx = ROOT / "tests/doc_examples.rs"
cur = dx.read_text().split("\nmod readme_examples {")[0].rstrip("\n") + "\n"
dx.write_text(cur + test_module())
print("ok", len(readme.splitlines()))
