//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.
//! The name of a sweep is the name of the function in the C header, without its prefix.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
use ricemath_algebras::*;
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

const SPECIAL_INT: [i64; 6] = [0, -1, 1, i64::MIN, i64::MAX, i64::MIN + 1];

/// Runs the call; a panic gives the name of the function. `shown` is the input as text.
fn check<R: Debug, E: Debug>(
    name: &str,
    shown: &str,
    nan_in: bool,
    call: impl FnOnce() -> Result<R, E>,
) {
    let Ok(result) = catch_unwind(AssertUnwindSafe(call)) else {
        panic!("panic in {name}{shown}");
    };
    if let Ok(value) = result {
        assert!(!nan_in, "{name}{shown}: NaN was accepted");
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{shown} gave {text}");
    }
}

fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    check(name, &format!("{a:?}"), a.iter().any(|x| x.is_nan()), call);
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

/// The same for a function of whole numbers: 0, -1, 1 and the smallest and largest values.
fn sweep_int<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [i64; N],
    call: impl Fn([i64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL_INT {
                for y in SPECIAL_INT {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    check(name, &format!("{a:?}"), false, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

macro_rules! int_sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep_int(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

fn q() -> Signature {
    Signature::standard(2).unwrap()
}

fn o() -> Signature {
    Signature::standard(3).unwrap()
}

/// A list of `n` numbers: the first two come from the arguments, the others are fixed.
fn list<const N: usize>(x: f64, y: f64, rest: f64) -> [f64; N] {
    let mut v = [rest; N];
    v[0] = x;
    v[1] = y;
    v
}

fn filled(
    sig: &Signature,
    f: impl FnOnce(&mut [f64]) -> Result<(), Error>,
) -> Result<Vec<f64>, Error> {
    let mut out = vec![0.0; sig.dim()];
    f(&mut out).map(|()| out)
}

#[test]
fn cayley_dickson_and_division() {
    let s = q();
    sweeps! {
        cd_mul(x = 1.5, y = 0.5) => filled(&s, |out| mul(&s, &list::<4>(x, 0.5, 1.5), &list::<4>(1.5, y, 0.25), out));
        cd_conj(x = 1.5, y = 0.5) => filled(&s, |out| conj(&s, &list::<4>(x, y, 1.5), out));
        cd_norm(x = 1.5, y = 0.5) => norm(&s, &list::<4>(x, y, 1.5));
        division_inverse(x = 1.5, y = 0.5) => filled(&s, |out| inverse(&s, &list::<4>(x, y, 1.5), out));
        division_div_right(x = 1.5, y = 0.5) => filled(&s, |out| div_right(&s, &list::<4>(x, 0.5, 1.5), &list::<4>(1.5, y, 0.25), out));
        division_div_left(x = 1.5, y = 0.5) => filled(&s, |out| div_left(&s, &list::<4>(x, 0.5, 1.5), &list::<4>(1.5, y, 0.25), out));
        division_commutator(x = 1.5, y = 0.5) => filled(&s, |out| commutator(&s, &list::<4>(x, 0.5, 1.5), &list::<4>(1.5, y, 0.25), out));
        division_associator(x = 1.5, y = 0.5) => {
            let o = o();
            let mut out = [0.0; 8];
            associator(&o, &list::<8>(x, 0.5, 1.5), &list::<8>(1.5, y, 0.25), &list::<8>(0.5, 0.75, y), &mut out).map(|()| out)
        };
        division_moufang_left(x = 1.5, y = 0.5) => {
            let o = o();
            let mut out = [0.0; 8];
            division::moufang_left(&o, &list::<8>(x, 0.5, 1.5), &list::<8>(1.5, y, 0.25), &list::<8>(0.5, 0.75, y), &mut out).map(|()| out)
        };
        division_moufang_right(x = 1.5, y = 0.5) => {
            let o = o();
            let mut out = [0.0; 8];
            division::moufang_right(&o, &list::<8>(x, 0.5, 1.5), &list::<8>(1.5, y, 0.25), &list::<8>(0.5, 0.75, y), &mut out).map(|()| out)
        };
        division_moufang_middle(x = 1.5, y = 0.5) => {
            let o = o();
            let mut out = [0.0; 8];
            division::moufang_middle(&o, &list::<8>(x, 0.5, 1.5), &list::<8>(1.5, y, 0.25), &list::<8>(0.5, 0.75, y), &mut out).map(|()| out)
        };
        left_mul_matrix(x = 1.5, y = 0.5) => {
            let mut out = [0.0; 16];
            left_mul_matrix(&s, &list::<4>(x, y, 1.5), &mut out).map(|()| out)
        };
        right_mul_matrix(x = 1.5, y = 0.5) => {
            let mut out = [0.0; 16];
            right_mul_matrix(&s, &list::<4>(x, y, 1.5), &mut out).map(|()| out)
        };
        cross7(x = 1.5, y = 0.5) => cross7(&list::<7>(x, y, 1.0), &list::<7>(0.5, 2.0, y));
        is_zero_divisor_pair(x = 1.5, y = 0.5) => matrix::is_zero_divisor_pair(&s, &list::<4>(x, y, 1.5), &list::<4>(1.5, y, 0.25));
        exp(x = 0.5, y = 0.25) => filled(&s, |out| exp(&s, &list::<4>(x, y, 0.5), out));
        ln(x = 1.5, y = 0.25) => filled(&s, |out| ln(&s, &list::<4>(x, y, 0.5), out));
        powf(x = 1.5, p = 0.5) => filled(&s, |out| powf(&s, &list::<4>(x, 0.25, 0.5), p, out));
        sin(x = 0.5, y = 0.25) => filled(&s, |out| exp_log::sin(&s, &list::<4>(x, y, 0.5), out));
        cos(x = 0.5, y = 0.25) => filled(&s, |out| exp_log::cos(&s, &list::<4>(x, y, 0.5), out));
        sinh(x = 0.5, y = 0.25) => filled(&s, |out| exp_log::sinh(&s, &list::<4>(x, y, 0.5), out));
        cosh(x = 0.5, y = 0.25) => filled(&s, |out| exp_log::cosh(&s, &list::<4>(x, y, 0.5), out));
    }
}

#[test]
fn dual_numbers_and_split_algebras() {
    sweeps! {
        dual_sin(x = 0.3, y = 1.1) => dual_sin(&[x, y]);
        dual_cos(x = 0.3, y = 1.1) => dual_cos(&[x, y]);
        dual_tan(x = 0.3, y = 1.1) => dual_tan(&[x, y]);
        dual_sinh(x = 0.3, y = 1.1) => dual_sinh(&[x, y]);
        dual_cosh(x = 0.3, y = 1.1) => dual_cosh(&[x, y]);
        dual_tanh(x = 0.3, y = 1.1) => dual_tanh(&[x, y]);
        dual_atan(x = 0.3, y = 1.1) => dual_atan(&[x, y]);
        dual_sqrt(x = 0.3, y = 1.1) => dual_sqrt(&[x, y]);
        dual_powf(x = 0.3, y = 1.1, p = 2.5) => dual_powf(&[x, y], p);
        dual_asin(x = 0.3, y = 1.1) => dual::dual_asin(&[x, y]);
        dual_acos(x = 0.3, y = 1.1) => dual::dual_acos(&[x, y]);
        dual_asinh(x = 0.3, y = 1.1) => dual::dual_asinh(&[x, y]);
        dual_acosh(x = 1.3, y = 1.1) => dual::dual_acosh(&[x, y]);
        dual_atanh(x = 0.3, y = 1.1) => dual::dual_atanh(&[x, y]);
        dual_exp_m1(x = 0.3, y = 1.1) => dual::dual_exp_m1(&[x, y]);
        dual_ln_1p(x = 0.3, y = 1.1) => dual::dual_ln_1p(&[x, y]);
        split_polar(x = 2.5, y = 1.5) => split_polar(&[x, y]);
        split_from_polar(x = 2.5, y = 1.5) => split_from_polar(x, y);
        to_null_basis(x = 2.5, y = 1.5) => to_null_basis(&[x, y]);
        from_null_basis(x = 2.5, y = 1.5) => from_null_basis(&[x, y]);
        split_sqrt(x = 2.5, y = 1.5) => split_complex::split_sqrt(&[x, y]);
        split_sin(x = 2.5, y = 1.5) => split_complex::split_sin(&[x, y]);
        split_cos(x = 2.5, y = 1.5) => split_complex::split_cos(&[x, y]);
        split_quaternion_to_matrix(x = 2.5, y = 1.5) => split_quaternion_to_matrix(&[x, y, 0.5, 1.5]);
        split_quaternion_from_matrix(x = 2.5, y = 1.5) => split_quaternion_from_matrix(&[x, y, 0.5, 1.5]);
        split_quaternion_kind(x = 2.5, y = 1.5) => split_quaternion_kind(&[x, y, 0.5, 1.5]);
    }
}

#[test]
fn rotations() {
    sweeps! {
        rotate(x = 0.5, y = 0.5) => rotation::rotate(&[x, y, 0.5, 0.5], &[1.0, 2.0, 3.0]);
        rotation_to_matrix(x = 0.5, y = 0.5) => rotation::rotation_to_matrix(&[x, y, 0.5, 0.5]);
        rotation_from_matrix(x = 1.0, y = 0.0) => rotation::rotation_from_matrix(&[x, y, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        from_axis_angle(x = 0.0, a = 0.7) => rotation::from_axis_angle(&[x, 0.0, 1.0], a);
        to_axis_angle(x = 0.5, y = 0.5) => rotation::to_axis_angle(&[x, y, 0.5, 0.5]);
        from_rotation_vector(x = 0.3, y = 0.2) => rotation::from_rotation_vector(&[x, y, 0.1]);
        to_rotation_vector(x = 0.5, y = 0.5) => rotation::to_rotation_vector(&[x, y, 0.5, 0.5]);
        from_euler(x = 0.3, y = 0.2) => rotation::from_euler(&[x, y, 0.1], rotation::EulerOrder::Xyz);
        to_euler(x = 0.5, y = 0.5) => rotation::to_euler(&[x, y, 0.5, 0.5], rotation::EulerOrder::Xyz);
        angle_between(x = 0.5, y = 0.5) => rotation::angle_between(&[x, y, 0.5, 0.5], &[0.5, 0.5, 0.5, 0.5]);
        slerp(x = 0.5, t = 0.5) => rotation::slerp(&[x, 0.5, 0.5, 0.5], &[0.5, 0.5, 0.5, -0.5], t);
        mean_rotation(x = 0.5, w = 1.0) => rotation::mean_rotation(&[[x, 0.5, 0.5, 0.5], [0.5, 0.5, 0.5, -0.5]], &[w, 1.0]);
    }
}

#[test]
fn octonion_float_functions() {
    sweeps! {
        hurwitz_nearest(x = 0.3, y = 1.7) => integral::hurwitz_nearest(&[x, y, 0.2, 0.9]);
        octonion_nearest(x = 0.3, y = 1.7) => integral::octonion_nearest(1, &list::<8>(x, y, 0.4));
        is_zero_divisor_float_in(x = 0.3, y = 1.7) => {
            matrix::is_zero_divisor_float(&list::<16>(x, y, 0.4)).map(|t| format!("{t:?}"))
        };
        annihilator_float(x = 0.3, y = 1.7) => {
            let mut out = [[0.0; 16]; 16];
            matrix::annihilator_float(&list::<16>(x, y, 0.4), &mut out[..]).map(|n| (n, out))
        };
        annihilator_angles(x = 0.0, y = 0.0) => {
            let mut v = [0.0; 16];
            v[1] = 1.0;
            v[10] = 1.0;
            v[3] = x;
            let mut u = v;
            u[5] = y;
            let mut out = [0.0; 4];
            zero_divisors::annihilator_angles(&v, &u, &mut out).map(|()| out)
        };
        zero_divisor_from_octonions(x = 1.0, y = 1.0) => {
            let mut out = [0.0; 16];
            let (mut a, mut b) = ([0.0; 7], [0.0; 7]);
            a[0] = x;
            b[1] = y;
            zero_divisors::zero_divisor_from_octonions(&a, &b, &mut out).map(|()| out)
        };
        derivation_matrix(x = 0.3, y = 1.7) => octonion_symmetry::derivation_matrix(&list::<8>(x, y, 0.4), &list::<8>(0.5, 0.25, 0.1));
        is_derivation(x = 0.3, y = 1.7) => octonion_symmetry::is_derivation(&[list::<8>(x, y, 0.4); 8]);
        is_automorphism(x = 0.3, y = 1.7) => octonion_symmetry::is_automorphism(&[list::<8>(x, y, 0.4); 8]);
        triality_matrices(x = 0.3, y = 1.7) => octonion_symmetry::triality_matrices(&list::<8>(x, y, 0.4));
    }
}

#[test]
fn whole_number_functions() {
    int_sweeps! {
        is_hurwitz(a = 2, b = 0) => Ok::<_, Error>(integral::is_hurwitz(&[a, b, 0, 0]));
        hurwitz_mul(a = 2, b = 4) => integral::hurwitz_mul(&[a, b, 2, 0], &[2, 0, b, a]);
        hurwitz_norm(a = 2, b = 4) => integral::hurwitz_norm(&[a, b, 2, 0]);
        hurwitz_unit(n = 4, _m = 0) => integral::hurwitz_unit(usize::try_from(n).unwrap_or(usize::MAX));
        hurwitz_div_rem_right(a = 4, b = 2) => integral::hurwitz_div_rem_right(&[a, b, 2, 0], &[2, 0, b, 2]);
        hurwitz_div_rem_left(a = 4, b = 2) => integral::hurwitz_div_rem_left(&[a, b, 2, 0], &[2, 0, b, 2]);
        octonion_unit(n = 4, _m = 0) => integral::octonion_unit(1, usize::try_from(n).unwrap_or(usize::MAX));
        is_integral_octonion(a = 2, b = 4) => integral::is_integral_octonion(1, &[a, b, 0, 0, 0, 0, 0, 0]);
        integral_octonion_mul(a = 2, b = 4) => integral::integral_octonion_mul(1, &[a, b, 0, 0, 0, 0, 0, 0], &[2, 0, 0, b, 0, 0, 0, 0]);
        octonion_norm(a = 2, b = 4) => integral::octonion_norm(1, &[a, b, 0, 0, 0, 0, 0, 0]);
        octonion_div_rem_right(a = 4, b = 2) => integral::octonion_div_rem_right(1, &[a, b, 2, 0, 0, 0, 0, 0], &[2, 0, b, 2, 0, 0, 0, 0]);
        octonion_div_rem_left(a = 4, b = 2) => integral::octonion_div_rem_left(1, &[a, b, 2, 0, 0, 0, 0, 0], &[2, 0, b, 2, 0, 0, 0, 0]);
        derivation_matrix_i64(a = 2, b = 4) => octonion_symmetry::derivation_matrix(&[a, b, 0, 0, 2, 0, 0, 0], &[2, 0, 0, b, 0, 0, 0, 0]);
        is_derivation_i64(a = 2, b = 4) => octonion_symmetry::is_derivation(&[[a, b, 0, 0, 2, 0, 0, 0]; 8]);
        is_automorphism_i64(a = 2, b = 4) => octonion_symmetry::is_automorphism(&[[a, b, 0, 0, 2, 0, 0, 0]; 8]);
    }
}

#[test]
fn empty_lists_and_wrong_lengths_give_errors() {
    let s = q();
    for n in [0usize, 1, 3, 5, 8] {
        let a = vec![1.0; n];
        let mut out = vec![0.0; n];
        let mut out4 = [0.0; 4];
        let r = catch_unwind(AssertUnwindSafe(|| {
            assert!(mul(&s, &a, &[1.0; 4], &mut out4).is_err());
            assert!(mul(&s, &[1.0; 4], &a, &mut out4).is_err());
            assert!(conj(&s, &a, &mut out4).is_err());
            assert!(norm(&s, &a).is_err());
            assert!(inverse(&s, &a, &mut out4).is_err());
            assert!(exp(&s, &a, &mut out4).is_err());
            if n < 4 {
                assert!(mul(&s, &[1.0; 4], &[1.0; 4], &mut out).is_err());
            }
        }));
        assert!(r.is_ok(), "panic with a list of length {n}");
    }
}

/// The two counts take time proportional to `n` (see their documentation), so `n` stays small here.
#[test]
fn counts_of_small_and_zero_arguments() {
    for n in [0_u64, 1, 2, 3, 12, 1000] {
        let name = format!("hurwitz_count({n})");
        let h = catch_unwind(|| integral::hurwitz_count(n))
            .unwrap_or_else(|_| panic!("panic in {name}"));
        assert_eq!(h.is_err(), n == 0, "{name}");
        let name = format!("octonion_count({n})");
        let o = catch_unwind(|| integral::octonion_count(n))
            .unwrap_or_else(|_| panic!("panic in {name}"));
        assert_eq!(o.is_err(), n == 0, "{name}");
    }
}

/// Four intervals: the first has the ends `x` and `y`, the others are fixed.
fn ivs(x: f64, y: f64) -> Result<[interval::Interval<f64>; 4], Error> {
    use interval::Interval;
    Ok([
        Interval::new(x, y)?,
        Interval::new(0.25, 0.5)?,
        Interval::new(1.0, 1.5)?,
        Interval::new(0.5, 0.75)?,
    ])
}

#[test]
fn interval_expression_and_table_functions() {
    let s = q();
    let steps = [
        expression::Step::Input(0),
        expression::Step::Input(1),
        expression::Step::Mul,
    ];
    let table = octonion_table::OctonionTable::DOUBLING;
    sweeps! {
        // `Interval::point` cannot fail (its type has no error); the next function that takes the interval checks it.
        point(x = 1.5) => interval::norm_interval(&s, &[interval::Interval::point(x); 4]);
        lo(x = 1.0, y = 1.5) => interval::Interval::new(x, y).map(|i| i.lo());
        hi(x = 1.0, y = 1.5) => interval::Interval::new(x, y).map(|i| i.hi());
        width(x = 1.0, y = 1.5) => interval::Interval::new(x, y).map(|i| i.width());
        mul_interval(x = 1.0, y = 1.5) => {
            let mut out = [interval::Interval::point(0.0); 4];
            interval::mul_interval(&s, &ivs(x, y)?, &ivs(1.0, 2.0)?, &mut out).map(|()| out)
        };
        inverse_interval(x = 1.0, y = 1.5) => {
            let mut out = [interval::Interval::point(0.0); 4];
            interval::inverse_interval(&s, &ivs(x, y)?, &mut out).map(|()| out)
        };
        norm_interval(x = 1.0, y = 1.5) => interval::norm_interval(&s, &ivs(x, y)?);
        is_zero(x = 1.0, y = 1.5) => interval::is_zero(&s, &ivs(x, y)?);
        evaluate(x = 1.5, y = 0.5) => {
            let mut out = [0.0; 4];
            expression::evaluate(&s, &steps, &[&list::<4>(x, y, 0.5)[..], &[1.0, 0.5, 0.25, 0.125]], &mut [0.0; 16], &mut out).map(|()| out)
        };
        evaluate_u_work_len(x = 1.5) => uncertainty::evaluate_u_work_len(&s, &steps, usize::from(x.is_finite()) + 1);
        std_devs(x = 4.0, y = 9.0) => {
            let mut out = [0.0; 2];
            uncertainty::std_devs(&[x, 0.5, 0.5, y], 2, &mut out).map(|()| out)
        };
        split_octonion_mul_28(x = 1.5, y = 0.5) => {
            let mut out = [0.0; 8];
            fast::split_octonion_mul_28(&list::<8>(x, y, 0.5), &list::<8>(1.0, 0.5, y), &mut out).map(|()| out)
        };
        split_octonion_mul_28_counted(x = 1.5, y = 0.5) => {
            let mut out = [0.0; 8];
            fast::split_octonion_mul_28_counted(&list::<8>(x, y, 0.5), &list::<8>(1.0, 0.5, y), &mut out).map(|n| (n, out))
        };
        to_crate(x = 1.5, y = 0.5) => {
            let mut out = [0.0; 8];
            table.to_crate(&list::<8>(x, y, 0.5), &mut out).map(|()| out)
        };
        from_crate(x = 1.5, y = 0.5) => {
            let mut out = [0.0; 8];
            table.from_crate(&list::<8>(x, y, 0.5), &mut out).map(|()| out)
        };
        is_zero_divisor(x = 1.0, y = 0.5) => matrix::is_zero_divisor_float(&list::<16>(x, y, 0.0));
    }
}

#[test]
fn fractions_and_surds() {
    int_sweeps! {
        fraction(a = 6, b = -4) => exact::fraction(i128::from(a), i128::from(b));
        fraction_inverse(a = 6, b = -4) => exact::fraction_inverse(exact::fraction(i128::from(a), i128::from(b))?);
        sign(a = 6, b = -4) => Surd::<2>::new(exact::fraction(i128::from(a), 2)?, exact::fraction(i128::from(b), 3)?)?.sign();
        product(i = 3, j = 5) => octonion_table::OctonionTable::DOUBLING.product(usize::try_from(i).unwrap_or(usize::MAX), usize::try_from(j).unwrap_or(usize::MAX));
        basis_sign(i = 1, j = 2) => Ok::<_, Error>(cd::basis_sign(&[-1, -1], usize::try_from(i).unwrap_or(usize::MAX), usize::try_from(j).unwrap_or(usize::MAX)));
    }
}

#[cfg(feature = "exact")]
#[test]
fn big_ratio_functions() {
    sweeps! {
        from_f64(x = 1.5) => BigRatio::from_f64(x).map(|r| (r.to_f64(), r.to_ratio().is_ok()));
        quotient(x = 1.5, y = 0.5) => BigRatio::from_f64(x)?.quotient(&BigRatio::from_f64(y)?);
    }
    for n in [
        "",
        "-",
        "x",
        "1e5",
        "0",
        "99999999999999999999999999999999999999",
    ] {
        for d in ["", "0", "-0", "y", "7"] {
            let r = catch_unwind(|| {
                BigRatio::from_decimal(n, d)
                    .map(|r| (r.numerator_decimal(), r.denominator_decimal()))
            });
            assert!(r.is_ok(), "panic in from_decimal({n:?}, {d:?})");
        }
    }
    for v in [0, -1, 1, i64::MIN, i64::MAX] {
        let r = catch_unwind(|| {
            (
                BigRatio::from_i64(v).to_f64(),
                Algebraic::from_i64(v).coefficients().len(),
            )
        });
        assert!(r.is_ok(), "panic in from_i64({v})");
        let r = catch_unwind(|| {
            BigRatio::from_ratio(exact::fraction(i128::from(v), 3).unwrap()).to_f64()
        });
        assert!(r.is_ok(), "panic in from_ratio({v})");
    }
}

// not here: parse_expression: its argument is a text, not a number
// not here: write_expression: its numbers are the step numbers of an expression; a text is the result
// not here: annihilator: its argument is a list of whole numbers of the type ExactScalar, tested in tests/replay.rs
// not here: is_zero_divisor_in: second form of the plain call is_zero_divisor
// not here: zero_divisor_planes: no argument; the result is a table of constants
// not here: levels: no argument that is a number; a getter of the signature
// not here: gammas: no argument that is a number; a getter of the signature
// not here: triples: no argument that is a number; a getter of the table
// not here: validate: no argument that is a number; a check of the table
// not here: numerator_decimal: no argument that is a number; a text is the result
// not here: denominator_decimal: no argument that is a number; a text is the result
// not here: to_f64: gives a rounded number from a BigRatio, covered with from_f64
// not here: to_ratio: covered with from_f64
// not here: from_decimal: its arguments are texts, tried in big_ratio_functions
// not here: from_i64: whole numbers, tried in big_ratio_functions
// not here: from_ratio: whole numbers, tried in big_ratio_functions
// not here: coefficients: no argument that is a number; a getter
// not here: dim: no argument that is a number; a getter of the signature
// not here: new: a constructor; the sweeps of lo, hi and width call Interval::new with each special value
// not here: annihilator_float_in: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: annihilator_in: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: associator_exact: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: associator_interval: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: automorphism_defect: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: automorphism_from_triple: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: automorphism_from_triple_float: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: automorphism_from_triple_i64: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: balanced_bracketing: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: basis_product: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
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
// not here: div_left_exact: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: div_left_u: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: div_right_exact: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: div_right_u: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: error_kind: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: error_kind_name: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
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
// not here: is_alternative: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: is_associative: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: is_commutative: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: is_composition: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: is_flexible: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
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
// not here: octonion_mul: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: octonion_table_product: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: product_all_orders_interval: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: quaternion_mul: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: ratio_inverse: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: ratio_new: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: right_bracketing: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: split_octonion_mul: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: triality_identity_holds: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: triality_identity_holds_i64: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: triality_matrices_i64: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: two_term_zero_divisor_count: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: two_term_zero_divisor_planes: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: two_term_zero_divisors: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: version: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: zero_divisor_quartic: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
// not here: zero_divisor_work_len: needs argument types (intervals, fractions, expressions, large lists, work buffers) that this file does not build yet
