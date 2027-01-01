//! Checks that the 20 functions of ALGEBRAS-UNCERTAIN-REST-2 have no `to do` mark in their list.
#![cfg(test)]

#[cfg(test)]
mod common;

use std::path::PathBuf;

const FUNCTIONS: [(&str, &str); 20] = [
    ("cd", "conj"),
    ("division", "associator"),
    ("division", "commutator"),
    ("division", "inverse_exact"),
    ("division", "moufang_left"),
    ("division", "moufang_middle"),
    ("division", "moufang_right"),
    ("dual", "dual_acos"),
    ("dual", "dual_acosh"),
    ("dual", "dual_asin"),
    ("dual", "dual_asinh"),
    ("dual", "dual_atan"),
    ("dual", "dual_atanh"),
    ("dual", "dual_cos"),
    ("dual", "dual_cosh"),
    ("dual", "dual_exp_m1"),
    ("dual", "dual_ln_1p"),
    ("dual", "dual_sin"),
    ("dual", "dual_sinh"),
    ("dual", "dual_sqrt"),
];

#[test]
fn no_function_of_the_task_has_a_to_do_reason() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join("docs/number-forms");
    if !dir.is_dir() {
        eprintln!("docs/number-forms/ is absent: nothing to check");
        return;
    }
    for (module, name) in FUNCTIONS {
        let text = std::fs::read_to_string(dir.join(format!("{module}.tsv"))).unwrap();
        let line = text
            .lines()
            .find(|l| l.split('\t').next() == Some(name))
            .unwrap_or_else(|| panic!("{module}::{name}: no line in the list"));
        let reason = line.split('\t').nth(8).unwrap_or("");
        assert!(
            !reason.contains("to do"),
            "{module}::{name}: reason has `to do`"
        );
    }
}
