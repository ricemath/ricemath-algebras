//! Number-form metadata and checked conversions preserve the plain API's results.

#[cfg(test)]
mod common;

use ricemath_algebras::{Error, Fraction, Signature, cd, dual, large};

#[test]
fn assigned_lists_have_no_unresolved_forms() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let lists = root.join("docs/number-forms");
    if !lists.is_dir() {
        println!("number-form metadata is absent from the packaged crate");
        return;
    }
    for module in [
        "cd",
        "division",
        "dual",
        "exact",
        "exact_scalar",
        "exp_log",
        "expression",
        "fast",
        "integral",
        "interval",
        "large",
    ] {
        let text = std::fs::read_to_string(lists.join(format!("{module}.tsv"))).unwrap();
        for line in text.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = line.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {line}");
            assert!(!cells.contains(&"?"), "{module}: {line}");
            if cells.iter().skip(1).take(5).any(|cell| *cell == "-") {
                assert!(!cells[8].is_empty(), "{module}: missing reason: {line}");
            }
        }
    }
}

#[test]
fn ratio_norms_match_plain_bits_for_fractions_and_integer_widths() {
    let sig = Signature::COMPLEX;
    let plain = cd::norm(&sig, &[1.0_f64 / 3.0, -2.0 / 7.0]).unwrap();
    let pairs = [(1_i64, 3_i64), (-2, 7)];
    let fractions = [Fraction::new(1, 3).unwrap(), Fraction::new(-2, 7).unwrap()];
    for got in [
        cd::norm_ratio(&sig, &pairs, &mut [0.0; 2]).unwrap(),
        cd::norm_ratio(&sig, &fractions, &mut [0.0; 2]).unwrap(),
        large::norm_large_ratio(&[-1], &pairs, &mut [0.0; 2]).unwrap(),
    ] {
        assert_eq!(got.to_bits(), plain.to_bits());
    }
    let plain = cd::norm(&sig, &[3.0_f64, -4.0]).unwrap();
    for got in [
        ricemath_algebras::norm_ratio(&sig, &[3_i32, -4], &mut [0.0; 2]).unwrap(),
        cd::norm_ratio(&sig, &[3_i64, -4], &mut [0.0; 2]).unwrap(),
    ] {
        assert_eq!(got.to_bits(), plain.to_bits());
    }
}

#[test]
fn dual_power_ratio_exponent_matches_plain_bits() {
    let input = [4.0, 2.0];
    let plain = dual::dual_powf(&input, 0.5).unwrap().map(f64::to_bits);
    let got = ricemath_algebras::dual_powf_ratio(&input, (1, 2)).unwrap();
    assert_eq!(got.map(f64::to_bits), plain);
}

#[test]
fn ratio_forms_reject_invalid_or_unrepresentable_inputs_and_short_work() {
    let sig = Signature::COMPLEX;
    for result in [
        cd::norm_ratio(&sig, &[(1, 0), (0, 1)], &mut [0.0; 2]),
        cd::norm_ratio(&sig, &[9_007_199_254_740_993_i64, 0], &mut [0.0; 2]),
        cd::norm_ratio(&sig, &[1_i32, 0], &mut [0.0; 1]),
        large::norm_large_ratio(&[-1], &[(1, 0), (0, 1)], &mut [0.0; 2]),
    ] {
        assert!(matches!(result, Err(Error::InvalidInput { .. })));
    }
    assert!(matches!(
        dual::dual_powf_ratio(&[4.0, 1.0], (1, 0)),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn integer_values_that_f64_cannot_represent_are_rejected() {
    use ricemath_algebras::{ExactNumber, Fraction};

    assert_eq!(
        9_007_199_254_740_992_i64.to_f64(),
        Some(9_007_199_254_740_992.0)
    );
    assert_eq!(9_007_199_254_740_993_i64.to_f64(), None);
    assert_eq!(u64::MAX.to_f64(), None);
    assert_eq!(i32::MIN.to_f64(), Some(-2_147_483_648.0));
    assert_eq!(7_u32.to_f64(), Some(7.0));
    assert_eq!(
        (1, 3).to_f64(),
        Fraction::new(1, 3).and_then(Fraction::to_float)
    );
    assert_eq!((1, 0).to_f64(), None);
}

#[test]
fn the_check_finds_a_new_function_and_an_open_cell() {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    fn tool(root: &Path, args: &[&str]) -> (bool, String) {
        let run = Command::new("python3")
            .arg("-I")
            .arg(root.join("tools/gen_number_forms.py"))
            .args(args)
            .output()
            .unwrap();
        let text = [run.stdout, run.stderr].concat();
        (run.status.success(), String::from_utf8(text).unwrap())
    }

    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !here.join("tools").is_dir()
        || !Command::new("python3")
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success())
    {
        println!("number form tool check is absent from the packaged crate");
        return;
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("number-forms");
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("tools")).unwrap();
    std::fs::copy(
        here.join("tools/gen_number_forms.py"),
        root.join("tools/gen_number_forms.py"),
    )
    .unwrap();
    let source = root.join("src/a.rs");
    std::fs::write(
        &source,
        "/// `half(1.0)`\npub fn half(x: f64) -> Result<f64, Error> {}\n\npub fn half_u() {}\n",
    )
    .unwrap();
    assert!(tool(&root, &["--write", "a"]).0);
    assert_eq!(
        tool(&root, &["--check"]),
        (
            true,
            "number forms: ok, 1 modules; without a list: none\n".into()
        )
    );
    let text = std::fs::read_to_string(&source).unwrap();
    std::fs::write(
        &source,
        format!("{text}\npub fn twice(x: f64) -> f64 {{}}\n"),
    )
    .unwrap();
    let (ok, message) = tool(&root, &["--check"]);
    assert!(!ok && message.contains("a.tsv: is old"), "{message}");
    assert!(tool(&root, &["--write", "a"]).0);
    let (ok, message) = tool(&root, &["--check"]);
    assert!(
        !ok && message.contains("twice: replace the `?`"),
        "{message}"
    );
}
