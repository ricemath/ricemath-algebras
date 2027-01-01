//! Fresh independent oracle replay and focused release audit evidence.
#[cfg(test)]
mod common;
use ricemath_algebras::{
    Error, Float, Signature, cd, division, dual, exp_log, matrix, properties, split_complex,
    split_quaternion,
};
fn call<T: Float>(name: &str, s: &Signature, a: &[Vec<T>]) -> Result<Vec<T>, Error> {
    macro_rules! arrays {
        ($module:ident; $($f:ident),*) => {$(if name == stringify!($f) {
            return $module::$f(&common::arr(&a[0])).map(|v| v.to_vec());
        })*};
    }
    macro_rules! unary {
        ($module:ident; $($f:ident),*) => {$(if name == stringify!($f) {
            return common::unary(s, &a[0], s.dim(), $module::$f::<T>);
        })*};
    }
    arrays!(dual; dual_sin, dual_cos, dual_tan, dual_sinh, dual_cosh, dual_tanh, dual_atan, dual_sqrt, dual_asin, dual_acos, dual_asinh, dual_acosh, dual_atanh, dual_exp_m1, dual_ln_1p);
    arrays!(split_complex; split_polar, to_null_basis, from_null_basis, split_sqrt, split_sin, split_cos);
    arrays!(split_quaternion; split_quaternion_to_matrix, split_quaternion_from_matrix);
    unary!(cd; conj);
    unary!(division; inverse);
    unary!(exp_log; exp, ln, sin, cos, sinh, cosh);
    macro_rules! properties {
        ($($f:ident),*) => {$(if name == stringify!($f) {
            return Ok(vec![T::from_f64(f64::from(u8::from(properties::$f(s))))]);
        })*};
    }
    properties!(
        is_commutative,
        is_associative,
        is_alternative,
        is_flexible,
        is_composition
    );
    let n = s.dim();
    macro_rules! dispatch {
        ($($key:literal => $value:expr),* $(,)?) => {
            match name { $($key => $value,)* _ => panic!("unknown function {name}") }
        };
    }
    dispatch! {
        "mul" => common::binary(s, &a[0], &a[1], cd::mul::<T>),
        "div_right" => common::binary(s, &a[0], &a[1], division::div_right::<T>),
        "div_left" => common::binary(s, &a[0], &a[1], division::div_left::<T>),
        "commutator" => common::binary(s, &a[0], &a[1], division::commutator::<T>),
        "associator" => common::ternary(s, &a[0], &a[1], &a[2], division::associator::<T>),
        "moufang_left" => common::ternary(s, &a[0], &a[1], &a[2], division::moufang_left::<T>),
        "moufang_middle" => common::ternary(s, &a[0], &a[1], &a[2], division::moufang_middle::<T>),
        "moufang_right" => common::ternary(s, &a[0], &a[1], &a[2], division::moufang_right::<T>),
        "left_mul_matrix" => common::unary(s, &a[0], n * n, matrix::left_mul_matrix::<T>),
        "right_mul_matrix" => common::unary(s, &a[0], n * n, matrix::right_mul_matrix::<T>),
        "norm" => cd::norm(s, &a[0]).map(|v| vec![v]),
        "powf" => { let mut out = vec![T::ZERO; n]; exp_log::powf(s, &a[0], a[1][0], &mut out).map(|()| out) },
        "dual_powf" => dual::dual_powf(&common::arr(&a[0]), a[1][0]).map(|v| v.to_vec()),
        "split_from_polar" => split_complex::split_from_polar(a[0][0], a[1][0]).map(|v| v.to_vec()),
        "split_quaternion_kind" => split_quaternion::split_quaternion_kind(&common::arr(&a[0])) .map(|v| vec![T::from_f64(f64::from(v))]),
        "cross7" => matrix::cross7(&common::arr(&a[0]), &common::arr(&a[1])).map(|v| v.to_vec()),
        "is_zero_divisor_pair" => matrix::is_zero_divisor_pair(s, &a[0], &a[1]) .map(|v| vec![T::from_f64(f64::from(u8::from(v)))]),
        "two_term_zero_divisors" => Ok(vec![T::from_f64(f64::from( u32::try_from(matrix::two_term_zero_divisors(s, &mut [])).unwrap(), ))]),
        "basis_product" => { let (sign, i) = cd::basis_product( s, a[0][0].to_f64().to_string().parse().unwrap(), a[1][0].to_f64().to_string().parse().unwrap(), )?; Ok(vec![ T::from_f64(f64::from(sign)), T::from_f64(f64::from(u32::try_from(i).unwrap())), ]) },
    }
}
fn row_arguments<T: Float>(table: &common::Table, r: &[String]) -> Vec<Vec<T>> {
    let count = r[4..19].iter().filter(|v| *v != "-").count();
    let names = if r[1] == "basis_product" {
        vec!["i", "j"]
    } else {
        input_names(&r[1], count)
    };
    names
        .iter()
        .map(|name| {
            common::nums(&r[table.col(name)])
                .into_iter()
                .map(T::from_f64)
                .collect()
        })
        .collect()
}
fn fresh<T: Float>(kind: &str) {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let mut names = std::collections::BTreeSet::new();
    for r in table.rows.iter().filter(|r| r[0] == kind) {
        names.insert(&r[1]);
        let s = common::sig(&r[3]);
        let result = call::<T>(&r[1], &s, &row_arguments(&table, r));
        let error = &r[table.col("error")];
        if error != "-" {
            if let Some(name) = error.strip_prefix("InvalidInput:") {
                invalid_name(&result, name);
            } else {
                assert_eq!(error, "NoValue");
                assert!(
                    matches!(result, Err(Error::NoValue { .. })),
                    "{r:?}: {result:?}"
                );
            }
            continue;
        }
        let got = result.unwrap_or_else(|e| panic!("{r:?}: {e}"));
        for source in [&r[table.col("o")], &r[table.col("route_x")]] {
            if source == "-" {
                continue;
            }
            let expected = common::nums(source);
            assert_eq!(got.len(), expected.len());
            for ((v, o), scale) in got
                .iter()
                .zip(expected)
                .zip(common::nums(&r[table.col("scale")]))
            {
                assert!(
                    common::within(
                        (v.to_f64() - o).abs(),
                        common::num(&r[table.col("k")]) * common::eps::<T>() * scale
                    ),
                    "{kind}: {r:?}: {} expected {o}",
                    v.to_f64()
                );
            }
        }
    }
    // The fresh floating-point set excludes the three exact-field division functions.
    assert_eq!(names.len(), 55);
}
#[test]
fn fresh_f64() {
    fresh::<f64>("f64");
}
#[test]
fn fresh_f32() {
    fresh::<f32>("f32");
}
#[test]
fn manifest_covers_every_statement() {
    let dod = include_str!("../docs/sverif/dod.md");
    let report = include_str!("../docs/sverif/report.md");
    for line in dod.lines().filter(|l| l.starts_with("| D")) {
        let id = line.split('|').nth(1).unwrap().trim();
        assert!(report.contains(&format!("`{id}`")), "missing {id}");
    }
}
// Given finite seeds, when monotone functions run, then their values increase (D4.11).
#[test]
fn monotone_real_and_dual() {
    let mut previous = [f64::NEG_INFINITY; 5];
    for k in 0..100 {
        let a = f64::from(k) / 20.0 - 2.0;
        let mut e = [0.0];
        let mut l = [0.0];
        exp_log::exp(&Signature::REAL, &[a], &mut e).unwrap();
        exp_log::ln(&Signature::REAL, &[a + 3.0], &mut l).unwrap();
        let current = [
            e[0],
            l[0],
            dual::dual_sinh(&[a, 1.0]).unwrap()[0],
            dual::dual_tanh(&[a, 1.0]).unwrap()[0],
            dual::dual_atan(&[a, 1.0]).unwrap()[0],
        ];
        for (p, c) in previous.iter().zip(current) {
            assert!(*p < c);
        }
        previous = current;
    }
}
// Given invalid and undefined inputs, when called, then both error variants display (D3.13).
#[test]
fn error_variants_display() {
    for error in [
        cd::norm(&Signature::REAL, &[f64::NAN]).unwrap_err(),
        cd::norm(&Signature::REAL, &[f64::MAX]).unwrap_err(),
    ] {
        let as_error: &dyn core::error::Error = &error;
        assert_ne!(as_error.to_string(), "");
    }
}

