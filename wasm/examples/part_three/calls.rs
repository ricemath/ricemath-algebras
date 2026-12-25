/// One fixed call: the function name, the case name and the wire slots.
type Row = (&'static str, &'static str, Vec<f64>);

fn unit(k: usize) -> Vec<f64> {
    (0..8).map(|i| f64::from(u8::from(i == k))).collect()
}
fn imaginary(k: usize) -> Vec<f64> {
    (1..8).map(|i| f64::from(u8::from(i == k))).collect()
}
fn units(ks: [usize; 3]) -> Vec<f64> {
    ks.iter().flat_map(|&k| unit(k)).collect()
}
fn zero8(k: usize) -> Vec<f64> {
    (0..8).map(|i| if i == k { 2.0 } else { 0.0 }).collect()
}
fn cat(parts: &[&[f64]]) -> Vec<f64> {
    parts.concat()
}
fn identity() -> Vec<f64> {
    (0..64)
        .map(|i| f64::from(u8::from(i / 8 == i % 8)))
        .collect()
}

/// Fixed calls for the functions of numbers 55 and up (integral octonions, zero divisors and octonion
/// symmetries): the name, the case and the wire slots. The results are the bits of the core.
pub(crate) fn part_three_calls() -> Vec<Row> {
    let mut rows = integral_calls();
    rows.extend(divisor_calls());
    rows.extend(symmetry_calls());
    rows.push((
        "is_hurwitz",
        "beyond_2_53",
        vec![9_007_199_254_740_994.0, 0.0, 0.0, 0.0],
    ));
    rows
}

