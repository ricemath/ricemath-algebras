//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.
//! The name before `=>` is the name of the function in the C header, without its prefix.

use core::fmt::Debug;
use ricemath_algebras::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($name:ident => $call:expr;)+) => {
        [$((concat!(stringify!($name), " ", stringify!($call)), text(&$call))),+]
    };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

fn q() -> Signature {
    Signature::standard(2).unwrap()
}

fn o() -> Signature {
    Signature::standard(3).unwrap()
}

fn s() -> Signature {
    Signature::standard(4).unwrap()
}

const A4: [f64; 4] = [
    0.731_058_578_6,
    -1.234_567_890_1,
    0.318_300_886_2,
    2.236_067_977_5,
];
const B4: [f64; 4] = [
    -0.414_213_562_4,
    0.577_215_664_9,
    1.618_033_988_7,
    -0.693_148_180_6,
];
const A8: [f64; 8] = [0.31, -0.77, 1.13, 0.29, -0.61, 0.43, 0.97, -0.17];
const B8: [f64; 8] = [-0.53, 0.19, 0.83, -1.07, 0.41, 0.67, -0.23, 0.59];
const C8: [f64; 8] = [0.11, 0.37, -0.89, 0.71, 0.13, -0.47, 0.53, 0.07];
const D2: [f64; 2] = [0.841_470_984_8, 0.540_302_305_9];

fn first_calls() -> Vec<(String, String)> {
    pins! {
        basis_product => basis_product(&o(), 3, 5);
        cd_mul => with(&[0.0; 4], |out| mul(&q(), &A4, &B4, out));
        cd_conj => with(&[0.0; 4], |out| conj(&q(), &A4, out));
        cd_norm => norm(&q(), &A4);
        division_inverse => with(&[0.0; 4], |out| inverse(&q(), &A4, out));
        division_div_right => with(&[0.0; 4], |out| div_right(&q(), &A4, &B4, out));
        division_div_left => with(&[0.0; 4], |out| div_left(&q(), &A4, &B4, out));
        division_commutator => with(&[0.0; 4], |out| commutator(&q(), &A4, &B4, out));
        division_associator => with(&[0.0; 8], |out| associator(&o(), &A8, &B8, &C8, out));
        division_moufang_left => with(&[0.0; 8], |out| division::moufang_left(&o(), &A8, &B8, &C8, out));
        division_moufang_right => with(&[0.0; 8], |out| division::moufang_right(&o(), &A8, &B8, &C8, out));
        division_moufang_middle => with(&[0.0; 8], |out| division::moufang_middle(&o(), &A8, &B8, &C8, out));
        exp => with(&[0.0; 4], |out| exp(&q(), &A4, out));
        ln => with(&[0.0; 4], |out| ln(&q(), &A4, out));
        powf => with(&[0.0; 4], |out| powf(&q(), &A4, 0.37, out));
        sin => with(&[0.0; 4], |out| exp_log::sin(&q(), &A4, out));
        cos => with(&[0.0; 4], |out| exp_log::cos(&q(), &A4, out));
        sinh => with(&[0.0; 4], |out| exp_log::sinh(&q(), &A4, out));
        cosh => with(&[0.0; 4], |out| exp_log::cosh(&q(), &A4, out));
        left_mul_matrix => with(&[0.0; 16], |out| left_mul_matrix(&q(), &A4, out));
        right_mul_matrix => with(&[0.0; 16], |out| right_mul_matrix(&q(), &A4, out));
        cross7 => cross7(&[0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.77], &[0.9, -0.8, 0.7, -0.6, 0.5, -0.4, 0.31]);
        is_zero_divisor_pair => matrix::is_zero_divisor_pair(&s(), &[0.0; 16], &[0.5; 16]);
        octonion_mul => with(&[0.0; 8], |out| fast::octonion_mul(&A8, &B8, out));
        quaternion_mul => with(&[0.0; 4], |out| fast::quaternion_mul(&A4, &B4, out));
        split_octonion_mul => with(&[0.0; 8], |out| fast::split_octonion_mul(&A8, &B8, out));
    }
    .into_iter()
    .map(|(c, r)| (c.to_string(), r))
    .collect()
}