// Given the implemented API, when inventories are read, then all 65 functions are represented.
#[test]
fn release_inventory_matches_public_functions() {
    let mut names = std::collections::BTreeSet::new();
    for source in [
        include_str!("../src/cd.rs"),
        include_str!("../src/division.rs"),
        include_str!("../src/dual.rs"),
        include_str!("../src/exp_log.rs"),
        include_str!("../src/matrix.rs"),
        include_str!("../src/properties.rs"),
        include_str!("../src/split_complex.rs"),
        include_str!("../src/split_quaternion.rs"),
    ] {
        let mut docs = String::new();
        for line in source.lines() {
            if let Some(doc) = line.strip_prefix("///") {
                docs.push_str(doc);
                docs.push('\n');
            } else if let Some(signature) = line.strip_prefix("pub fn ") {
                let name = signature.split(['<', '(']).next().unwrap();
                assert!(names.insert(name), "duplicate {name}");
                assert!(docs.contains("\n ```\n"), "no runnable example: {name}");
                for section in ["**Precision:**", "**Range:**", "Citation:"] {
                    assert!(docs.contains(section), "{name}: missing {section}");
                }
                docs.clear();
            } else if !line.starts_with("#[") {
                docs.clear();
            }
        }
    }
    assert_eq!(names.len(), 65);
    let report = include_str!("../docs/validation-report.json");
    let reported: std::collections::BTreeSet<_> = report
        .lines()
        .filter_map(|line| line.strip_prefix("  \""))
        .map(|line| line.split('"').next().unwrap())
        .collect();
    assert_eq!(reported, names);
    let plan = include_str!("../PLAN.md");
    assert!(plan.contains("All 58 functions"));
    assert!(!plan.contains("a C ABI and other languages,"));
    for document in [
        include_str!("../README.md"),
        include_str!("../docs/guide/index.md"),
    ] {
        for name in &names {
            assert!(document.contains(&format!("`{name}`")), "missing {name}");
        }
        assert!(!document.contains("All 36 functions"));
        assert!(!document.contains("covers all 36 functions"));
    }
}
// Whole-vector doubling reference, independent of the production basis-sign loop.
fn reference(g: &[i8], a: &[i64], b: &[i64]) -> Vec<i64> {
    if a.iter().all(|x| *x == 0) || b.iter().all(|x| *x == 0) {
        return vec![0; a.len()];
    }
    if g.is_empty() {
        return vec![a[0] * b[0]];
    }
    let n = a.len() / 2;
    let (al, ar) = a.split_at(n);
    let (bl, br) = b.split_at(n);
    let conjugate = |v: &[i64]| {
        v.iter()
            .enumerate()
            .map(|(i, x)| if i == 0 { *x } else { -*x })
            .collect::<Vec<_>>()
    };
    let lower = &g[..g.len() - 1];
    let ac = reference(lower, al, bl);
    let db = reference(lower, &conjugate(br), ar);
    let da = reference(lower, br, al);
    let bc = reference(lower, ar, &conjugate(bl));
    ac.iter()
        .zip(db)
        .map(|(x, y)| x + i64::from(g[g.len() - 1]) * y)
        .chain(da.iter().zip(bc).map(|(x, y)| x + y))
        .collect()
}
fn signatures() -> Vec<Signature> {
    let mut out = Vec::new();
    for levels in 0..=4 {
        for mut code in 0..3_usize.pow(levels) {
            let mut g = Vec::new();
            for _ in 0..levels {
                g.push([-1, 0, 1][code % 3]);
                code /= 3;
            }
            out.push(Signature::new(&g).unwrap());
        }
    }
    for g in [
        &[-1, -1, -1, -1, -1][..],
        &[0, 1, -1, 0, 1],
        &[-1, -1, -1, -1, -1, -1],
        &[1, 0, -1, 1, 0, -1],
        &[0, 0, 0, 0, 0, 0],
    ] {
        out.push(Signature::new(g).unwrap());
    }
    out
}
fn basis_sweep(s: &Signature) {
    let n = s.dim();
    let g = s.gammas();
    for i in 0..n {
        for j in 0..n {
            let mut a = vec![0; n];
            let mut b = a.clone();
            a[i] = 1;
            b[j] = 1;
            let expected = reference(g, &a, &b);
            let (sign, index) = cd::basis_product(s, i, j).unwrap();
            let mut got = vec![0; n];
            got[index] = i64::from(sign);
            assert_eq!(got, expected, "{g:?} {i} {j}");
        }
    }
}
// Given all signatures through level four and five larger samples, when basis pairs,
// ten fresh products and identities replay, then exact independent results agree.
#[test]
fn signature_sweep() {
    for s in signatures() {
        let n = s.dim();
        let g = s.gammas();
        basis_sweep(&s);
        for seed in 1..=10 {
            let a: Vec<i64> = (0..n)
                .map(|i| (i64::try_from(i).unwrap() * 7 + seed * 11) % 13 - 6)
                .collect();
            let b: Vec<i64> = (0..n)
                .map(|i| (i64::try_from(i).unwrap() * 11 + seed * 3) % 17 - 8)
                .collect();
            let expected = reference(g, &a, &b);
            let got = common::binary(&s, &a, &b, cd::mul::<i64>).unwrap();
            assert_eq!(got, expected);
            exact_relations(&s, &a, &b);
            let ca = common::unary(&s, &a, n, cd::conj::<i64>).unwrap();
            assert_eq!(common::unary(&s, &ca, n, cd::conj::<i64>).unwrap(), a);
            let cb = common::unary(&s, &b, n, cd::conj::<i64>).unwrap();
            assert_eq!(
                common::unary(&s, &got, n, cd::conj::<i64>).unwrap(),
                reference(g, &cb, &ca)
            );
            let norm: i64 = a
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    let w: i64 = g
                        .iter()
                        .enumerate()
                        .filter(|(k, _)| i & (1 << k) != 0)
                        .map(|(_, v)| -i64::from(*v))
                        .product();
                    w * x * x
                })
                .sum();
            assert_eq!(cd::norm(&s, &a).unwrap(), norm);
            let mut real = vec![0; n];
            real[0] = norm;
            assert_eq!(reference(g, &a, &ca), real);
            let sum: Vec<_> = a.iter().zip(&b).map(|(x, y)| x + y).collect();
            let lhs = common::binary(&s, &a, &sum, cd::mul::<i64>).unwrap();
            let aa = reference(g, &a, &a);
            assert_eq!(
                lhs,
                aa.iter()
                    .zip(&expected)
                    .map(|(x, y)| x + y)
                    .collect::<Vec<_>>()
            );
            for kind in ["f32", "f64"] {
                let args: Vec<Vec<f64>> = [&a, &b]
                    .iter()
                    .map(|v| {
                        v.iter()
                            .map(|x| f64::from(i32::try_from(*x).unwrap()))
                            .collect()
                    })
                    .collect();
                let result = if kind == "f32" {
                    let rounded: Vec<Vec<f32>> = args
                        .iter()
                        .map(|v| v.iter().map(|x| <f32 as Float>::from_f64(*x)).collect())
                        .collect();
                    call("mul", &s, &rounded)
                        .unwrap()
                        .into_iter()
                        .map(f64::from)
                        .collect()
                } else {
                    call("mul", &s, &args).unwrap()
                };
                for (x, y) in result.iter().zip(&expected) {
                    assert_eq!(x.to_bits(), f64::from(i32::try_from(*y).unwrap()).to_bits());
                }
            }
        }
    }
}