fn integral_calls() -> Vec<Row> {
    let odd8 = vec![1.0; 8];
    vec![
        ("is_hurwitz", "ok", vec![1.0, 1.0, 1.0, 1.0]),
        ("is_hurwitz", "mixed_parity", vec![1.0, 0.0, 0.0, 0.0]),
        ("is_integral_octonion", "ok", cat(&[&[1.0], &odd8])),
        ("is_integral_octonion", "bad_order", cat(&[&[9.0], &odd8])),
        (
            "hurwitz_mul",
            "ok",
            vec![2.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        ),
        ("hurwitz_norm", "ok", vec![1.0, 1.0, 1.0, 1.0]),
        (
            "integral_octonion_mul",
            "ok",
            cat(&[&[1.0], &zero8(1), &odd8]),
        ),
        ("octonion_norm", "ok", cat(&[&[1.0], &odd8])),
        ("hurwitz_count", "ok", vec![3.0]),
        ("hurwitz_count", "not_an_integer", vec![0.5]),
        ("octonion_count", "ok", vec![2.0]),
        ("hurwitz_for_each", "ok", vec![1.0]),
        ("octonion_for_each", "ok", vec![1.0, 1.0]),
        ("hurwitz_unit", "ok", vec![3.0]),
        ("octonion_unit", "ok", vec![1.0, 5.0]),
        ("hurwitz_nearest", "ok", vec![0.3, 0.4, 0.9, 1.2]),
        (
            "hurwitz_nearest_exact",
            "ok",
            vec![1.0, 2.0, 3.0, 4.0, 3.0, 3.0, 5.0, 7.0],
        ),
        (
            "octonion_nearest",
            "ok",
            cat(&[&[1.0], &[0.3, 0.4, 0.9, 1.2, 0.1, 0.2, 0.7, 0.8]]),
        ),
        (
            "octonion_nearest_exact",
            "ok",
            cat(&[&[1.0], &[1.0; 8], &[3.0; 8]]),
        ),
        (
            "hurwitz_div_rem_right",
            "ok",
            vec![9.0, 5.0, 3.0, 7.0, 2.0, 2.0, 0.0, 0.0],
        ),
        (
            "hurwitz_div_rem_left",
            "ok",
            vec![9.0, 5.0, 3.0, 7.0, 2.0, 2.0, 0.0, 0.0],
        ),
        (
            "hurwitz_div_rem_right",
            "zero_divisor",
            vec![9.0, 5.0, 3.0, 7.0, 0.0, 0.0, 0.0, 0.0],
        ),
        (
            "octonion_div_rem_right",
            "ok",
            cat(&[&[1.0], &[9.0, 5.0, 3.0, 7.0, 1.0, 1.0, 1.0, 1.0], &zero8(1)]),
        ),
        (
            "octonion_div_rem_left",
            "ok",
            cat(&[&[1.0], &[9.0, 5.0, 3.0, 7.0, 1.0, 1.0, 1.0, 1.0], &zero8(1)]),
        ),
    ]
}

fn divisor_calls() -> Vec<Row> {
    let sedenion = vec![4.0, -1.0, -1.0, -1.0, -1.0];
    let zd16: Vec<f64> = (0..16)
        .map(|i| f64::from(u8::from(i == 1 || i == 10)))
        .collect();
    let zd16_minus: Vec<f64> = (0..16)
        .map(|i| {
            if i == 1 {
                1.0
            } else if i == 10 {
                -1.0
            } else {
                0.0
            }
        })
        .collect();
    vec![
        ("zero_divisor_work_len", "ok", vec![4.0]),
        (
            "is_zero_divisor_in",
            "left",
            cat(&[&sedenion, &[0.0], &zd16]),
        ),
        (
            "is_zero_divisor_in",
            "right",
            cat(&[&sedenion, &[1.0], &zd16_minus]),
        ),
        (
            "is_zero_divisor_in",
            "bad_side",
            cat(&[&sedenion, &[2.0], &zd16]),
        ),
        (
            "is_zero_divisor_float_in",
            "ok",
            cat(&[&sedenion, &[0.0], &zd16]),
        ),
        ("annihilator_in", "ok", cat(&[&sedenion, &[0.0], &zd16])),
        (
            "annihilator_float_in",
            "ok",
            cat(&[&sedenion, &[1.0], &zd16]),
        ),
        ("two_term_zero_divisor_count", "ok", vec![4.0]),
        ("two_term_zero_divisor_planes", "ok", vec![4.0]),
        ("annihilator_angles", "ok", cat(&[&zd16, &zd16_minus])),
        (
            "zero_divisor_from_octonions",
            "ok",
            cat(&[&imaginary(1), &imaginary(2)]),
        ),
    ]
}

fn symmetry_calls() -> Vec<Row> {
    let identity = identity();
    vec![
        ("derivation_matrix", "ok", cat(&[&unit(1), &unit(2)])),
        ("is_derivation", "ok", vec![0.0; 64]),
        ("is_automorphism", "ok", identity.clone()),
        ("derivation_basis", "ok", vec![]),
        ("automorphism_from_triple", "ok", units([1, 2, 4])),
        ("triality_matrices", "ok", unit(1)),
        (
            "triality_identity_holds",
            "ok",
            cat(&[&unit(1), &unit(2), &unit(4)]),
        ),
        ("derivation_matrix_i64", "ok", cat(&[&unit(1), &unit(2)])),
        ("is_derivation_i64", "ok", vec![0.0; 64]),
        ("is_automorphism_i64", "ok", identity.clone()),
        ("derivation_basis_i64", "ok", vec![]),
        ("automorphism_from_triple_i64", "ok", units([1, 2, 4])),
        ("triality_matrices_i64", "ok", unit(1)),
        (
            "triality_identity_holds_i64",
            "ok",
            cat(&[&unit(1), &unit(2), &unit(4)]),
        ),
        ("derivation_defect", "ok", identity.clone()),
        ("automorphism_defect", "ok", identity.clone()),
        (
            "automorphism_from_triple_float",
            "ok",
            cat(&[&units([1, 2, 4]), &[1e-12]]),
        ),
        ("exp_derivation", "ok", vec![0.0; 64]),
    ]
}