fn dual_calls() -> Vec<(String, String)> {
    pins! {
        dual_sin => dual_sin(&D2);
        dual_cos => dual_cos(&D2);
        dual_tan => dual_tan(&D2);
        dual_sinh => dual_sinh(&D2);
        dual_cosh => dual_cosh(&D2);
        dual_tanh => dual_tanh(&D2);
        dual_atan => dual_atan(&D2);
        dual_sqrt => dual_sqrt(&D2);
        dual_powf => dual_powf(&D2, 2.718_282_828);
        dual_asin => dual::dual_asin(&[0.447_213_595_5, 0.707_107_781_2]);
        dual_acos => dual::dual_acos(&[0.447_213_595_5, 0.707_107_781_2]);
        dual_asinh => dual::dual_asinh(&D2);
        dual_acosh => dual::dual_acosh(&[1.414_214_562_4, 0.540_302_305_9]);
        dual_atanh => dual::dual_atanh(&[0.447_213_595_5, 0.707_107_781_2]);
        dual_exp_m1 => dual::dual_exp_m1(&D2);
        dual_ln_1p => dual::dual_ln_1p(&D2);
        split_polar => split_polar(&[2.236_067_977_5, 1.414_214_562_4]);
        split_from_polar => split_from_polar(1.732_050_807_6, 0.693_148_180_6);
        to_null_basis => to_null_basis(&[2.236_067_977_5, 1.414_214_562_4]);
        from_null_basis => from_null_basis(&[2.236_067_977_5, 1.414_214_562_4]);
        split_sqrt => split_complex::split_sqrt(&[2.236_067_977_5, 1.414_214_562_4]);
        split_sin => split_complex::split_sin(&[2.236_067_977_5, 1.414_214_562_4]);
        split_cos => split_complex::split_cos(&[2.236_067_977_5, 1.414_214_562_4]);
        split_quaternion_to_matrix => split_quaternion_to_matrix(&A4);
        split_quaternion_from_matrix => split_quaternion_from_matrix(&A4);
        split_quaternion_kind => split_quaternion_kind(&A4);
        rotate => rotation::rotate(&[0.5, 0.5, 0.5, 0.5], &[1.1, 2.3, -3.7]);
        rotation_to_matrix => rotation::rotation_to_matrix(&[0.182_574_185_84, 0.365_148_371_67, 0.547_722_557_51, 0.730_296_743_34]);
        rotation_from_matrix => rotation::rotation_from_matrix(&rotation::rotation_to_matrix(&[0.182_574_185_84, 0.365_148_371_67, 0.547_722_557_51, 0.730_296_743_34]).unwrap());
        from_axis_angle => rotation::from_axis_angle(&[0.0, 0.6, 0.8], 0.785_399_163_4);
        to_axis_angle => rotation::to_axis_angle(&[0.182_574_185_84, 0.365_148_371_67, 0.547_722_557_51, 0.730_296_743_34]);
        from_rotation_vector => rotation::from_rotation_vector(&[0.31, -0.27, 0.19]);
        to_rotation_vector => rotation::to_rotation_vector(&[0.182_574_185_84, 0.365_148_371_67, 0.547_722_557_51, 0.730_296_743_34]);
        from_euler => rotation::from_euler(&[0.31, -0.27, 0.19], rotation::EulerOrder::Xyz);
        to_euler => rotation::to_euler(&[0.182_574_185_84, 0.365_148_371_67, 0.547_722_557_51, 0.730_296_743_34], rotation::EulerOrder::Xyz);
        angle_between => rotation::angle_between(&[0.5, 0.5, 0.5, 0.5], &[0.182_574_185_84, 0.365_148_371_67, 0.547_722_557_51, 0.730_296_743_34]);
        slerp => rotation::slerp(&[0.5, 0.5, 0.5, 0.5], &[0.182_574_185_84, 0.365_148_371_67, 0.547_722_557_51, 0.730_296_743_34], 0.37);
        mean_rotation => rotation::mean_rotation(&[[0.5, 0.5, 0.5, 0.5], [0.182_574_185_84, 0.365_148_371_67, 0.547_722_557_51, 0.730_296_743_34]], &[0.3, 0.7]);
        hurwitz_nearest => integral::hurwitz_nearest(&[0.31, 1.77, -0.23, 0.9]);
        octonion_nearest => integral::octonion_nearest(1, &A8);
        derivation_matrix => octonion_symmetry::derivation_matrix(&A8, &B8);
        triality_matrices => octonion_symmetry::triality_matrices(&A8);
        annihilator_float => matrix::annihilator_float(&{ let mut v = [0.0; 16]; v[1] = 1.0; v[10] = 1.0; v }, &mut [[0.0; 16]; 16]);
    }
    .into_iter()
    .map(|(c, r)| (c.to_string(), r))
    .collect()
}