fn invalid_name<T: core::fmt::Debug>(result: &Result<T, Error>, expected: &str) {
    assert!(
        matches!(result, Err(Error::InvalidInput { name, .. }) if *name == expected),
        "expected InvalidInput:{expected}: {result:?}"
    );
}
fn input_names(name: &str, count: usize) -> Vec<&str> {
    if count == 0 {
        return vec![];
    }
    if name.starts_with("dual_") {
        return if count == 2 {
            vec!["x", "p"]
        } else {
            vec!["x"]
        };
    }
    match name {
        "split_from_polar" => vec!["rho", "phi"],
        "from_null_basis" => vec!["p"],
        "cross7" => vec!["u", "v"],
        "split_quaternion_from_matrix" => vec!["m"],
        "split_quaternion_to_matrix" | "split_quaternion_kind" => vec!["q"],
        "powf" => vec!["a", "p"],
        n if n.starts_with("moufang_") => vec!["x", "y", "z"],
        n if n.starts_with("split_") || n == "to_null_basis" => vec!["z"],
        _ => vec!["a", "b", "c"].into_iter().take(count).collect(),
    }
}
// Given each floating argument/coefficient, when NaN or either infinity is inserted,
// then InvalidInput names that argument at both precisions, including argument order.
fn special_values<T: Float>() {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let mut seen = std::collections::BTreeSet::new();
    let kind = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    for r in table.rows.iter().filter(|r| r[0] == kind) {
        if !seen.insert(&r[1]) || r[1] == "basis_product" {
            continue;
        }
        let mut s = common::sig(&r[3]);
        let mut args = row_arguments::<T>(&table, r);
        let names = input_names(&r[1], args.len());
        if names.first() == Some(&"a") || r[1].starts_with("moufang_") {
            s = Signature::standard(6).unwrap();
            for (i, arg) in args.iter_mut().enumerate() {
                if r[1] != "powf" || i == 0 {
                    arg.resize(s.dim(), T::ZERO);
                }
            }
        }
        for (i, arg) in args.iter().enumerate() {
            for j in 0..arg.len() {
                for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                    let mut changed = args.clone();
                    changed[i][j] = T::from_f64(bad);
                    invalid_name(&call(&r[1], &s, &changed), names[i]);
                }
            }
        }
        if !args.is_empty() {
            let mut changed = args;
            for arg in &mut changed {
                arg.fill(T::from_f64(f64::NAN));
            }
            invalid_name(&call(&r[1], &s, &changed), names[0]);
        }
    }
    assert_eq!(seen.len(), 55);
}
#[test]
fn special_values_f64() {
    special_values::<f64>();
}
#[test]
fn special_values_f32() {
    special_values::<f32>();
}

