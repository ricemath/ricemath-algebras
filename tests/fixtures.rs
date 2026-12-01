//! Checks of the fixture files themselves: the files hold every function of the plan, the
//! tolerance factors are powers of two of at least 16, value rows and error rows have the
//! right fields, and the hard cases of `PLAN.md` have rows.

#[cfg(test)]
mod common;

use common::{Table, num, nums};

const EXACT: [&str; 17] = [
    "associator",
    "basis_product",
    "commutator",
    "conj",
    "cross7",
    "is_alternative",
    "is_associative",
    "is_commutative",
    "is_composition",
    "is_flexible",
    "left_mul_matrix",
    "mul",
    "norm",
    "right_mul_matrix",
    "split_quaternion_kind",
    "split_quaternion_to_matrix",
    "to_null_basis",
];

const FLOAT: [&str; 27] = [
    "associator",
    "commutator",
    "conj",
    "div_left",
    "div_right",
    "dual_atan",
    "dual_cos",
    "dual_cosh",
    "dual_powf",
    "dual_sin",
    "dual_sinh",
    "dual_sqrt",
    "dual_tan",
    "dual_tanh",
    "exp",
    "from_null_basis",
    "inverse",
    "ln",
    "mul",
    "norm",
    "powf",
    "split_from_polar",
    "split_polar",
    "split_quaternion_from_matrix",
    "split_quaternion_kind",
    "split_quaternion_to_matrix",
    "to_null_basis",
];

fn names(t: &Table) -> Vec<String> {
    let c = t.col("function");
    let mut f: Vec<String> = t.rows.iter().map(|r| r[c].clone()).collect();
    f.sort();
    f.dedup();
    f
}

fn has_case(t: &Table, function: &str, case: &str) -> bool {
    let (cf, cc) = (t.col("function"), t.col("case"));
    t.rows.iter().any(|r| r[cf] == function && r[cc] == case)
}

#[test]
fn exact_file_has_every_function_and_well_formed_rows() {
    let t = Table::read_file("exact.tsv");
    assert_eq!(names(&t), EXACT);
    let (ce, co, cx) = (t.col("error"), t.col("o"), t.col("x"));
    for r in &t.rows {
        if r[ce] == "-" {
            assert!(!common::exact(&r[co]).is_empty(), "{r:?}");
        } else {
            assert!(r[co] == "-" && r[cx] == "-", "{r:?}");
            assert!(
                r[ce] == "NoValue" || r[ce].starts_with("InvalidInput:"),
                "{r:?}"
            );
        }
    }
    for (f, c) in [
        ("mul", "quaternion_big"),
        ("mul", "mixed6_overflow"),
        ("conj", "octonion_min"),
        ("is_alternative", "sedenion"),
        ("left_mul_matrix", "mixed6"),
        ("to_null_basis", "overflow"),
    ] {
        assert!(has_case(&t, f, c), "{f} {c}");
    }
}

fn float_file<T: ricemath_algebras::Float>() {
    let t = Table::read::<T>();
    assert_eq!(names(&t), FLOAT);
    let (ce, co, cs, ck) = (t.col("error"), t.col("o"), t.col("scale"), t.col("k"));
    for r in &t.rows {
        if r[ce] == "-" {
            let k = num(&r[ck]);
            assert!(
                k >= 16.0 && (k.log2() - k.log2().round()).abs() < 1e-12,
                "{r:?}"
            );
            let (o, s) = (nums(&r[co]), nums(&r[cs]));
            assert!(s.len() == o.len() || s.len() == 1, "{r:?}");
            assert!(
                s.iter().all(|&v| v > 0.0) && o.iter().all(|v| v.is_finite()),
                "{r:?}"
            );
        } else {
            assert!(r[co] == "-" && r[cs] == "-" && r[ck] == "-", "{r:?}");
        }
    }
    for (f, c) in [
        ("inverse", "quaternion_big"),
        ("inverse", "quaternion_small"),
        ("exp", "dual_r0"),
        ("exp", "split_quaternion_null_v"),
        ("ln", "split_complex_near_null"),
        ("ln", "quaternion_big"),
        ("split_polar", "near_null"),
        ("dual_tanh", "large_a"),
        ("dual_atan", "large_a"),
    ] {
        assert!(has_case(&t, f, c), "{} {f} {c}", t.name);
    }
}

#[test]
fn f64_file_is_well_formed() {
    float_file::<f64>();
    assert!(has_case(&Table::read::<f64>(), "exp", "quaternion_huge_v"));
}

#[test]
fn f32_file_is_well_formed() {
    float_file::<f32>();
}
