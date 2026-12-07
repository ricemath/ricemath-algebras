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
        let got = call::<T>(&r[1], &s, &row_arguments(&table, r)).unwrap();
        for source in [&r[table.col("o")], &r[table.col("x")]] {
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
        let s = common::sig(&r[3]);
        let args = row_arguments::<T>(&table, r);
        let names = input_names(&r[1], args.len());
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
            for f in [
                matrix::left_mul_matrix::<i64>,
                matrix::right_mul_matrix::<i64>,
            ] {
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
                assert!(action == ab || action == ba);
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