// Bareiss elimination is exact: no determinant is obtained from code under test.
fn determinant(mut a: Vec<i128>, n: usize) -> i128 {
    let mut previous = 1;
    let mut sign = 1;
    for k in 0..n - 1 {
        let Some(pivot) = (k..n).find(|i| a[i * n + k] != 0) else {
            return 0;
        };
        if pivot != k {
            for j in 0..n {
                a.swap(k * n + j, pivot * n + j);
            }
            sign = -sign;
        }
        let p = a[k * n + k];
        for i in k + 1..n {
            for j in k + 1..n {
                let numerator = a[i * n + j] * p - a[i * n + k] * a[k * n + j];
                assert_eq!(numerator % previous, 0);
                a[i * n + j] = numerator / previous;
            }
        }
        previous = p;
    }
    sign * a[n * n - 1]
}
// Given fresh composition-algebra elements, when matrix determinants are computed
// independently, then det L(a)=det R(a)=N(a)^(n/2), with the specified trace.
#[test]
fn determinants_and_matrix_actions() {
    for s in [
        Signature::COMPLEX,
        Signature::QUATERNION,
        Signature::OCTONION,
        Signature::SPLIT_QUATERNION,
        Signature::SPLIT_OCTONION,
    ] {
        let n = s.dim();
        for seed in 1..=10 {
            let a: Vec<i64> = (0..n)
                .map(|i| (i64::try_from(i).unwrap() * 3 + seed) % 7 - 3)
                .collect();
            let b: Vec<i64> = a.iter().rev().copied().collect();
            let norm = i128::from(cd::norm(&s, &a).unwrap());
            for (side, f) in [
                matrix::left_mul_matrix::<i64>,
                matrix::right_mul_matrix::<i64>,
            ]
            .into_iter()
            .enumerate()
            {
                let m = common::unary(&s, &a, n * n, f).unwrap();
                assert_eq!(
                    determinant(m.iter().map(|x| i128::from(*x)).collect(), n),
                    norm.pow(u32::try_from(n / 2).unwrap())
                );
                assert_eq!(
                    (0..n).map(|i| m[i * n + i]).sum::<i64>(),
                    i64::try_from(n).unwrap() * a[0]
                );
                let action: Vec<i64> = m
                    .chunks(n)
                    .map(|row| row.iter().zip(&b).map(|(x, y)| x * y).sum())
                    .collect();
                let ab = reference(s.gammas(), &a, &b);
                let ba = reference(s.gammas(), &b, &a);
                assert_eq!(action, if side == 0 { ab } else { ba });
            }
            if n == 4 && s == Signature::SPLIT_QUATERNION {
                let m = split_quaternion::split_quaternion_to_matrix(&common::arr(&a)).unwrap();
                assert_eq!(i128::from(m[0] * m[3] - m[1] * m[2]), norm);
                assert_eq!(m[0] + m[3], 2 * a[0]);
            }
        }
    }
}
type DualFn<T> = fn(&[T; 2]) -> Result<[T; 2], Error>;
fn chain_rules<T: Float>() {
    for a in [-0.75, -0.125, 0.0, 0.375, 0.875] {
        let a = T::from_f64(a);
        let x = [a, T::from_f64(1.375)];
        let nested = dual::dual_sin(&dual::dual_sinh(&x).unwrap()).unwrap();
        for (got, want) in nested
            .into_iter()
            .zip([a.sinh().sin(), a.sinh().cos() * a.cosh() * x[1]])
        {
            assert!(common::close(got, want, 16.0 * (1.0 + a.cosh().to_f64())));
        }
        let pairs: [(DualFn<T>, DualFn<T>); 2] = [
            (dual::dual_sinh::<T>, dual::dual_asinh::<T>),
            (dual::dual_cosh::<T>, dual::dual_acosh::<T>),
        ];
        for (forward, backward) in pairs {
            if a <= T::ZERO {
                continue;
            }
            let back = backward(&forward(&x).unwrap()).unwrap();
            // The inverse derivative amplifies input error by coth(a) for acosh(cosh(a)).
            let condition = a.cosh().to_f64() / a.sinh().to_f64();
            for (got, want) in back.into_iter().zip(x) {
                assert!(common::close(
                    got,
                    want,
                    16.0 * (2.0 + condition * condition)
                ));
            }
        }
        let asin = dual::dual_asin(&x).unwrap();
        let acos = dual::dual_acos(&x).unwrap();
        assert!(common::close(asin[0] + acos[0], T::PI * T::HALF, 32.0));
        assert!(common::close(asin[1] + acos[1], T::ZERO, 32.0));
    }
    for a in [-1.0e6, -1.0e3, -30.0, 30.0, 1.0e3, 1.0e6] {
        let x = [T::from_f64(a), T::ONE];
        let tanh = dual::dual_tanh(&x).unwrap();
        assert!(common::close(tanh[0], T::from_f64(a.signum()), 16.0));
        assert!(
            tanh[1].to_f64().abs()
                <= 4.0 * (-2.0 * a.abs()).exp() * (1.0 + 16.0 * common::eps::<T>())
        );
        let atan = dual::dual_atan(&x).unwrap();
        assert!(
            (atan[0].to_f64() - a.signum() * core::f64::consts::FRAC_PI_2).abs()
                <= 1.0 / a.abs() + 16.0 * common::eps::<T>()
        );
    }
}
#[test]
fn chain_rules_f64() {
    chain_rules::<f64>();
}
#[test]
fn chain_rules_f32() {
    chain_rules::<f32>();
}

fn slice_call<T: Float>(
    name: &str,
    s: &Signature,
    a: &[Vec<T>],
    out: &mut [T],
) -> Result<(), Error> {
    macro_rules! unary { ($module:ident; $($f:ident),*) => {$(if name == stringify!($f) { return $module::$f(s,&a[0],out); })*}; }
    macro_rules! binary { ($module:ident; $($f:ident),*) => {$(if name == stringify!($f) { return $module::$f(s,&a[0],&a[1],out); })*}; }
    macro_rules! ternary { ($module:ident; $($f:ident),*) => {$(if name == stringify!($f) { return $module::$f(s,&a[0],&a[1],&a[2],out); })*}; }
    unary!(cd; conj);
    unary!(division; inverse);
    unary!(exp_log; exp,ln,sin,cos,sinh,cosh);
    unary!(matrix; left_mul_matrix,right_mul_matrix);
    binary!(cd; mul);
    binary!(division; div_right,div_left,commutator);
    ternary!(division; associator,moufang_left,moufang_middle,moufang_right);
    assert_eq!(name, "powf");
    exp_log::powf(s, &a[0], a[1][0], out)
}
// Given every slice API at REAL and dimension 64, when inputs/outputs are short,
// oversized, relocated or dirty, then exact argument errors or identical bits result.
fn slice_contracts<T: Float>() {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    for name in [
        "mul",
        "conj",
        "norm",
        "inverse",
        "div_right",
        "div_left",
        "commutator",
        "associator",
        "moufang_left",
        "moufang_middle",
        "moufang_right",
        "exp",
        "ln",
        "powf",
        "sin",
        "cos",
        "sinh",
        "cosh",
        "left_mul_matrix",
        "right_mul_matrix",
        "is_zero_divisor_pair",
    ] {
        let row = table.rows.iter().find(|r| r[1] == name).unwrap();
        for s in [Signature::REAL, Signature::standard(6).unwrap()] {
            let mut args = row_arguments::<T>(&table, row);
            for a in &mut args {
                *a = vec![T::ZERO; s.dim()];
                a[0] = T::from_f64(1.375);
            }
            if name == "powf" {
                args[1] = vec![T::from_f64(1.25)];
            }
            let expected = call(name, &s, &args).unwrap();
            for i in 0..args.len() {
                if name == "powf" && i == 1 {
                    continue;
                }
                for length in [s.dim() - 1, s.dim() + 1] {
                    let mut changed = args.clone();
                    changed[i].resize(length, T::ZERO);
                    invalid_name(&call(name, &s, &changed), input_names(name, args.len())[i]);
                }
            }
            if ["norm", "is_zero_divisor_pair"].contains(&name) {
                continue;
            }
            let size = expected.len();
            invalid_name(
                &slice_call(name, &s, &args, &mut vec![T::ZERO; size - 1]),
                "out",
            );
            let mut dirty = vec![T::from_f64(f64::NAN); size + 1];
            dirty[size] = T::from_f64(7.25);
            slice_call(name, &s, &args, &mut dirty).unwrap();
            for (got, want) in dirty.iter().zip(&expected) {
                assert_eq!(got.to_f64().to_bits(), want.to_f64().to_bits());
            }
            assert_eq!(dirty[size].to_f64().to_bits(), 7.25_f64.to_bits());
            let relocated: Vec<Vec<T>> = args
                .iter()
                .map(|a| {
                    let mut v = vec![T::ZERO];
                    v.extend(a);
                    v[1..].to_vec()
                })
                .collect();
            let repeated = call(name, &s, &relocated).unwrap();
            for (got, want) in repeated.iter().zip(expected) {
                assert_eq!(got.to_f64().to_bits(), want.to_f64().to_bits());
            }
        }
    }
}
#[test]
fn slice_contracts_f64() {
    slice_contracts::<f64>();
}
#[test]
fn slice_contracts_f32() {
    slice_contracts::<f32>();
}

