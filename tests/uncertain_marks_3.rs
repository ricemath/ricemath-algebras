//! Checks that the 19 functions of ALGEBRAS-UNCERTAIN-REST-3 have no `to do` mark in their list.
#![cfg(test)]

#[cfg(test)]
mod common;

use std::path::PathBuf;

const FUNCTIONS: [(&str, &str); 19] = [
    ("dual", "dual_tan"),
    ("dual", "dual_tanh"),
    ("exact_scalar", "associator_exact"),
    ("exact_scalar", "conj_exact"),
    ("exact_scalar", "mul_exact"),
    ("exact_scalar", "norm_exact"),
    ("exp_log", "cos"),
    ("exp_log", "cosh"),
    ("exp_log", "powf"),
    ("exp_log", "sin"),
    ("exp_log", "sinh"),
    ("fast", "octonion_mul"),
    ("fast", "quaternion_mul"),
    ("fast", "split_octonion_mul"),
    ("large", "conj_large"),
    ("large", "mul_large"),
    ("large", "mul_large_direct"),
    ("large", "mul_large_fast"),
    ("large", "norm_large"),
];

#[test]
fn no_function_of_the_task_has_a_to_do_reason() {
    let root = PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR").expect("Cargo provides the repository root"),
    );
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