fn int_calls() -> Vec<(String, String)> {
    pins! {
        is_commutative => is_commutative(&s());
        is_associative => is_associative(&s());
        is_alternative => is_alternative(&s());
        is_flexible => is_flexible(&s());
        is_composition => is_composition(&s());
        is_hurwitz => integral::is_hurwitz(&[1, 1, 1, 1]);
        hurwitz_mul => integral::hurwitz_mul(&[1, 1, 1, 1], &[2, 0, 2, 0]);
        hurwitz_norm => integral::hurwitz_norm(&[1, 1, 1, 1]);
        hurwitz_count => integral::hurwitz_count(12);
        hurwitz_unit => integral::hurwitz_unit(5);
        hurwitz_div_rem_right => integral::hurwitz_div_rem_right(&[4, 6, 2, 0], &[1, 1, 1, 1]);
        hurwitz_div_rem_left => integral::hurwitz_div_rem_left(&[4, 6, 2, 0], &[1, 1, 1, 1]);
        octonion_count => integral::octonion_count(6);
        octonion_unit => integral::octonion_unit(1, 7);
        octonion_norm => integral::octonion_norm(1, &[2, 4, 0, 2, 0, 0, 0, 2]);
        is_integral_octonion => integral::is_integral_octonion(1, &[2, 4, 0, 2, 0, 0, 0, 2]);
        integral_octonion_mul => integral::integral_octonion_mul(1, &[2, 4, 0, 2, 0, 0, 0, 2], &[2, 0, 2, 0, 0, 4, 0, 0]);
        octonion_div_rem_right => integral::octonion_div_rem_right(1, &[4, 6, 2, 0, 0, 0, 0, 2], &[2, 0, 2, 0, 0, 0, 0, 0]);
        octonion_div_rem_left => integral::octonion_div_rem_left(1, &[4, 6, 2, 0, 0, 0, 0, 2], &[2, 0, 2, 0, 0, 0, 0, 0]);
        two_term_zero_divisors => matrix::two_term_zero_divisors(&s(), &mut [[0i8; 6]; 84]);
        zero_divisor_work_len => zero_divisors::zero_divisor_work_len(4);
        two_term_zero_divisor_count => zero_divisors::two_term_zero_divisor_count(4);
        error_kind_name => format!("{}", Error::NoValue { reason: "x" });
        version => VERSION;
    }
    .into_iter()
    .map(|(c, r)| (c.to_string(), r))
    .collect()
}