// Recompute the five defining polynomial identities from independently doubled basis pairs.
fn property_reference(s: &Signature) {
    let n = s.dim();
    let g = s.gammas();
    let signs: Vec<Vec<i64>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| {
                    let mut a = vec![0; n];
                    let mut b = a.clone();
                    a[i] = 1;
                    b[j] = 1;
                    reference(g, &a, &b)[i ^ j]
                })
                .collect()
        })
        .collect();
    let assoc = |i: usize, j: usize, k: usize| {
        signs[i][j] * signs[i ^ j][k] - signs[j][k] * signs[i][j ^ k]
    };
    let mut flags = [true; 5];
    for i in 0..n {
        for j in 0..n {
            flags[0] &= signs[i][j] == signs[j][i];
            for k in 0..n {
                let a = assoc(i, j, k);
                flags[1] &= a == 0;
                flags[2] &= a + assoc(j, i, k) == 0 && a + assoc(i, k, j) == 0;
                flags[3] &= a + assoc(k, j, i) == 0;
            }
        }
    }
    let weights: Vec<i64> = (0..n)
        .map(|i| {
            g.iter()
                .enumerate()
                .filter(|(k, _)| i & (1 << k) != 0)
                .map(|(_, v)| -i64::from(*v))
                .product()
        })
        .collect();
    for i in 0..n {
        for j in 0..n {
            flags[4] &= weights[i ^ j] * signs[i][j] * signs[i][j] == weights[i] * weights[j];
            for k in i + 1..n {
                let l = j ^ i ^ k;
                if l > j {
                    flags[4] &= weights[i ^ j] * signs[i][j] * signs[k][l]
                        + weights[i ^ l] * signs[i][l] * signs[k][j]
                        == 0;
                }
            }
        }
    }
    assert_eq!(
        flags,
        [
            properties::is_commutative(s),
            properties::is_associative(s),
            properties::is_alternative(s),
            properties::is_flexible(s),
            properties::is_composition(s)
        ],
        "{g:?}"
    );
}
#[test]
fn fresh_property_table() {
    for s in signatures() {
        property_reference(&s);
    }
}

// Given representable finite extremes, when every floating argument is varied,
// then calls return finite coefficients or the documented error variant (never InvalidInput
// for a finite coefficient, except the nonnegative rho argument).
fn finite_extremes<T: Float>() {
    let table = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    let mut seen = std::collections::BTreeSet::new();
    for r in &table.rows {
        if !matches!(r[0].as_str(), "f64" | "f32") || !seen.insert(&r[1]) || r[1] == "basis_product"
        {
            continue;
        }
        let s = common::sig(&r[3]);
        let args = row_arguments::<T>(&table, r);
        let tiny = if T::MANTISSA_DIGITS == 53 {
            f64::from_bits(1)
        } else {
            f64::from(f32::from_bits(1))
        };
        for i in 0..args.len() {
            for j in 0..args[i].len() {
                for value in [0.0, -0.375, tiny, T::MIN_POSITIVE.to_f64(), T::MAX.to_f64()] {
                    let mut a = args.clone();
                    a[i][j] = T::from_f64(value);
                    match call(&r[1], &s, &a) {
                        Ok(out) => assert!(out.iter().all(|v| v.is_finite())),
                        Err(Error::NoValue { .. }) => {}
                        Err(Error::InvalidInput { name: "rho", .. }) => {
                            assert!(value < 0.0 && r[1] == "split_from_polar");
                        }
                        other => panic!("{} {i} {j} {value}: {other:?}", r[1]),
                    }
                }
            }
        }
    }
    assert_eq!(seen.len(), 55);
}
#[test]
fn finite_extremes_f64() {
    finite_extremes::<f64>();
}
#[test]
fn finite_extremes_f32() {
    finite_extremes::<f32>();
}

fn exact_relations(s: &Signature, a: &[i64], b: &[i64]) {
    let n = s.dim();
    let g = s.gammas();
    let ab = reference(g, a, b);
    let ba = reference(g, b, a);
    let comm = common::binary(s, a, b, division::commutator::<i64>).unwrap();
    assert_eq!(
        comm,
        ab.iter().zip(&ba).map(|(x, y)| x - y).collect::<Vec<_>>()
    );
    let c: Vec<i64> = b.iter().rev().copied().collect();
    let left = reference(g, &ab, &c);
    let right = reference(g, a, &reference(g, b, &c));
    assert_eq!(
        common::ternary(s, a, b, &c, division::associator::<i64>).unwrap(),
        left.iter()
            .zip(right)
            .map(|(x, y)| x - y)
            .collect::<Vec<_>>()
    );
    let mut unit = vec![0; n];
    unit[0] = 1;
    assert_eq!(common::binary(s, a, &unit, cd::mul::<i64>).unwrap(), a);
    if properties::is_composition(s) {
        assert_eq!(
            cd::norm(s, &ab).unwrap(),
            cd::norm(s, a).unwrap() * cd::norm(s, b).unwrap()
        );
    }
    if n == 8 && g.iter().all(|x| *x == -1) {
        for f in [
            division::moufang_left::<i64>,
            division::moufang_middle::<i64>,
            division::moufang_right::<i64>,
        ] {
            assert_eq!(common::ternary(s, a, b, &c, f).unwrap(), vec![0; n]);
        }
    }
    if n <= 8 && g.iter().all(|x| *x == -1) && a.iter().any(|x| *x != 0) {
        inverse_residual::<f64>(s, a);
        inverse_residual::<f32>(s, a);
    }
}

fn commuting_exponentials<T: Float>() {
    for s in signatures() {
        let n = s.dim();
        let mut a = vec![T::ZERO; n];
        a[0] = T::from_f64(0.0625);
        for value in &mut a[1..] {
            *value = T::from_f64(0.03125);
        }
        let b: Vec<T> = a.iter().map(|x| *x * T::HALF).collect();
        let sum: Vec<T> = a.iter().zip(&b).map(|(x, y)| *x + *y).collect();
        let x = common::unary(&s, &a, n, exp_log::exp::<T>).unwrap();
        let y = common::unary(&s, &b, n, exp_log::exp::<T>).unwrap();
        let want = common::unary(&s, &sum, n, exp_log::exp::<T>).unwrap();
        let got = common::binary(&s, &x, &y, cd::mul::<T>).unwrap();
        let magnitude = sum.iter().map(|v| v.to_f64().abs()).sum::<f64>();
        // In the coefficient 1-norm, multiplication is submultiplicative for |g|<=1.
        // Each exp contributes <=16 eps*(n+2+||a||_1)*exp(||a||_1), the product
        // adds gamma_(2n)*exp(||a+b||_1). Sum both inputs and the reference exp.
        let nf = f64::from(u32::try_from(n).unwrap());
        let bound =
            common::eps::<T>() * magnitude.exp() * (48.0 * (nf + 2.0 + magnitude) + 2.0 * nf);
        for (v, w) in got.iter().zip(want) {
            assert!(common::within((v.to_f64() - w.to_f64()).abs(), bound));
        }
        let zero = common::unary(&s, &vec![T::ZERO; n], n, exp_log::exp::<T>).unwrap();
        for (i, v) in zero.iter().enumerate() {
            assert_eq!(v.to_f64().to_bits(), f64::from(u8::from(i == 0)).to_bits());
        }
    }
}
#[test]
fn commuting_exponentials_f64() {
    commuting_exponentials::<f64>();
}
#[test]
fn commuting_exponentials_f32() {
    commuting_exponentials::<f32>();
}

