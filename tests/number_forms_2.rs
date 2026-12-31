//! Given the assigned modules, their forms are complete and agree with the plain APIs.
#[cfg(test)]
mod common;

use ricemath_algebras::{Error, Signature, matrix, octonion_symmetry, rotation};
use std::fs;
use std::path::Path;

#[test]
fn given_module_lists_when_read_then_every_missing_form_has_a_reason() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = root.join("docs/number-forms");
    if !folder.is_dir() {
        println!("number-form lists are absent from the packaged crate");
        return;
    }
    for module in [
        "matrix",
        "octonion_symmetry",
        "properties",
        "rotation",
        "split_complex",
        "split_quaternion",
        "uncertainty",
        "zero_divisors",
    ] {
        let list = fs::read_to_string(folder.join(format!("{module}.tsv"))).unwrap();
        let source = fs::read_to_string(root.join(format!("src/{module}.rs"))).unwrap();
        for row in list.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = row.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {row}");
            assert!(!cells.contains(&"?"), "{module}: {row}");
            assert!(source.contains(&format!("fn {}", cells[0])));
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: {row}");
            }
        }
    }
}

#[test]
fn given_exact_inputs_when_ratio_forms_run_then_results_match_plain_bits() -> Result<(), Error> {
    let q = [1.0, 0.0, 0.0, 0.0];
    let axis = [0.0, 0.0, 1.0];
    assert_eq!(
        rotation::from_axis_angle_ratio(&axis, (1_i64, 2_i64))?.map(f64::to_bits),
        rotation::from_axis_angle(&axis, 0.5)?.map(f64::to_bits)
    );
    assert_eq!(
        rotation::slerp_ratio(&q, &[0.0, 1.0, 0.0, 0.0], (1_i32, 2_i32))?.map(f64::to_bits),
        rotation::slerp(&q, &[0.0, 1.0, 0.0, 0.0], 0.5)?.map(f64::to_bits)
    );
    let quaternions = [q, [0.0, 1.0, 0.0, 0.0]];
    assert_eq!(
        rotation::mean_rotation_ratio(&quaternions, &[3_i32, 1_i32], &mut [0.0; 2])?
            .map(f64::to_bits),
        rotation::mean_rotation(&quaternions, &[3.0, 1.0])?.map(f64::to_bits)
    );
    assert_eq!(
        ricemath_algebras::split_from_polar_ratio(3_i64, (1_i64, 2_i64))?.map(f64::to_bits),
        ricemath_algebras::split_from_polar(3.0, 0.5)?.map(f64::to_bits)
    );
    let triple = [
        [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0],
    ];
    assert_eq!(
        octonion_symmetry::automorphism_from_triple_float_ratio(&triple, 0_i64)?
            .map(|row| row.map(f64::to_bits)),
        octonion_symmetry::automorphism_from_triple_float(&triple, 0.0)?
            .map(|row| row.map(f64::to_bits))
    );
    Ok(())
}

#[test]
fn given_ratio_slices_when_checked_then_outputs_and_errors_are_preserved() -> Result<(), Error> {
    assert!(!matrix::is_zero_divisor_pair_ratio(
        &Signature::COMPLEX,
        &[1_i32, 0_i32],
        &[0_i32, 1_i32],
        &mut [0.0; 4],
    )?);
    let mut v = [0_i64; 16];
    v[1] = 1;
    v[10] = 1;
    assert_eq!(
        matrix::is_zero_divisor_float_ratio(&v, &mut [0.0; 16])?,
        matrix::is_zero_divisor_float(&v.map(|x| if x == 0 { 0.0 } else { 1.0 }))?
    );
    let (mut ratio, mut plain) = ([[0.0; 16]; 4], [[0.0; 16]; 4]);
    assert_eq!(
        matrix::annihilator_float_ratio(&v, &mut ratio, &mut [0.0; 16])?,
        4
    );
    assert_eq!(
        matrix::annihilator_float(&v.map(|x| if x == 0 { 0.0 } else { 1.0 }), &mut plain)?,
        4
    );
    assert_eq!(
        ratio.map(|r| r.map(f64::to_bits)),
        plain.map(|r| r.map(f64::to_bits))
    );
    assert!(matrix::is_zero_divisor_float_ratio(&v, &mut []).is_err());
    assert!(ricemath_algebras::split_from_polar_ratio((1_i64, 0_i64), 0_i32).is_err());
    assert!(ricemath_algebras::split_from_polar_ratio(9_007_199_254_740_993_i64, 0_i32).is_err());
    Ok(())
}