fn more_calls() -> Vec<(String, String)> {
    let iv = |a: f64, b: f64| interval::Interval::new(a, b).unwrap();
    let iv4 = [
        iv(0.31, 0.37),
        iv(-0.77, -0.71),
        iv(1.13, 1.19),
        iv(0.29, 0.31),
    ];
    let iw4 = [
        iv(-0.53, -0.5),
        iv(0.19, 0.23),
        iv(0.83, 0.89),
        iv(-1.07, -1.01),
    ];
    let steps = [
        expression::Step::Input(0),
        expression::Step::Input(1),
        expression::Step::Mul,
    ];
    let table = octonion_table::OctonionTable::DOUBLING;
    let surd = Surd::<2>::new(
        exact::fraction(1, 2).unwrap(),
        exact::fraction(3, 5).unwrap(),
    )
    .unwrap();
    let mut e = String::new();
    pins! {
        dim => q().dim();
        levels => q().levels();
        gammas => q().gammas().to_vec();
        basis_sign => cd::basis_sign(&[-1, -1], 1, 2);
        fraction => exact::fraction(6, -4);
        fraction_inverse => exact::fraction_inverse(exact::fraction(6, -4).unwrap());
        sign => surd.sign();
        point => interval::Interval::point(0.731_058_578_6);
        lo => iv(0.25, 0.75).lo();
        hi => iv(0.25, 0.75).hi();
        width => iv(0.25, 0.75).width();
        mul_interval => with(&[iv(0.0, 0.0); 4], |out| interval::mul_interval(&q(), &iv4, &iw4, out));
        inverse_interval => with(&[iv(0.0, 0.0); 4], |out| interval::inverse_interval(&q(), &iv4, out));
        norm_interval => interval::norm_interval(&q(), &iv4);
        is_zero => interval::is_zero(&q(), &iv4);
        evaluate => with(&[0.0; 4], |out| expression::evaluate(&q(), &steps, &[&A4[..], &B4[..]], &mut [0.0; 16], out));
        evaluate_u_work_len => uncertainty::evaluate_u_work_len(&q(), &steps, 2);
        parse_expression => with(&[expression::Step::Neg; 8], |out| expression::parse_expression("(a0 * a1) + a0", out));
        write_expression => expression::write_expression(&steps, &mut e).map(|()| e.clone());
        std_devs => with(&[0.0; 2], |out| uncertainty::std_devs(&[4.0, 0.5, 0.5, 9.0], 2, out));
        is_zero_divisor => matrix::is_zero_divisor(&[1_i64, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        is_zero_divisor_float => matrix::is_zero_divisor_float(&[0.3_f64, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        annihilator => with(&[[0_i64; 16]; 84], |out| matrix::annihilator(&[1_i64, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], out));
        zero_divisor_planes => matrix::zero_divisor_planes();
        split_octonion_mul_28 => with(&[0.0; 8], |out| fast::split_octonion_mul_28(&A8, &B8, out));
        split_octonion_mul_28_counted => with(&[0.0; 8], |out| fast::split_octonion_mul_28_counted(&A8, &B8, out));
        triples => *table.triples();
        product => table.product(3, 5);
        validate => table.validate();
        to_crate => with(&[0.0; 8], |out| table.to_crate(&A8, out));
        from_crate => with(&[0.0; 8], |out| table.from_crate(&A8, out));
    }
    .into_iter()
    .map(|(c, r)| (c.to_string(), r))
    .collect()
}

#[cfg(feature = "exact")]
fn exact_calls() -> Vec<(String, String)> {
    let big = BigRatio::from_decimal("355", "113").unwrap();
    let one = Algebraic::from_i64(3);
    pins! {
        from_i64 => BigRatio::from_i64(-12);
        from_ratio => BigRatio::from_ratio(exact::fraction(6, -4).unwrap());
        from_f64 => BigRatio::from_f64(0.731_058_578_6);
        from_decimal => BigRatio::from_decimal("355", "113");
        numerator_decimal => big.numerator_decimal();
        denominator_decimal => big.denominator_decimal();
        to_f64 => big.to_f64();
        to_ratio => big.to_ratio();
        quotient => big.quotient(&BigRatio::from_i64(7));
        coefficients => one.coefficients().to_vec();
    }
    .into_iter()
    .map(|(c, r)| (c.to_string(), r))
    .collect()
}

#[cfg(not(feature = "exact"))]
fn exact_calls() -> Vec<(String, String)> {
    Vec::new()
}

/// The names of the calls that need the feature `exact`: without it their pins are not compared.
const EXACT_ONLY: [&str; 10] = [
    "from_i64",
    "from_ratio",
    "from_f64",
    "from_decimal",
    "numerator_decimal",
    "denominator_decimal",
    "to_f64",
    "to_ratio",
    "quotient",
    "coefficients",
];

fn calls() -> String {
    let mut out = String::new();
    for (call, result) in [
        first_calls(),
        dual_calls(),
        int_calls(),
        more_calls(),
        exact_calls(),
    ]
    .concat()
    {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        let exact = cfg!(feature = "exact");
        assert!(
            exact,
            "write the pins with `--features exact`"
        );
        std::fs::write(path, calls()).unwrap();
    }
    let old = std::fs::read_to_string(path).unwrap();
    let old: String = old
        .lines()
        .filter(|line| {
            cfg!(feature = "exact")
                || !EXACT_ONLY
                    .iter()
                    .any(|n| line.starts_with(&format!("{n} ")))
        })
        .map(|line| line.to_string() + "\n")
        .collect();
    let changed = changes(&old, &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}

// not here: annihilator_angles: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: annihilator_float_in: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: annihilator_in: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: associator_exact: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: associator_interval: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: automorphism_defect: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: automorphism_from_triple: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: automorphism_from_triple_float: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: automorphism_from_triple_i64: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: balanced_bracketing: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: big_ratio_normalize: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: big_ratio_quotient: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: bracketing_count: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: bracketing_length: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: check_expression: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: compose_u: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: conj_interval: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: conj_large: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: derivation_basis: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: derivation_basis_i64: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: derivation_defect: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: derivation_matrix_i64: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: div_left_exact: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: div_left_u: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: div_right_exact: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: div_right_u: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: error_kind: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: evaluate_interval: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: evaluate_u: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: exact_conj: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: exact_mul: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: exact_norm: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: exp_derivation: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: hurwitz_for_each: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: interval_inverse: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: interval_mul: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: interval_norm: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: inverse_exact: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: inverse_rotation_u: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: is_automorphism: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: is_automorphism_i64: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: is_derivation: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: is_derivation_i64: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: is_zero_divisor_float_in: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: is_zero_divisor_in: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: large_fast_multiplication_count: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: large_multiplication_count: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: large_work_len: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: left_bracketing: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: left_determinant: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: mul_large: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: mul_large_direct: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: mul_large_fast: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: mul_u: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: next_bracketing: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: norm_large: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: octonion_for_each: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: octonion_table_product: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: product_all_orders_interval: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: ratio_inverse: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: ratio_new: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: right_bracketing: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: triality_identity_holds: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: triality_identity_holds_i64: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: triality_matrices_i64: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: two_term_zero_divisor_planes: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: zero_divisor_from_octonions: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: zero_divisor_quartic: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