// Given regenerated references, when their inputs are rounded to the replay type,
// then none repeats an original fixture input or another fresh input.
#[test]
fn fresh_inputs_are_novel() {
    let fresh = common::Table::read_file("../sverif/generated/fresh_points.tsv");
    for kind in ["f64", "f32"] {
        let rounded = |args: Vec<Vec<f64>>| {
            args.into_iter()
                .map(|a| {
                    a.into_iter()
                        .map(|x| {
                            if kind == "f32" {
                                f64::from(<f32 as Float>::from_f64(x)).to_bits()
                            } else {
                                x.to_bits()
                            }
                        })
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        };
        let mut seen = std::collections::BTreeSet::new();
        for file in ["exact.tsv", "values.tsv", "values_f32.tsv"] {
            let table = common::Table::read_file(file);
            for r in table.rows {
                seen.insert((
                    r[0].clone(),
                    r[2].clone(),
                    rounded(common::float_args::<f64>(&r[3])),
                ));
            }
        }
        for r in fresh.rows.iter().filter(|r| r[0] == kind) {
            assert!(
                seen.insert((
                    r[1].clone(),
                    r[3].clone(),
                    rounded(row_arguments::<f64>(&fresh, r))
                )),
                "duplicate {r:?}"
            );
        }
    }
}

fn inverse_residual<T: Float>(s: &Signature, a: &[i64]) {
    let a: Vec<T> = a
        .iter()
        .map(|x| T::from_f64(f64::from(i32::try_from(*x).unwrap()) / 16.0))
        .collect();
    let inverse = common::unary(s, &a, s.dim(), division::inverse::<T>).unwrap();
    let back = common::binary(s, &a, &inverse, cd::mul::<T>).unwrap();
    // Definite norm: kappa=1. PLAN inverse residual bound is 4n eps (kappa+1).
    let bound = 8.0 * f64::from(u32::try_from(s.dim()).unwrap()) * common::eps::<T>();
    for (i, x) in back.iter().enumerate() {
        assert!(common::within(
            (x.to_f64() - f64::from(u8::from(i == 0))).abs(),
            bound
        ));
    }
}
#[test]
fn fresh_fixed_array_integer_relations() {
    for seed in 1..=20 {
        let u: [i64; 7] =
            core::array::from_fn(|i| (i64::try_from(i).unwrap() * 7 + seed * 11) % 13 - 6);
        let v: [i64; 7] =
            core::array::from_fn(|i| (i64::try_from(i).unwrap() * 3 + seed * 5) % 17 - 8);
        let a: Vec<_> = core::iter::once(0).chain(u).collect();
        let b: Vec<_> = core::iter::once(0).chain(v).collect();
        assert_eq!(
            matrix::cross7(&u, &v).unwrap().as_slice(),
            &reference(&[-1, -1, -1], &a, &b)[1..]
        );
        let z = [u[0], u[1]];
        assert_eq!(
            split_complex::to_null_basis(&z).unwrap(),
            [z[0] + z[1], z[0] - z[1]]
        );
        let q = [u[0], u[1], u[2], u[3]];
        let r = [v[0], v[1], v[2], v[3]];
        let mq = split_quaternion::split_quaternion_to_matrix(&q).unwrap();
        let mr = split_quaternion::split_quaternion_to_matrix(&r).unwrap();
        let product = reference(&[-1, 1], &q, &r);
        let want = [
            mq[0] * mr[0] + mq[1] * mr[2],
            mq[0] * mr[1] + mq[1] * mr[3],
            mq[2] * mr[0] + mq[3] * mr[2],
            mq[2] * mr[1] + mq[3] * mr[3],
        ];
        assert_eq!(
            split_quaternion::split_quaternion_to_matrix(&common::arr(&product)).unwrap(),
            want
        );
    }
}

fn boundary_errors<T: Float>() {
    for real in [T::ZERO, -T::MIN_POSITIVE] {
        let x = [real, T::ZERO];
        assert!(matches!(dual::dual_sqrt(&x), Err(Error::NoValue { .. })));
        assert!(matches!(
            dual::dual_powf(&x, T::ZERO),
            Err(Error::NoValue { .. })
        ));
    }
    for real in [-T::ONE, T::ONE] {
        let x = [real, T::ZERO];
        for f in [
            dual::dual_asin::<T>,
            dual::dual_acos::<T>,
            dual::dual_atanh::<T>,
        ] {
            assert!(matches!(f(&x), Err(Error::NoValue { .. })));
        }
    }
    assert!(matches!(
        dual::dual_acosh(&[T::ONE, T::ZERO]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        dual::dual_ln_1p(&[-T::ONE, T::ZERO]),
        Err(Error::NoValue { .. })
    ));
    split_boundary_errors::<T>();
}
fn split_boundary_errors<T: Float>() {
    for a in [[T::ZERO, T::ZERO], [-T::ONE, T::ZERO], [T::ONE, T::ONE]] {
        assert!(matches!(
            common::unary(&Signature::SPLIT_COMPLEX, &a, 2, exp_log::ln::<T>),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            split_complex::split_polar(&a),
            Err(Error::NoValue { .. })
        ));
    }
    for a in [[T::ZERO, T::ZERO], [T::ONE, T::ONE], [T::ONE, -T::ONE]] {
        let root = split_complex::split_sqrt(&a).unwrap();
        let square = common::binary(&Signature::SPLIT_COMPLEX, &root, &root, cd::mul::<T>).unwrap();
        for (got, want) in square.iter().zip(a) {
            assert!(common::close(*got, want, 16.0));
        }
    }
    invalid_name(&split_complex::split_from_polar(-T::ONE, T::ZERO), "rho");
}
#[test]
fn boundary_errors_f64() {
    boundary_errors::<f64>();
}
#[test]
fn boundary_errors_f32() {
    boundary_errors::<f32>();
}

// Given each public item doc comment, when compared with its spec and the Error type, then error,
// range and provenance statements agree (D6.4).
#[test]
fn doc_comments_agree_with_specs() {
    let error_source = include_str!("../src/error.rs");
    for source in [
        include_str!("../src/cd.rs"),
        include_str!("../src/division.rs"),
        include_str!("../src/dual.rs"),
        include_str!("../src/exp_log.rs"),
        include_str!("../src/matrix.rs"),
        include_str!("../src/properties.rs"),
        include_str!("../src/split_complex.rs"),
        include_str!("../src/split_quaternion.rs"),
    ] {
        let mut docs = String::new();
        for line in source.lines() {
            if let Some(doc) = line.strip_prefix("///") {
                docs.push_str(doc);
                docs.push('\n');
            } else if let Some(signature) = line.strip_prefix("pub fn ") {
                let name = signature.split(['<', '(']).next().unwrap();
                if signature.contains("Result<") {
                    assert!(docs.contains("# Errors"), "{name}: no Errors section");
                    let errors = docs.split("# Errors").nth(1).unwrap();
                    assert!(
                        errors.contains("Error::InvalidInput") || errors.contains("Error::NoValue"),
                        "{name}: Errors names no variant"
                    );
                }
                for variant in docs.split("Error::").skip(1) {
                    let variant: String = variant
                        .chars()
                        .take_while(char::is_ascii_alphanumeric)
                        .collect();
                    assert!(
                        error_source.contains(&format!("    {variant} ")),
                        "{name}: unknown variant {variant}"
                    );
                }
                assert!(docs.contains("**Range:**"), "{name}: no range");
                if docs.contains("(0–6 levels)") {
                    assert_eq!(ricemath_algebras::MAX_LEVELS, 6, "{name}: range text");
                }
                // Provenance: no source text was read, so the doc says `read: none` and
                // `locator: missing`, as every citation of the specs does.
                let citation = docs.split("Citation:").nth(1).unwrap_or("");
                assert!(
                    citation.contains("read: none") && citation.contains("locator: missing"),
                    "{name}: provenance statement"
                );
                docs.clear();
            } else if !line.starts_with("#[") {
                docs.clear();
            }
        }
    }
}

// Given each citation locator in the specs, when compared with the read field, then none names an
// unread locator (D6.7).
#[test]
fn citation_locators_match_read_field() {
    let mut count = 0;
    for entry in std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/spec")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "yaml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (i, line) in lines.iter().enumerate() {
            let Some(locator) = line.trim().strip_prefix("locator:") else {
                continue;
            };
            let read = lines
                .get(i + 1)
                .and_then(|l| l.trim().strip_prefix("read:"))
                .map_or_else(
                    || panic!("{}: locator without read", path.display()),
                    str::trim,
                );
            let locator = locator.trim().trim_matches('"');
            count += 1;
            if read == "none" {
                assert!(
                    locator == "missing" || locator.contains("documentation only"),
                    "{}: read none but locator {locator}",
                    path.display()
                );
            } else {
                assert!(
                    read == "direct" || read == "via",
                    "{}: unknown read value {read}",
                    path.display()
                );
            }
        }
    }
    assert!(count > 0);
}

// Scope added since 2026-12-07 (D2.25 to D2.28, D3.18, D3.19, D4.24, D4.25, D7.10).
mod added {
    use super::common;
    use ricemath_algebras::Error;
    use ricemath_algebras::rotation::{self as rot, EulerOrder};

    fn q4(v: &[f64]) -> [f64; 4] {
        common::arr(v)
    }
    fn v3(v: &[f64]) -> [f64; 3] {
        common::arr(v)
    }
    fn close(got: &[f64], r: &[String], t: &common::Table, what: &str) {
        let expected = common::nums(&r[t.col("o")]);
        let scale = common::nums(&r[t.col("scale")]);
        assert_eq!(got.len(), expected.len(), "{what}");
        let k = common::num(&r[t.col("k")]);
        for ((g, e), s) in got.iter().zip(&expected).zip(&scale) {
            assert!(
                common::within((g - e).abs(), k * f64::EPSILON * s),
                "{what}: {r:?}: got {g} expected {e}"
            );
        }
    }
    fn input(r: &[String], t: &common::Table, name: &str) -> Vec<f64> {
        common::nums(&r[t.col(name)])
    }

    // Given the added rows, when the rotation functions run, then they match mpmath within 256 eps (D2.25 to D2.28).
    #[test]
    fn fresh_added_points_match() {
        let t = common::Table::read_file("../sverif/generated/fresh_points.tsv");
        let mut names = std::collections::BTreeSet::new();
        for r in t.rows.iter().filter(|r| r[0] == "added") {
            names.insert(r[1].clone());
            let a = input(r, &t, "a");
            let b = input(r, &t, "b");
            let c = input(r, &t, "c");
            let got: Vec<f64> = match r[1].as_str() {
                "from_axis_angle" => rot::from_axis_angle(&v3(&a), b[0]).unwrap().to_vec(),
                "to_axis_angle" => {
                    let (axis, angle) = rot::to_axis_angle(&q4(&a)).unwrap();
                    vec![axis[0], axis[1], axis[2], angle]
                }
                "from_rotation_vector" => rot::from_rotation_vector(&v3(&a)).unwrap().to_vec(),
                "to_rotation_vector" => rot::to_rotation_vector(&q4(&a)).unwrap().to_vec(),
                "rotate" => rot::rotate(&q4(&a), &v3(&b)).unwrap().to_vec(),
                "rotation_to_matrix" => rot::rotation_to_matrix(&q4(&a)).unwrap().to_vec(),
                "angle_between" => vec![rot::angle_between(&q4(&a), &q4(&b)).unwrap()],
                "slerp" => rot::slerp(&q4(&a), &q4(&b), c[0]).unwrap().to_vec(),
                "from_euler" => rot::from_euler(&v3(&a), EulerOrder::Xyz).unwrap().to_vec(),
                other => panic!("unknown added function {other}"),
            };
            close(&got, r, &t, &r[1]);
        }
        assert_eq!(names.len(), 9);
        assert!(t.rows.iter().filter(|r| r[0] == "added").count() <= 400);
    }

    // Given the added rows, when compared with the fixture files, then no function of them is in a fixture (D7.10).
    #[test]
    fn fresh_added_points_are_novel() {
        let t = common::Table::read_file("../sverif/generated/fresh_points.tsv");
        for file in ["exact.tsv", "values.tsv", "values_f32.tsv"] {
            let f = common::Table::read_file(file);
            for r in t.rows.iter().filter(|r| r[0] == "added") {
                assert!(f.rows.iter().all(|x| x[2] != r[1]), "{file}: {}", r[1]);
            }
        }
    }

    fn is_invalid<T: core::fmt::Debug>(r: &Result<T, Error>) {
        assert!(matches!(r, Err(Error::InvalidInput { .. })), "{r:?}");
    }

    // Given bad inputs, when rotation functions run, then InvalidInput is returned (D3.18).
    #[test]
    fn rotation_invalid_inputs() {
        let id: [f64; 4] = [1.0, 0.0, 0.0, 0.0];
        is_invalid(&rot::rotate(&[0.0; 4], &[1.0, 0.0, 0.0]));
        is_invalid(&rot::rotate(&[f64::NAN, 0.0, 0.0, 0.0], &[1.0, 0.0, 0.0]));
        is_invalid(&rot::rotate(&id, &[f64::INFINITY, 0.0, 0.0]));
        is_invalid(&rot::from_axis_angle(&[0.0; 3], 1.0));
        is_invalid(&rot::from_axis_angle(&[1.0, 0.0, 0.0], f64::NAN));
        is_invalid(&rot::rotation_from_matrix(&[
            2.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0,
        ]));
        is_invalid(&rot::angle_between(&id, &[0.0; 4]));
        is_invalid(&rot::slerp(&id, &id, 1.5));
        is_invalid(&rot::slerp(&id, &id, f64::NAN));
        is_invalid(&rot::to_rotation_vector(&[0.0; 4]));
    }

    // Given edge inputs, when rotation functions run, then the stated values result (D3.19).
    #[test]
    fn rotation_edges() {
        let id: [f64; 4] = [1.0, 0.0, 0.0, 0.0];
        let (axis, angle) = rot::to_axis_angle(&id).unwrap();
        assert_eq!((axis, angle), ([1.0, 0.0, 0.0], 0.0));
        let half = rot::from_axis_angle(&[0.0, 0.0, 1.0], core::f64::consts::PI).unwrap();
        let (_, a) = rot::to_axis_angle(&half).unwrap();
        assert!((a - core::f64::consts::PI).abs() < 4.0 * f64::EPSILON);
        let anti = rot::angle_between(&id, &[-1.0, 0.0, 0.0, 0.0]).unwrap();
        assert!(
            anti.abs() < 1e-15,
            "antipodal signs are the same rotation: {anti}"
        );
        let big = f64::MAX / 2.0;
        let r = rot::rotate(&[big, 0.0, 0.0, 0.0], &[1.0, 2.0, 3.0]).unwrap();
        assert_eq!(r, [1.0, 2.0, 3.0]);
        let (_, lock) = rot::to_euler(
            &rot::from_euler(&[0.3, core::f64::consts::FRAC_PI_2, 0.2], EulerOrder::Xyz).unwrap(),
            EulerOrder::Xyz,
        )
        .unwrap();
        assert!(lock);
        let near: [f64; 4] = [1.0, 1e-9, 0.0, 0.0];
        let s = rot::slerp(&id, &near, 0.5).unwrap();
        assert!((s[1] - 5e-10).abs() < 1e-15 && s.iter().all(|x| x.is_finite()));
    }

    // Given quaternions, when round-tripped, then they agree up to sign and slerp is unit (D4.24, D4.25).
    #[test]
    fn rotation_properties() {
        let q = rot::from_axis_angle(&[0.3, -0.5, 0.8], 1.2).unwrap();
        let m = rot::rotation_to_matrix(&q).unwrap();
        let back = rot::rotation_from_matrix(&m).unwrap();
        let sign: f64 = if back[0] * q[0] < 0.0 { -1.0 } else { 1.0 };
        for i in 0..4 {
            assert!((sign * back[i] - q[i]).abs() < 256.0 * f64::EPSILON);
        }
        let e = rot::from_euler(&[0.4, -0.7, 1.1], EulerOrder::Zyx).unwrap();
        let (ang, lock) = rot::to_euler(&e, EulerOrder::Zyx).unwrap();
        assert!(!lock);
        for (g, w) in ang.iter().zip([0.4_f64, -0.7, 1.1]) {
            assert!((g - w).abs() < 1e-12, "{ang:?}");
        }
        let a = rot::from_axis_angle(&[1.0, 0.0, 0.0], 0.2).unwrap();
        let b = rot::from_axis_angle(&[0.0, 1.0, 0.0], 1.9).unwrap();
        let total = rot::angle_between(&a, &b).unwrap();
        for t in [0.0, 0.1, 0.5, 0.9, 1.0] {
            let s = rot::slerp(&a, &b, t).unwrap();
            let n: f64 = s.iter().map(|x| x * x).sum();
            assert!((n - 1.0).abs() < 8.0 * f64::EPSILON);
            let part = rot::angle_between(&s, &a).unwrap();
            assert!(
                (part - t * total).abs() < 1e-7,
                "t {t}: {part} vs {}",
                t * total
            );
        }
    }
}

// Given numeric and tagged oracle rows, when novelty keys are built, then typed
// fields survive and the caller's rounding still determines numeric equality (F6).
#[test]
fn generator_keys_accept_tagged_arguments() {
    let code = r"
import ast, pathlib, struct
source = pathlib.Path('tools/sverif/fresh_points.py').read_text()
node = next(n for n in ast.parse(source).body if isinstance(n, ast.FunctionDef) and n.name == 'key')
namespace = {}
exec(compile(ast.Module(body=[node], type_ignores=[]), '<novelty-key>', 'exec'), namespace)
key = namespace['key']
a = ['evaluate', 'case', '-', 'angles|1;2', '-']
b = ['evaluate', 'case', '-', 'angles|1.0;2.0', '-']
assert key(a, float) == key(b, float)
b[3] = 'matrix|1;2'
assert key(a, float) != key(b, float)
a[3], b[3] = 'angles|1.00000001', 'angles|1.0'
def f32(v):
    return struct.unpack('f', struct.pack('f', float(v)))[0]
assert key(a, f32) == key(b, f32)
assert key(a, float) != key(b, float)
count = 0
for path in pathlib.Path('tests/fixtures').glob('*.tsv'):
    for line in path.read_text().splitlines():
        if line and not line.startswith(('#', 'function')):
            key(line.split('\t'), float)
            count += 1
assert count > 1000
seen = set()
for path in pathlib.Path('tests/fixtures').glob('*.tsv'):
    lines = [line.split('\t') for line in path.read_text().splitlines() if line and not line.startswith('#')]
    header = lines[0]
    fn = 'function' if 'function' in header else 'fn'
    if fn not in header or 'args' not in header:
        continue
    for row in lines[1:]:
        name, packed = row[header.index(fn)], row[header.index('args')]
        if name == 'hurwitz_mul' and len(packed.split('|')) == 3:
            packed = packed.split('|', 1)[1]
        seen.add((name, key([name, '-', '-', packed], float)[2]))
added = 0
for line in pathlib.Path('tests/sverif/generated/fresh_points.tsv').read_text().splitlines():
    row = line.split('\t')
    if row[0] not in ('family', 'added'):
        continue
    added += 1
    name = {'exact_mul': 'mul_exact', 'interval_mul': 'mul_interval',
            'expression_count': 'bracketing_count', 'big_quotient': 'quotient'}.get(row[1], row[1])
    if name == 'euler_all':
        name = 'from_euler_' + row[2]
    packed = '|'.join(v for v in row[4:19] if v != '-')
    identity = (name, key([name, '-', '-', packed], float)[2])
    assert identity not in seen, identity
    seen.add(identity)
assert added <= 400
";
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", code])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[path = "sverif/families.rs"]
mod families;
