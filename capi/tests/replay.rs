//! Fixture inputs replayed against the f64 core and stateless C exports.
#![cfg(test)]
use core::ffi::c_char;
use ricemath_algebras::{
    Error, Signature, cd, division, dual, exp_log, matrix, properties, split_complex,
    split_quaternion,
};
use ricemath_algebras_capi::*;

type Positions = &'static [(&'static str, i32)];
#[derive(Debug)]
struct Row<'a> {
    file: &'a str,
    fields: Vec<&'a str>,
    sig: Signature,
    args: Vec<Vec<f64>>,
}
impl Row<'_> {
    fn arg(&self, i: usize) -> &[f64] {
        &self.args[i]
    }
    fn array<const N: usize>(&self, i: usize) -> [f64; N] {
        self.arg(i).try_into().unwrap()
    }
    fn index(&self, i: usize) -> usize {
        self.fields[3].split('|').nth(i).unwrap().parse().unwrap()
    }
    fn len(&self) -> usize {
        if self.fields[1] == "out" {
            1
        } else if self.fields[0].ends_with("mul_matrix") {
            self.sig.dim() * self.sig.dim()
        } else {
            self.sig.dim()
        }
    }
}
fn rows<'a>(file: &'a str, text: &'a str) -> Vec<Row<'a>> {
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty() && !l.starts_with("function\t"))
        .map(|l| {
            let fields: Vec<_> = l.split('\t').collect();
            let gammas: Vec<i8> = fields[2]
                .split_once(':')
                .map_or("", |(_, g)| g)
                .split(',')
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            // The ABI is f64 only; f32 fixture inputs are rounded to their source type first.
            let args = if fields[3] == "-" {
                Vec::new()
            } else {
                fields[3]
                    .split('|')
                    .map(|a| {
                        a.split(';')
                            .map(|s| {
                                if file.contains("f32") {
                                    f64::from(s.parse::<f32>().unwrap())
                                } else {
                                    s.parse().unwrap()
                                }
                            })
                            .collect()
                    })
                    .collect()
            };
            Row {
                file,
                fields,
                sig: Signature::new(&gammas).unwrap(),
                args,
            }
        })
        .collect()
}
fn bits(a: &[f64]) -> Vec<u64> {
    a.iter().map(|v| v.to_bits()).collect()
}
fn text(a: &[c_char]) -> String {
    String::from_utf8(
        a.iter()
            .take_while(|v| **v != 0)
            .map(|v| v.to_ne_bytes()[0])
            .collect(),
    )
    .unwrap()
}
fn detail() -> RmAlgebrasErrorDetail {
    RmAlgebrasErrorDetail {
        code: -99,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    code: i32,
    bits: Vec<u64>,
    field: String,
}
struct Pair {
    core: Result<Vec<u64>, Error>,
    c: Snapshot,
    before: Vec<u64>,
    positions: Positions,
}

// Each adapter calls its supplied core and C functions with separate output buffers.
#[rustfmt::skip]
macro_rules! invoke {
    (vector [$($i:literal),*], $f:path, $c:ident, $r:ident, $o:ident, $d:ident) => {{
        let mut core = $o.clone();
        let result = $f(&$r.sig, $($r.arg($i),)* &mut core).map(|()| bits(&core));
        // SAFETY: all pointers refer to separate buffers valid for their stated lengths.
        let code = unsafe { $c($r.sig.gammas().as_ptr(), $r.sig.levels(), $($r.arg($i).as_ptr(), $r.arg($i).len(),)* $o.as_mut_ptr(), $o.len(), &raw mut $d) };
        (result, code)
    }};
    (power [], $f:path, $c:ident, $r:ident, $o:ident, $d:ident) => {{
        let mut core = $o.clone();
        let result = $f(&$r.sig, $r.arg(0), $r.arg(1)[0], &mut core).map(|()| bits(&core));
        // SAFETY: input and output pointers are valid for their stated lengths.
        let code = unsafe { $c($r.sig.gammas().as_ptr(), $r.sig.levels(), $r.arg(0).as_ptr(), $r.arg(0).len(), $r.arg(1)[0], $o.as_mut_ptr(), $o.len(), &raw mut $d) };
        (result, code)
    }};
    (array [$n:literal], $f:path, $c:ident, $r:ident, $o:ident, $d:ident) => {{
        $o.resize($n, 9.0);
        let result = $f(&$r.array::<$n>(0)).map(|v| bits(&v));
        // SAFETY: the input and output each contain the documented fixed number of values.
        let code = unsafe { $c($r.arg(0).as_ptr(), $o.as_mut_ptr(), &raw mut $d) };
        (result, code)
    }};
    (dual [$($p:literal),*], $f:path, $c:ident, $r:ident, $o:ident, $d:ident) => {{
        $o.resize(2, 9.0);
        let result = $f(&$r.array::<2>(0) $(, $r.arg($p)[0])*).map(|v| bits(&v));
        // SAFETY: both buffers have two coefficients; all pointer lengths are correct.
        let code = unsafe { $c($r.arg(0).as_ptr(), 2, $($r.arg($p)[0],)* $o.as_mut_ptr(), 2, &raw mut $d) };
        (result, code)
    }};
    (polar [], $f:path, $c:ident, $r:ident, $o:ident, $d:ident) => {{
        $o.resize(2, 9.0);
        let result = $f($r.arg(0)[0], $r.arg(1)[0]).map(|v| bits(&v));
        // SAFETY: output holds two doubles and detail is writable.
        let code = unsafe { $c($r.arg(0)[0], $r.arg(1)[0], $o.as_mut_ptr(), &raw mut $d) };
        (result, code)
    }};
    (norm [], $f:path, $c:ident, $r:ident, $o:ident, $d:ident) => {{
        $o.resize(1, 9.0);
        let result = $f(&$r.sig, $r.arg(0)).map(|v| bits(&[v]));
        // SAFETY: input is valid for its length and output holds one double.
        let code = unsafe { $c($r.sig.gammas().as_ptr(), $r.sig.levels(), $r.arg(0).as_ptr(), $r.arg(0).len(), $o.as_mut_ptr(), &raw mut $d) };
        (result, code)
    }};
    (property [], $f:path, $c:ident, $r:ident, $o:ident, $d:ident) => {{
        let result = Ok(bits(&[f64::from($f(&$r.sig))]));
        let mut value = 9_i32;
        // SAFETY: signature pointer is valid; scalar output and detail are writable.
        let code = unsafe { $c($r.sig.gammas().as_ptr(), $r.sig.levels(), &raw mut value, &raw mut $d) };
        $o = vec![f64::from(value)];
        (result, code)
    }};
    (kind [], $f:path, $c:ident, $r:ident, $o:ident, $d:ident) => {{
        let result = $f(&$r.array::<4>(0)).map(|v| bits(&[f64::from(v)]));
        let mut value = 9_i8;
        // SAFETY: input contains four doubles; output and detail are writable.
        let code = unsafe { $c($r.arg(0).as_ptr(), &raw mut value, &raw mut $d) };
        $o = vec![f64::from(value)];
        (result, code)
    }};
    (cross [], $f:path, $c:ident, $r:ident, $o:ident, $d:ident) => {{
        $o.resize(7, 9.0);
        let result = $f(&$r.array::<7>(0), &$r.array::<7>(1)).map(|v| bits(&v));
        // SAFETY: both inputs and output contain seven doubles.
        let code = unsafe { $c($r.arg(0).as_ptr(), $r.arg(1).as_ptr(), $o.as_mut_ptr(), &raw mut $d) };
        (result, code)
    }};
    (pair [], $f:path, $c:ident, $r:ident, $o:ident, $d:ident) => {{
        let result = $f(&$r.sig, $r.arg(0), $r.arg(1)).map(|v| bits(&[f64::from(v)]));
        let mut value = 9_i32;
        // SAFETY: both inputs are valid for their lengths; output and detail are writable.
        let code = unsafe { $c($r.sig.gammas().as_ptr(), $r.sig.levels(), $r.arg(0).as_ptr(), $r.arg(0).len(), $r.arg(1).as_ptr(), $r.arg(1).len(), &raw mut value, &raw mut $d) };
        $o = vec![f64::from(value)];
        (result, code)
    }};
    (search [], $f:path, $c:ident, $r:ident, $o:ident, $d:ident) => {{
        let mut core = [[99_i8; 6]; 4];
        let mut actual = core;
        let count = $f(&$r.sig, &mut core);
        let mut found = 9_usize;
        // SAFETY: both output buffers and the signature are valid for their stated lengths.
        let code = unsafe { $c($r.sig.gammas().as_ptr(), $r.sig.levels(), actual.as_mut_ptr(), actual.len(), &raw mut found, &raw mut $d) };
        let encode = |count: usize, pairs: &[[i8; 6]]| {
            core::iter::once(u64::try_from(count).unwrap()).chain(pairs.iter().flatten().map(|v| u64::from_ne_bytes(i64::from(*v).to_ne_bytes()))).collect::<Vec<_>>()
        };
        $o = encode(found, &actual).into_iter().map(f64::from_bits).collect();
        (Ok(encode(count, &core)), code)
    }};
    (basis [], $f:path, $c:ident, $r:ident, $o:ident, $d:ident) => {{
        let result = $f(&$r.sig, $r.index(0), $r.index(1)).map(|(s, k)| vec![u64::from_ne_bytes(i64::from(s).to_ne_bytes()), u64::try_from(k).unwrap()]);
        let (mut sign, mut index) = (9_i8, 9_usize);
        // SAFETY: signature is valid for its length; both scalar outputs are writable.
        let code = unsafe { $c($r.sig.gammas().as_ptr(), $r.sig.levels(), $r.index(0), $r.index(1), &raw mut sign, &raw mut index, &raw mut $d) };
        // Raw integer outputs are encoded separately, without conversion to floating point.
        $o = vec![f64::from_bits(u64::from_ne_bytes(i64::from(sign).to_ne_bytes())), f64::from_bits(u64::try_from(index).unwrap())];
        (result, code)
    }};
}
#[rustfmt::skip]
macro_rules! functions {
    ($($name:literal: $kind:ident [$($i:literal),*], $core:path, $c:ident, $pos:expr;)*) => {
        fn dispatch(r: &Row<'_>) -> Option<Pair> {
            let mut out = vec![9.0; r.len()];
            let mut d = detail();
            let (result, code, positions): (_, _, Positions) = match r.fields[0] {
                $($name => { let (result, code) = invoke!($kind [$($i),*], $core, $c, r, out, d); (result, code, $pos) },)*
                _ => return None,
            };
            let before = if r.fields[0] == "basis_product" { vec![9, 9] } else { bits(&vec![9.0; out.len()]) };
            Some(Pair { core: result, c: Snapshot { code, bits: bits(&out), field: text(&d.field) }, before, positions })
        }
    };
}
// Independent table: core error names -> zero-based C argument positions.
#[rustfmt::skip]
functions! {
    "mul": vector [0, 1], cd::mul::<f64>, rm_algebras_cd_mul, &[("sig", 0), ("gammas", 0), ("a", 2), ("b", 4), ("out", 6)];
    "conj": vector [0], cd::conj::<f64>, rm_algebras_cd_conj, &[("sig", 0), ("gammas", 0), ("a", 2), ("out", 4)];
    "inverse": vector [0], division::inverse::<f64>, rm_algebras_division_inverse, &[("sig", 0), ("gammas", 0), ("a", 2), ("out", 4)];
    "div_right": vector [0, 1], division::div_right::<f64>, rm_algebras_division_div_right, &[("sig", 0), ("gammas", 0), ("a", 2), ("b", 4), ("out", 6)];
    "div_left": vector [0, 1], division::div_left::<f64>, rm_algebras_division_div_left, &[("sig", 0), ("gammas", 0), ("a", 2), ("b", 4), ("out", 6)];
    "commutator": vector [0, 1], division::commutator::<f64>, rm_algebras_division_commutator, &[("sig", 0), ("gammas", 0), ("a", 2), ("b", 4), ("out", 6)];
    "associator": vector [0, 1, 2], division::associator::<f64>, rm_algebras_division_associator, &[("sig", 0), ("gammas", 0), ("a", 2), ("b", 4), ("c", 6), ("out", 8)];
    "moufang_left": vector [0, 1, 2], division::moufang_left::<f64>, rm_algebras_division_moufang_left, &[("sig", 0), ("gammas", 0), ("x", 2), ("y", 4), ("z", 6), ("out", 8)];
    "moufang_right": vector [0, 1, 2], division::moufang_right::<f64>, rm_algebras_division_moufang_right, &[("sig", 0), ("gammas", 0), ("x", 2), ("y", 4), ("z", 6), ("out", 8)];
    "moufang_middle": vector [0, 1, 2], division::moufang_middle::<f64>, rm_algebras_division_moufang_middle, &[("sig", 0), ("gammas", 0), ("x", 2), ("y", 4), ("z", 6), ("out", 8)];
    "exp": vector [0], exp_log::exp::<f64>, rm_algebras_exp, &[("sig", 0), ("gammas", 0), ("a", 2), ("out", 4)];
    "ln": vector [0], exp_log::ln::<f64>, rm_algebras_ln, &[("sig", 0), ("gammas", 0), ("a", 2), ("out", 4)];
    "sin": vector [0], exp_log::sin::<f64>, rm_algebras_sin, &[("sig", 0), ("gammas", 0), ("a", 2), ("out", 4)];
    "cos": vector [0], exp_log::cos::<f64>, rm_algebras_cos, &[("sig", 0), ("gammas", 0), ("a", 2), ("out", 4)];
    "sinh": vector [0], exp_log::sinh::<f64>, rm_algebras_sinh, &[("sig", 0), ("gammas", 0), ("a", 2), ("out", 4)];
    "cosh": vector [0], exp_log::cosh::<f64>, rm_algebras_cosh, &[("sig", 0), ("gammas", 0), ("a", 2), ("out", 4)];
    "left_mul_matrix": vector [0], matrix::left_mul_matrix::<f64>, rm_algebras_left_mul_matrix, &[("sig", 0), ("gammas", 0), ("a", 2), ("out", 4)];
    "right_mul_matrix": vector [0], matrix::right_mul_matrix::<f64>, rm_algebras_right_mul_matrix, &[("sig", 0), ("gammas", 0), ("a", 2), ("out", 4)];
    "powf": power [], exp_log::powf::<f64>, rm_algebras_powf, &[("sig", 0), ("gammas", 0), ("a", 2), ("p", 4), ("out", 5)];
    "dual_sin": dual [], dual::dual_sin::<f64>, rm_algebras_dual_sin, &[("x", 0), ("out", 2)];
    "dual_cos": dual [], dual::dual_cos::<f64>, rm_algebras_dual_cos, &[("x", 0), ("out", 2)];
    "dual_tan": dual [], dual::dual_tan::<f64>, rm_algebras_dual_tan, &[("x", 0), ("out", 2)];
    "dual_sinh": dual [], dual::dual_sinh::<f64>, rm_algebras_dual_sinh, &[("x", 0), ("out", 2)];
    "dual_cosh": dual [], dual::dual_cosh::<f64>, rm_algebras_dual_cosh, &[("x", 0), ("out", 2)];
    "dual_tanh": dual [], dual::dual_tanh::<f64>, rm_algebras_dual_tanh, &[("x", 0), ("out", 2)];
    "dual_atan": dual [], dual::dual_atan::<f64>, rm_algebras_dual_atan, &[("x", 0), ("out", 2)];
    "dual_sqrt": dual [], dual::dual_sqrt::<f64>, rm_algebras_dual_sqrt, &[("x", 0), ("out", 2)];
    "dual_powf": dual [1], dual::dual_powf::<f64>, rm_algebras_dual_powf, &[("x", 0), ("out", 3), ("p", 2)];
    "dual_asin": dual [], dual::dual_asin::<f64>, rm_algebras_dual_asin, &[("x", 0), ("out", 2)];
    "dual_acos": dual [], dual::dual_acos::<f64>, rm_algebras_dual_acos, &[("x", 0), ("out", 2)];
    "dual_asinh": dual [], dual::dual_asinh::<f64>, rm_algebras_dual_asinh, &[("x", 0), ("out", 2)];
    "dual_acosh": dual [], dual::dual_acosh::<f64>, rm_algebras_dual_acosh, &[("x", 0), ("out", 2)];
    "dual_atanh": dual [], dual::dual_atanh::<f64>, rm_algebras_dual_atanh, &[("x", 0), ("out", 2)];
    "dual_exp_m1": dual [], dual::dual_exp_m1::<f64>, rm_algebras_dual_exp_m1, &[("x", 0), ("out", 2)];
    "dual_ln_1p": dual [], dual::dual_ln_1p::<f64>, rm_algebras_dual_ln_1p, &[("x", 0), ("out", 2)];
    "split_polar": array [2], split_complex::split_polar::<f64>, rm_algebras_split_polar, &[("z", 0)];
    "to_null_basis": array [2], split_complex::to_null_basis::<f64>, rm_algebras_to_null_basis, &[("z", 0)];
    "from_null_basis": array [2], split_complex::from_null_basis::<f64>, rm_algebras_from_null_basis, &[("p", 0)];
    "split_sqrt": array [2], split_complex::split_sqrt::<f64>, rm_algebras_split_sqrt, &[("z", 0)];
    "split_sin": array [2], split_complex::split_sin::<f64>, rm_algebras_split_sin, &[("z", 0)];
    "split_cos": array [2], split_complex::split_cos::<f64>, rm_algebras_split_cos, &[("z", 0)];
    "split_quaternion_to_matrix": array [4], split_quaternion::split_quaternion_to_matrix::<f64>, rm_algebras_split_quaternion_to_matrix, &[("q", 0)];
    "split_quaternion_from_matrix": array [4], split_quaternion::split_quaternion_from_matrix::<f64>, rm_algebras_split_quaternion_from_matrix, &[("m", 0)];
    "split_from_polar": polar [], split_complex::split_from_polar::<f64>, rm_algebras_split_from_polar, &[("rho", 0), ("phi", 1)];
    "norm": norm [], cd::norm::<f64>, rm_algebras_cd_norm, &[("sig", 0), ("gammas", 0), ("a", 2)];
    "is_commutative": property [], properties::is_commutative, rm_algebras_is_commutative, &[("sig", 0), ("gammas", 0)];
    "is_associative": property [], properties::is_associative, rm_algebras_is_associative, &[("sig", 0), ("gammas", 0)];
    "is_alternative": property [], properties::is_alternative, rm_algebras_is_alternative, &[("sig", 0), ("gammas", 0)];
    "is_flexible": property [], properties::is_flexible, rm_algebras_is_flexible, &[("sig", 0), ("gammas", 0)];
    "is_composition": property [], properties::is_composition, rm_algebras_is_composition, &[("sig", 0), ("gammas", 0)];
    "split_quaternion_kind": kind [], split_quaternion::split_quaternion_kind::<f64>, rm_algebras_split_quaternion_kind, &[("q", 0)];
    "cross7": cross [], matrix::cross7::<f64>, rm_algebras_cross7, &[("u", 0), ("v", 1)];
    "is_zero_divisor_pair": pair [], matrix::is_zero_divisor_pair::<f64>, rm_algebras_is_zero_divisor_pair, &[("sig", 0), ("gammas", 0), ("a", 2), ("b", 4)];
    "two_term_zero_divisors": search [], matrix::two_term_zero_divisors, rm_algebras_two_term_zero_divisors, &[("sig", 0), ("gammas", 0)];
    "basis_product": basis [], cd::basis_product, rm_algebras_basis_product, &[("sig", 0), ("gammas", 0), ("i", 2), ("j", 3)];
}
fn compare(pair: &Pair) -> Result<(), String> {
    let (code, field, output) = match &pair.core {
        Ok(v) => (0, "", v),
        Err(Error::NoValue { .. }) => (2, "", &pair.before),
        Err(Error::InvalidInput { name, .. }) => {
            let position = pair
                .positions
                .iter()
                .find(|(n, _)| n == name)
                .ok_or_else(|| format!("unmapped core error name {name}"))?
                .1;
            (1 + 256 * (position + 1), *name, &pair.before)
        }
        Err(e) => return Err(format!("unmapped core error {e:?}")),
    };
    if pair.c.code == code && pair.c.field == field && pair.c.bits == *output {
        Ok(())
    } else {
        Err(format!(
            "expected code={code} field={field} bits={output:?}; C={:?}",
            pair.c
        ))
    }
}
#[rustfmt::skip]
fn fixtures() -> Vec<(&'static str, &'static str)> {
    vec![
        ("exact.tsv", include_str!("../../tests/fixtures/exact.tsv")),
        ("values.tsv", include_str!("../../tests/fixtures/values.tsv")),
        ("values_f32.tsv", include_str!("../../tests/fixtures/values_f32.tsv")),
        ("dual_inverse.tsv", include_str!("../../tests/data/dual_inverse.tsv")),
        ("dual_inverse_f32.tsv", include_str!("../../tests/data/dual_inverse_f32.tsv")),
        ("element_trig.tsv", include_str!("../../tests/data/element_trig.tsv")),
        ("element_trig_f32.tsv", include_str!("../../tests/data/element_trig_f32.tsv")),
        ("split_functions.tsv", include_str!("../../tests/data/split_functions.tsv")),
        ("split_functions_f32.tsv", include_str!("../../tests/data/split_functions_f32.tsv")),
        ("moufang.tsv", include_str!("../../tests/data/moufang.tsv")),
        ("zero_divisors.tsv", include_str!("../../tests/data/zero_divisors.tsv")),
    ]
}
#[test]
fn fixture_replay() {
    let mut differences = Vec::new();
    let mut total = 0;
    for (file, data) in fixtures() {
        let (mut used, mut skipped) = (0, 0);
        for row in rows(file, data) {
            if let Some(pair) = dispatch(&row) {
                used += 1;
                if let Err(e) = compare(&pair) {
                    total += 1;
                    if differences.len() < 20 {
                        differences.push(format!(
                            "{} {} {}: {e}",
                            row.file, row.fields[0], row.fields[1]
                        ));
                    }
                }
            } else {
                skipped += 1;
            }
        }
        eprintln!(
            "{file}: read={} replayed={used} skipped={skipped}",
            used + skipped
        );
    }
    assert_eq!(
        total,
        0,
        "{total} differences (first 20):\n{}",
        differences.join("\n")
    );
}
#[test]
fn four_threads_match_serial() {
    let selected: Vec<_> = fixtures()
        .into_iter()
        .flat_map(|(file, data)| rows(file, data))
        .filter(|r| matches!(r.fields[0], "mul" | "inverse" | "dual_asin" | "split_sqrt"))
        .collect();
    let serial: Vec<_> = selected.iter().map(|r| dispatch(r).unwrap().c).collect();
    std::thread::scope(|scope| {
        for start in 0..4 {
            let (selected, serial) = (&selected, &serial);
            scope.spawn(move || {
                for repeat in 0..3 {
                    for offset in 0..selected.len() {
                        let i = (start + repeat + offset) % selected.len();
                        let row = &selected[i];
                        assert_eq!(
                            dispatch(row).unwrap().c,
                            serial[i],
                            "{} {} {}",
                            row.file,
                            row.fields[0],
                            row.fields[1]
                        );
                    }
                }
            });
        }
    });
}

// Fresh oracle points: route O values from tools/sverif/fresh_points.py, never Rust outputs.
const FRESH: &str = include_str!("../../tests/sverif/generated/fresh_points.tsv");
fn fresh_replay(kind: &str) {
    let eps = if kind == "f32" {
        f64::from(f32::EPSILON)
    } else {
        f64::EPSILON
    };
    let (mut names, mut checked) = (std::collections::BTreeSet::new(), 0_usize);
    let prefix = format!("{kind}\t");
    for line in FRESH.lines().filter(|l| l.starts_with(&prefix)) {
        // Wide table: type function case sig a..j error o scale k route_x. Rebuild the
        // legacy layout: function, case, sig, args joined by '|', error, o, scale, k.
        let c: Vec<&str> = line.split('\t').collect();
        if c[19] != "-" {
            continue; // error rows are checked by the error-kind tests, not by value
        }
        let args: Vec<&str> = c[4..19].iter().copied().filter(|a| *a != "-").collect();
        let args = if args.is_empty() {
            "-".to_owned()
        } else {
            args.join("|")
        };
        let rest = format!(
            "{}\t{}\t{}\t{}\t-\t{}\t{}\t{}",
            c[1], c[2], c[3], args, c[20], c[21], c[22]
        );
        let rest = rest.as_str();
        let file = if kind == "f32" {
            "fresh_f32"
        } else {
            "fresh_f64"
        };
        let row = rows(file, rest).pop().unwrap();
        let pair = dispatch(&row).unwrap_or_else(|| panic!("no C dispatch for {}", row.fields[0]));
        assert_eq!(pair.c.code, 0, "{line}");
        let name = row.fields[0];
        let o: Vec<f64> = row.fields[5]
            .split(';')
            .map(|s| s.parse().unwrap())
            .collect();
        let scale: Vec<f64> = row.fields[6]
            .split(';')
            .map(|s| s.parse().unwrap())
            .collect();
        let k: f64 = row.fields[7].parse().unwrap();
        let got: Vec<f64> = match name {
            // Raw integer outputs: sign (i8 as i64 bits) and index are stored as raw bits.
            "basis_product" => vec![
                f64::from(i32::try_from(i64::from_ne_bytes(pair.c.bits[0].to_ne_bytes())).unwrap()),
                f64::from(u32::try_from(pair.c.bits[1]).unwrap()),
            ],
            "two_term_zero_divisors" => vec![f64::from(u32::try_from(pair.c.bits[0]).unwrap())],
            _ => pair.c.bits.iter().map(|b| f64::from_bits(*b)).collect(),
        };
        assert_eq!(got.len(), o.len(), "{line}");
        for ((g, o), s) in got.iter().zip(&o).zip(scale.iter().cycle()) {
            assert!(
                (g - o).abs() <= k * eps * s,
                "{line}: C gave {g}, oracle {o}"
            );
        }
        names.insert(name.to_owned());
        checked += 1;
    }
    assert!(checked >= 3 * 55, "{checked} rows");
    assert_eq!(names.len(), 55, "{names:?}");
}
#[test]
fn fresh_oracle_replay_f64() {
    fresh_replay("f64");
}
#[test]
fn fresh_oracle_replay_f32_inputs() {
    fresh_replay("f32");
}
#[test]
fn version_and_header_names_match_core() {
    // SAFETY: the function returns a static NUL-terminated string.
    let v = unsafe { core::ffi::CStr::from_ptr(rm_algebras_version()) }
        .to_str()
        .unwrap();
    assert_eq!(v, ricemath_algebras::VERSION);
    let header = include_str!("../include/ricemath_algebras.h");
    let src = include_str!("replay.rs");
    for line in src
        .lines()
        .filter(|l| l.trim_start().starts_with('"') && l.contains(", rm_algebras_"))
    {
        let name = line.split(", rm_algebras_").nth(1).unwrap();
        let name = format!("rm_algebras_{}", name.split(',').next().unwrap());
        assert!(header.contains(&format!("{name}(")), "header lacks {name}");
    }
}

// ---- D5.4: every pointer argument of every export is null in turn ----

/// Hands out a null pointer at one chosen pointer position and valid pointers elsewhere.
struct Nuller {
    target: usize,
    next: core::cell::Cell<usize>,
}
impl Nuller {
    fn new(target: usize) -> Self {
        Self {
            target,
            next: core::cell::Cell::new(0),
        }
    }
    fn hit(&self) -> bool {
        let k = self.next.get();
        self.next.set(k + 1);
        k == self.target
    }
    fn i<T>(&self, p: *const T) -> *const T {
        if self.hit() { core::ptr::null() } else { p }
    }
    fn o<T>(&self, p: *mut T) -> *mut T {
        if self.hit() { core::ptr::null_mut() } else { p }
    }
    fn count(&self) -> usize {
        self.next.get()
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Outs {
    f: [f64; 8],
    sign: i8,
    index: usize,
    count: usize,
    flag: i32,
    scalar: f64,
    pairs: [[i8; 6]; 4],
}
const SENTINEL: Outs = Outs {
    f: [7.5; 8],
    sign: 55,
    index: 777,
    count: 888,
    flag: 999,
    scalar: 7.5,
    pairs: [[55; 6]; 4],
};

/// Runs `call` once with no null (to count the pointers), then once per pointer with that one null.
fn probe(
    name: &str,
    pointers: usize,
    call: impl Fn(&Nuller, &mut Outs, *mut RmAlgebrasErrorDetail) -> i32,
) {
    let mut outs = SENTINEL;
    let mut d = detail();
    let counter = Nuller::new(usize::MAX);
    call(&counter, &mut outs, &raw mut d);
    assert_eq!(counter.count(), pointers, "{name}: pointer count");
    for target in 0..pointers {
        let mut outs = SENTINEL;
        let mut d = detail();
        let n = Nuller::new(target);
        let code = call(&n, &mut outs, &raw mut d);
        assert_eq!(
            rm_algebras_error_kind(code),
            RM_ALGEBRAS_NULL_POINTER,
            "{name}: pointer {target} kind"
        );
        assert_eq!(d.code, code, "{name}: pointer {target} detail code");
        assert_eq!(outs, SENTINEL, "{name}: pointer {target} outputs changed");
    }
}

fn inputs() -> ([i8; 2], [f64; 8]) {
    ([-1, -1], [1.0; 8])
}

#[test]
fn d5_4_every_pointer_null_in_turn_part1() {
    let (sig, a) = inputs();
    macro_rules! unary { ($($f:ident),*) => {$(
        probe(stringify!($f), 3, |n, o, d| {
// SAFETY: a null pointer is rejected before any read; every other pointer is valid for the length passed.
unsafe {
            $f(n.i(sig.as_ptr()), 2, n.i(a.as_ptr()), 4, n.o(o.f.as_mut_ptr()), 4, d)
}
}
);
    )*}; }
    unary!(
        rm_algebras_exp,
        rm_algebras_ln,
        rm_algebras_sin,
        rm_algebras_cos,
        rm_algebras_sinh,
        rm_algebras_cosh
    );
    probe("rm_algebras_powf", 3, |n, o, d| {
        // SAFETY: a null pointer is rejected before any read; every other pointer is valid for the length passed.
        unsafe {
            rm_algebras_powf(
                n.i(sig.as_ptr()),
                2,
                n.i(a.as_ptr()),
                4,
                2.0,
                n.o(o.f.as_mut_ptr()),
                4,
                d,
            )
        }
    });
}

#[test]
fn d5_4_every_pointer_null_in_turn_part2() {
    let (sig, a) = inputs();
    macro_rules! dual { ($($f:ident),*) => {$(
        probe(stringify!($f), 2, |n, o, d| {
// SAFETY: a null pointer is rejected before any read; every other pointer is valid for the length passed.
unsafe {
            $f(n.i(a.as_ptr()), 2, n.o(o.f.as_mut_ptr()), 2, d)
}
}
);
    )*}; }
    dual!(
        rm_algebras_dual_sin,
        rm_algebras_dual_cos,
        rm_algebras_dual_tan,
        rm_algebras_dual_sinh,
        rm_algebras_dual_cosh,
        rm_algebras_dual_tanh,
        rm_algebras_dual_atan,
        rm_algebras_dual_sqrt,
        rm_algebras_dual_asin,
        rm_algebras_dual_acos,
        rm_algebras_dual_asinh,
        rm_algebras_dual_acosh,
        rm_algebras_dual_atanh,
        rm_algebras_dual_exp_m1,
        rm_algebras_dual_ln_1p
    );
    probe("rm_algebras_dual_powf", 2, |n, o, d| {
        // SAFETY: a null pointer is rejected before any read; every other pointer is valid for the length passed.
        unsafe { rm_algebras_dual_powf(n.i(a.as_ptr()), 2, 2.0, n.o(o.f.as_mut_ptr()), 2, d) }
    });
    probe("rm_algebras_basis_product", 3, |n, o, d| {
        // SAFETY: a null pointer is rejected before any read; every other pointer is valid for the length passed.
        unsafe {
            rm_algebras_basis_product(
                n.i(sig.as_ptr()),
                2,
                1,
                2,
                n.o(&raw mut o.sign),
                n.o(&raw mut o.index),
                d,
            )
        }
    });
}

#[test]
fn d5_4_every_pointer_null_in_turn_part3() {
    let (sig, a) = inputs();
    macro_rules! one { ($($f:ident),*) => {$(
        probe(stringify!($f), 3, |n, o, d| {
// SAFETY: a null pointer is rejected before any read; every other pointer is valid for the length passed.
unsafe {
            $f(n.i(sig.as_ptr()), 2, n.i(a.as_ptr()), 4, n.o(o.f.as_mut_ptr()), 4, d)
}
}
);
    )*}; }
    one!(rm_algebras_cd_conj, rm_algebras_division_inverse);
    macro_rules! two { ($($f:ident),*) => {$(
        probe(stringify!($f), 4, |n, o, d| {
// SAFETY: a null pointer is rejected before any read; every other pointer is valid for the length passed.
unsafe {
            $f(n.i(sig.as_ptr()), 2, n.i(a.as_ptr()), 4, n.i(a.as_ptr()), 4, n.o(o.f.as_mut_ptr()), 4, d)
}
}
);
    )*}; }
    two!(
        rm_algebras_cd_mul,
        rm_algebras_division_div_right,
        rm_algebras_division_div_left,
        rm_algebras_division_commutator
    );
}

#[test]
fn d5_4_every_pointer_null_in_turn_part4() {
    let (sig, a) = inputs();
    macro_rules! three { ($($f:ident),*) => {$(
        probe(stringify!($f), 5, |n, o, d| {
// SAFETY: a null pointer is rejected before any read; every other pointer is valid for the length passed.
unsafe {
            $f(
                n.i(sig.as_ptr()), 2, n.i(a.as_ptr()), 4, n.i(a.as_ptr()), 4, n.i(a.as_ptr()), 4,
                n.o(o.f.as_mut_ptr()), 4, d,
            )
}
}
);
    )*}; }
    three!(
        rm_algebras_division_associator,
        rm_algebras_division_moufang_left,
        rm_algebras_division_moufang_right,
        rm_algebras_division_moufang_middle
    );
}

#[test]
fn d5_4_every_pointer_null_in_turn_part5() {
    let (sig, a) = inputs();
    probe("rm_algebras_cd_norm", 3, |n, o, d| {
        // SAFETY: a null pointer is rejected before any read; every other pointer is valid for the length passed.
        unsafe {
            rm_algebras_cd_norm(
                n.i(sig.as_ptr()),
                2,
                n.i(a.as_ptr()),
                4,
                n.o(&raw mut o.scalar),
                d,
            )
        }
    });
    probe("rm_algebras_cross7", 3, |n, o, d| {
        // SAFETY: a null pointer is rejected before any read; every other pointer is valid for the length passed.
        unsafe { rm_algebras_cross7(n.i(a.as_ptr()), n.i(a.as_ptr()), n.o(o.f.as_mut_ptr()), d) }
    });
    probe("rm_algebras_two_term_zero_divisors", 3, |n, o, d| {
        // SAFETY: a null pointer is rejected before any read; every other pointer is valid for the length passed.
        unsafe {
            rm_algebras_two_term_zero_divisors(
                n.i(sig.as_ptr()),
                2,
                n.o(o.pairs.as_mut_ptr()),
                4,
                n.o(&raw mut o.count),
                d,
            )
        }
    });
    probe("rm_algebras_is_zero_divisor_pair", 4, |n, o, d| {
        // SAFETY: a null pointer is rejected before any read; every other pointer is valid for the length passed.
        unsafe {
            rm_algebras_is_zero_divisor_pair(
                n.i(sig.as_ptr()),
                2,
                n.i(a.as_ptr()),
                4,
                n.i(a.as_ptr()),
                4,
                n.o(&raw mut o.flag),
                d,
            )
        }
    });
    probe("rm_algebras_split_from_polar", 1, |n, o, d| {
        // SAFETY: a null pointer is rejected before any read; every other pointer is valid for the length passed.
        unsafe { rm_algebras_split_from_polar(1.0, 0.5, n.o(o.f.as_mut_ptr()), d) }
    });
    probe("rm_algebras_split_quaternion_kind", 2, |n, o, d| {
        // SAFETY: a null pointer is rejected before any read; every other pointer is valid for the length passed.
        unsafe { rm_algebras_split_quaternion_kind(n.i(a.as_ptr()), n.o(&raw mut o.sign), d) }
    });
}
