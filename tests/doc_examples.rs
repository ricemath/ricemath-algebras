//! Runnable README and how-to examples, with documentation coverage checks.
#[cfg(test)]
mod common;

thread_local! {
    static PRINTED: core::cell::RefCell<String> = const { core::cell::RefCell::new(String::new()) };
}

// In this file `println!` collects the text in `PRINTED`, so a test can compare it with the README.
macro_rules! println {
    ($($args:tt)*) => {{
        let text = format!($($args)*);
        PRINTED.with(|printed| {
            printed.borrow_mut().push_str(&text);
            printed.borrow_mut().push('\n');
        });
    }};
}

// Runs an example body and returns the text that it printed.
macro_rules! example {
    ($($body:tt)*) => {{
        PRINTED.with(|printed| printed.borrow_mut().clear());
        let run = || -> Result<(), ricemath_algebras::Error> { $($body)* };
        run().expect("the example gave an error");
        PRINTED.with(|printed| printed.take())
    }};
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root function exports, when reading the index, then each has one row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
<<<<<<< HEAD
    // Generated forms share their plain function's documentation, including in the crate package.
    let generated: String =
        std::fs::read_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated"))
            .expect("generated source folder")
            .map(|entry| {
                std::fs::read_to_string(entry.expect("generated source entry").path())
                    .expect("generated source text")
            })
            .collect();
    let generated_names: std::collections::BTreeSet<&str> = generated
        .lines()
        .filter_map(|line| line.strip_prefix("pub fn "))
        .filter_map(|declaration| declaration.split(['(', '<']).next())
        .collect();
=======
    // Generated forms use the README entry of their plain function.
    let generated: std::collections::BTreeSet<String> =
        std::fs::read_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated"))
            .into_iter()
            .flatten()
            .filter_map(|file| std::fs::read_to_string(file.ok()?.path()).ok())
            .flat_map(|source| {
                source
                    .lines()
                    .filter_map(|line| {
                        line.strip_prefix("pub fn ")?
                            .split_once('(')
                            .map(|(name, _)| name.to_owned())
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
>>>>>>> 1067aceda0e6cc214981b488601582a101a68ccb
    for statement in root.split("pub use ").skip(1) {
        let Some((export, _)) = statement.split_once(';') else {
            continue;
        };
        if export.starts_with("error::")
            || export.starts_with("scalar::")
            || export.starts_with("signature::")
        {
            continue;
        }
        let Some((_, names)) = export.split_once('{') else {
            continue;
        };
        for name in names.trim_end_matches('}').split(',').map(str::trim) {
            // Type and trait re-exports belong to the coefficient documentation.
<<<<<<< HEAD
            if name.chars().next().is_some_and(char::is_lowercase)
                && !generated_names.contains(name)
            {
                assert_eq!(
                    readme.matches(&format!("| `{name}` | ")).count(),
                    1,
                    "root function missing or repeated in README index: {name}"
                );
=======
            if name.chars().next().is_some_and(char::is_lowercase) && !generated.contains(name) {
                assert_eq!(readme.matches(&format!("| `{name}` | ")).count(), 1);
>>>>>>> 1067aceda0e6cc214981b488601582a101a68ccb
            }
        }
    }
}

fn example_1() -> String {
    example! {
        use ricemath_algebras::{Signature, mul, norm};
        let sig = Signature::QUATERNION;
        let i = [0_i64, 1, 0, 0];
        let j = [0_i64, 0, 1, 0];
        let mut product = [0_i64; 4];
        mul(&sig, &i, &j, &mut product)?;
        println!("i j = {product:?}");
        println!("norm = {}", norm(&sig, &product)?);
        println!(
            "split-complex null: {}",
            norm(&Signature::SPLIT_COMPLEX, &[1_i64, 1])?,
        );
        Ok(())
    }
}

fn example_2() -> String {
    example! {
        use ricemath_algebras::{Signature, inverse};
        let mut inv = [0.0_f64; 4];
        match inverse(&Signature::QUATERNION, &[0.0, 0.0, 0.0, 0.0], &mut inv) {
            Ok(()) => println!("{inv:?}"),
            Err(error) => println!("error: {error}"),
        }
        Ok(())
    }
}

fn example_3() -> String {
    example! {
        use ricemath_algebras::{Signature, basis_product};
        let sig = Signature::QUATERNION;
        let (sign, index) = basis_product(&sig, 1, 2)?;
        println!("sign {sign}, index {index}");
        Ok(())
    }
}

fn example_4() -> String {
    example! {
        use ricemath_algebras::{Signature, mul};
        let sig = Signature::QUATERNION;
        let mut product = [0_i64; 4];
        mul(&sig, &[0, 1, 0, 0], &[0, 0, 1, 0], &mut product)?;
        println!("{product:?}");
        Ok(())
    }
}

fn example_5() -> String {
    example! {
        use ricemath_algebras::{Signature, conj};
        let sig = Signature::QUATERNION;
        let mut c = [0.0_f64; 4];
        conj(&sig, &[1.0, 2.0, 3.0, 4.0], &mut c)?;
        println!("{c:?}");
        Ok(())
    }
}

fn example_6() -> String {
    example! {
        use ricemath_algebras::{Signature, norm};
        let n = norm(&Signature::QUATERNION, &[1_i64, 2, 3, 4])?;
        println!("{n}");
        Ok(())
    }
}

fn example_7() -> String {
    example! {
        use ricemath_algebras::{Signature, inverse};
        let mut inv = [0.0_f64; 4];
        inverse(&Signature::QUATERNION, &[1.0, 2.0, 3.0, 4.0], &mut inv)?;
        println!("{inv:?}");
        Ok(())
    }
}

fn example_8() -> String {
    example! {
        use ricemath_algebras::{Signature, div_right};
        let mut q = [0.0_f64; 4];
        div_right(
            &Signature::QUATERNION,
            &[1.0, 2.0, 3.0, 4.0],
            &[0.0, 1.0, 0.0, 0.0],
            &mut q,
        )?;
        println!("{q:?}");
        Ok(())
    }
}

fn example_9() -> String {
    example! {
        use ricemath_algebras::{Signature, div_left};
        let mut q = [0.0_f64; 4];
        div_left(
            &Signature::QUATERNION,
            &[1.0, 2.0, 3.0, 4.0],
            &[0.0, 1.0, 0.0, 0.0],
            &mut q,
        )?;
        println!("{q:?}");
        Ok(())
    }
}

fn example_10() -> String {
    example! {
        use ricemath_algebras::{Signature, commutator};
        let mut c = [0_i64; 4];
        commutator(
            &Signature::QUATERNION,
            &[0, 1, 0, 0],
            &[0, 0, 1, 0],
            &mut c,
        )?;
        println!("{c:?}");
        Ok(())
    }
}

fn example_11() -> String {
    example! {
        use ricemath_algebras::{Signature, associator};
        let e1 = [0_i64, 1, 0, 0, 0, 0, 0, 0];
        let e2 = [0_i64, 0, 1, 0, 0, 0, 0, 0];
        let e4 = [0_i64, 0, 0, 0, 1, 0, 0, 0];
        let mut r = [0_i64; 8];
        associator(&Signature::OCTONION, &e1, &e2, &e4, &mut r)?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_12() -> String {
    example! {
        use ricemath_algebras::{Signature, is_commutative};
        println!("{}", is_commutative(&Signature::QUATERNION));
        println!("{}", is_commutative(&Signature::COMPLEX));
        Ok(())
    }
}

fn example_13() -> String {
    example! {
        use ricemath_algebras::{Signature, is_associative};
        println!("{}", is_associative(&Signature::QUATERNION));
        println!("{}", is_associative(&Signature::OCTONION));
        Ok(())
    }
}

fn example_14() -> String {
    example! {
        use ricemath_algebras::{Signature, is_alternative};
        println!("{}", is_alternative(&Signature::OCTONION));
        println!("{}", is_alternative(&Signature::SEDENION));
        Ok(())
    }
}

fn example_15() -> String {
    example! {
        use ricemath_algebras::{Signature, is_flexible};
        println!("{}", is_flexible(&Signature::OCTONION));
        println!("{}", is_flexible(&Signature::SEDENION));
        Ok(())
    }
}

fn example_16() -> String {
    example! {
        use ricemath_algebras::{Signature, is_composition};
        println!("{}", is_composition(&Signature::OCTONION));
        println!("{}", is_composition(&Signature::SEDENION));
        Ok(())
    }
}

fn example_17() -> String {
    example! {
        use ricemath_algebras::{Signature, exp};
        let mut e = [0.0_f64; 4];
        exp(&Signature::QUATERNION, &[0.0, 1.0, 0.0, 0.0], &mut e)?;
        println!("{e:?}");
        Ok(())
    }
}

fn example_18() -> String {
    example! {
        use ricemath_algebras::{Signature, ln};
        let mut l = [0.0_f64; 4];
        ln(&Signature::QUATERNION, &[1.0, 1.0, 1.0, 1.0], &mut l)?;
        println!("{l:?}");
        Ok(())
    }
}

fn example_19() -> String {
    example! {
        use ricemath_algebras::{Signature, powf};
        let mut r = [0.0_f64; 4];
        powf(&Signature::QUATERNION, &[1.0, 1.0, 1.0, 1.0], 2.0, &mut r)?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_20() -> String {
    example! {
        use ricemath_algebras::split_polar;
        let p = split_polar(&[5.0_f64, 3.0])?;
        println!("{p:?}");
        Ok(())
    }
}

fn example_21() -> String {
    example! {
        use ricemath_algebras::split_from_polar;
        let z = split_from_polar(2.0_f64, 0.5)?;
        println!("{z:?}");
        Ok(())
    }
}

fn example_22() -> String {
    example! {
        use ricemath_algebras::to_null_basis;
        let p = to_null_basis(&[3_i64, 1])?;
        println!("{p:?}");
        Ok(())
    }
}

fn example_23() -> String {
    example! {
        use ricemath_algebras::from_null_basis;
        let z = from_null_basis(&[4.0_f64, 2.0])?;
        println!("{z:?}");
        Ok(())
    }
}

fn example_24() -> String {
    example! {
        use ricemath_algebras::split_quaternion_to_matrix;
        let m = split_quaternion_to_matrix(&[1_i64, 2, 3, 4])?;
        println!("{m:?}");
        Ok(())
    }
}

fn example_25() -> String {
    example! {
        use ricemath_algebras::split_quaternion_from_matrix;
        let q = split_quaternion_from_matrix(&[1.0_f64, 2.0, 3.0, 4.0])?;
        println!("{q:?}");
        Ok(())
    }
}

fn example_26() -> String {
    example! {
        use ricemath_algebras::split_quaternion_kind;
        let k = split_quaternion_kind(&[1_i64, 2, 3, 4])?;
        println!("{k}");
        Ok(())
    }
}

fn example_27() -> String {
    example! {
        use ricemath_algebras::dual_sin;
        let r = dual_sin(&[0.5_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_28() -> String {
    example! {
        use ricemath_algebras::dual_cos;
        let r = dual_cos(&[0.5_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_29() -> String {
    example! {
        use ricemath_algebras::dual_tan;
        let r = dual_tan(&[0.5_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_30() -> String {
    example! {
        use ricemath_algebras::dual_sinh;
        let r = dual_sinh(&[0.5_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_31() -> String {
    example! {
        use ricemath_algebras::dual_cosh;
        let r = dual_cosh(&[0.5_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_32() -> String {
    example! {
        use ricemath_algebras::dual_tanh;
        let r = dual_tanh(&[0.5_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_33() -> String {
    example! {
        use ricemath_algebras::dual_atan;
        let r = dual_atan(&[0.5_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_34() -> String {
    example! {
        use ricemath_algebras::dual_sqrt;
        let r = dual_sqrt(&[4.0_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_35() -> String {
    example! {
        use ricemath_algebras::dual_powf;
        let r = dual_powf(&[2.0_f64, 1.0], 3.0)?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_36() -> String {
    example! {
        use ricemath_algebras::{Signature, left_mul_matrix};
        let mut m = [0_i64; 4];
        left_mul_matrix(&Signature::COMPLEX, &[1, 2], &mut m)?;
        println!("{m:?}");
        Ok(())
    }
}

fn example_37() -> String {
    example! {
        use ricemath_algebras::{Signature, right_mul_matrix};
        let mut m = [0_i64; 4];
        right_mul_matrix(&Signature::COMPLEX, &[1, 2], &mut m)?;
        println!("{m:?}");
        Ok(())
    }
}

fn example_38() -> String {
    example! {
        use ricemath_algebras::cross7;
        let w = cross7(&[1_i64, 0, 0, 0, 0, 0, 0], &[0, 1, 0, 0, 0, 0, 0])?;
        println!("{w:?}");
        Ok(())
    }
}

fn example_39() -> String {
    example! {
        use ricemath_algebras::Signature;
        use ricemath_algebras::division::moufang_left;
        let e1 = [0_i64, 1, 0, 0, 0, 0, 0, 0];
        let e2 = [0_i64, 0, 1, 0, 0, 0, 0, 0];
        let e4 = [0_i64, 0, 0, 0, 1, 0, 0, 0];
        let mut d = [0_i64; 8];
        moufang_left(&Signature::OCTONION, &e1, &e2, &e4, &mut d)?;
        println!("{d:?}");
        Ok(())
    }
}

fn example_40() -> String {
    example! {
        use ricemath_algebras::Signature;
        use ricemath_algebras::division::moufang_middle;
        let e1 = [0_i64, 1, 0, 0, 0, 0, 0, 0];
        let e2 = [0_i64, 0, 1, 0, 0, 0, 0, 0];
        let e4 = [0_i64, 0, 0, 0, 1, 0, 0, 0];
        let mut d = [0_i64; 8];
        moufang_middle(&Signature::OCTONION, &e1, &e2, &e4, &mut d)?;
        println!("{d:?}");
        Ok(())
    }
}

fn example_41() -> String {
    example! {
        use ricemath_algebras::Signature;
        use ricemath_algebras::division::moufang_right;
        let e1 = [0_i64, 1, 0, 0, 0, 0, 0, 0];
        let e2 = [0_i64, 0, 1, 0, 0, 0, 0, 0];
        let e4 = [0_i64, 0, 0, 0, 1, 0, 0, 0];
        let mut d = [0_i64; 8];
        moufang_right(&Signature::OCTONION, &e1, &e2, &e4, &mut d)?;
        println!("{d:?}");
        Ok(())
    }
}

fn example_42() -> String {
    example! {
        use ricemath_algebras::dual::dual_asin;
        let r = dual_asin(&[0.5_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_43() -> String {
    example! {
        use ricemath_algebras::dual::dual_acos;
        let r = dual_acos(&[0.5_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_44() -> String {
    example! {
        use ricemath_algebras::dual::dual_asinh;
        let r = dual_asinh(&[0.5_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_45() -> String {
    example! {
        use ricemath_algebras::dual::dual_acosh;
        let r = dual_acosh(&[2.0_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_46() -> String {
    example! {
        use ricemath_algebras::dual::dual_atanh;
        let r = dual_atanh(&[0.5_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_47() -> String {
    example! {
        use ricemath_algebras::dual::dual_exp_m1;
        let r = dual_exp_m1(&[0.5_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_48() -> String {
    example! {
        use ricemath_algebras::dual::dual_ln_1p;
        let r = dual_ln_1p(&[0.5_f64, 1.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_49() -> String {
    example! {
        use ricemath_algebras::Signature;
        use ricemath_algebras::exp_log::sin;
        let mut r = [0.0_f64; 2];
        sin(&Signature::COMPLEX, &[0.5, 0.25], &mut r)?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_50() -> String {
    example! {
        use ricemath_algebras::Signature;
        use ricemath_algebras::exp_log::cos;
        let mut r = [0.0_f64; 2];
        cos(&Signature::COMPLEX, &[0.5, 0.25], &mut r)?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_51() -> String {
    example! {
        use ricemath_algebras::Signature;
        use ricemath_algebras::exp_log::sinh;
        let mut r = [0.0_f64; 2];
        sinh(&Signature::COMPLEX, &[0.5, 0.25], &mut r)?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_52() -> String {
    example! {
        use ricemath_algebras::Signature;
        use ricemath_algebras::exp_log::cosh;
        let mut r = [0.0_f64; 2];
        cosh(&Signature::COMPLEX, &[0.5, 0.25], &mut r)?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_53() -> String {
    example! {
        use ricemath_algebras::split_complex::split_sqrt;
        let r = split_sqrt(&[4.0_f64, 0.0])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_54() -> String {
    example! {
        use ricemath_algebras::split_complex::split_sin;
        let r = split_sin(&[0.5_f64, 0.25])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_55() -> String {
    example! {
        use ricemath_algebras::split_complex::split_cos;
        let r = split_cos(&[0.5_f64, 0.25])?;
        println!("{r:?}");
        Ok(())
    }
}

fn example_56() -> String {
    example! {
        use ricemath_algebras::Signature;
        use ricemath_algebras::matrix::two_term_zero_divisors;
        let mut pairs = [[0_i8; 6]; 4];
        let count = two_term_zero_divisors(&Signature::SEDENION, &mut pairs);
        println!("{count} {:?}", pairs.first());
        Ok(())
    }
}

fn example_57() -> String {
    example! {
        use ricemath_algebras::Signature;
        use ricemath_algebras::matrix::is_zero_divisor_pair;
        let mut a = [0_i64; 16];
        let mut b = [0_i64; 16];
        a[1] = 1;
        a[10] = 1;
        b[4] = 1;
        b[15] = -1;
        println!("{}", is_zero_divisor_pair(&Signature::SEDENION, &a, &b)?);
        Ok(())
    }
}

/// The printed text of each README example, in the order of the README.
fn readme_example_outputs() -> Vec<String> {
    vec![
        example_1(),
        example_2(),
        example_3(),
        example_4(),
        example_5(),
        example_6(),
        example_7(),
        example_8(),
        example_9(),
        example_10(),
        example_11(),
        example_12(),
        example_13(),
        example_14(),
        example_15(),
        example_16(),
        example_17(),
        example_18(),
        example_19(),
        example_20(),
        example_21(),
        example_22(),
        example_23(),
        example_24(),
        example_25(),
        example_26(),
        example_27(),
        example_28(),
        example_29(),
        example_30(),
        example_31(),
        example_32(),
        example_33(),
        example_34(),
        example_35(),
        example_36(),
        example_37(),
        example_38(),
        example_39(),
        example_40(),
        example_41(),
        example_42(),
        example_43(),
        example_44(),
        example_45(),
        example_46(),
        example_47(),
        example_48(),
        example_49(),
        example_50(),
        example_51(),
        example_52(),
        example_53(),
        example_54(),
        example_55(),
        example_56(),
        example_57(),
    ]
}

/// The Rust blocks that a `Result:` block follows, with the text of that block.
fn readme_examples() -> Vec<(String, String)> {
    let mut found = Vec::new();
    for tail in include_str!("../README.md").split("```rust\n").skip(1) {
        let (body, rest) = tail.split_once("```").expect("unclosed Rust block");
        if let Some(result) = rest.strip_prefix("\n\nResult:\n\n```text\n") {
            let (printed, _) = result.split_once("```").expect("unclosed Result block");
            found.push((body.to_string(), printed.to_string()));
        }
    }
    found
}

#[test]
fn readme_rust_blocks_have_runnable_copies() {
    // Given README examples, when checking test source, then every body is copied.
    let source: Vec<_> = include_str!("doc_examples.rs")
        .lines()
        .map(str::trim)
        .collect();
    let examples = readme_examples();
    assert_eq!(examples.len(), readme_example_outputs().len());
    for (body, _) in &examples {
        let lines: Vec<_> = body.lines().map(str::trim).collect();
        let empty: [&str; 0] = [];
        assert_ne!(lines, empty);
        assert!(
            source.windows(lines.len()).any(|window| window == lines),
            "no tested copy of {body}"
        );
    }
}

#[test]
fn readme_examples_give_the_printed_result() {
    // Given each README example, when it runs, then its output is the block after it.
    let outputs = readme_example_outputs();
    for (k, ((body, printed), output)) in readme_examples().iter().zip(&outputs).enumerate() {
        assert_eq!(
            printed,
            output,
            "example {} gives another result:\n{body}",
            k + 1
        );
    }
}

#[test]
fn guide_pages_have_sections_and_runnable_blocks() {
    // Given task pages, when inspected, then sections and runnable copies exist.
    let pages = [
        include_str!("../docs/guide/cayley-dickson-products-and-norms.md"),
        include_str!("../docs/guide/check-algebra-properties.md"),
        include_str!("../docs/guide/algebra-inverses-and-quotients.md"),
        include_str!("../docs/guide/algebra-exponentials-logarithms-and-powers.md"),
        include_str!("../docs/guide/split-complex-polar-and-null-coordinates.md"),
        include_str!("../docs/guide/split-quaternion-matrix-form.md"),
        include_str!("../docs/guide/dual-number-derivatives.md"),
        include_str!(
            "../docs/guide/multiplication-matrices-and-seven-dimensional-cross-product.md"
        ),
    ];
    let source: Vec<_> = include_str!("doc_examples.rs")
        .lines()
        .map(str::trim)
        .collect();
    for page in pages {
        for section in ["Inputs", "Errors", "Accuracy", "Pitfalls", "Related"] {
            assert!(page.contains(&format!("## {section}")), "missing {section}");
        }
        assert!(page.lines().count() <= 70);
        assert_eq!(page.matches("```rust\n").count(), 1);
        let (_, tail) = page.split_once("```rust\n").expect("Rust block");
        let (body, _) = tail.split_once("```").expect("closed Rust block");
        let lines: Vec<_> = body.lines().map(str::trim).collect();
        let empty: [&str; 0] = [];
        assert_ne!(lines, empty);
        assert!(source.windows(lines.len()).any(|window| window == lines));
    }
}

#[test]
fn cayley_dickson_products_and_norms_block_1() -> Result<(), ricemath_algebras::Error> {
    use ricemath_algebras::{Signature, basis_product, conj, mul, norm};
    let sig = Signature::QUATERNION;
    let i = [0_i64, 1, 0, 0]; // Dimensionless basis coefficients.
    let j = [0_i64, 0, 1, 0];
    let mut product = [0_i64; 4];
    mul(&sig, &i, &j, &mut product)?;
    let mut conjugate = [0_i64; 4];
    conj(&sig, &product, &mut conjugate)?;
    assert_eq!(basis_product(&sig, 1, 2)?, (1, 3));
    assert_eq!(product, [0, 0, 0, 1]);
    let n = norm(&sig, &product)?;
    println!("i j = {product:?}; conjugate = {conjugate:?}; N = {n}");
    assert_eq!(norm(&Signature::SPLIT_COMPLEX, &[1_i64, 1])?, 0);
    Ok(())
}

#[test]
fn check_algebra_properties_block_1() -> Result<(), ricemath_algebras::Error> {
    use ricemath_algebras::{
        Signature, is_alternative, is_associative, is_commutative, is_composition, is_flexible,
    };
    let sig = Signature::new(&[-1, -1, -1])?; // Octonion gammas, unit 1.
    let laws = [
        is_commutative(&sig),
        is_associative(&sig),
        is_alternative(&sig),
        is_flexible(&sig),
        is_composition(&sig),
    ];
    println!("commutative, associative, alternative, flexible, composition: {laws:?}");
    assert_eq!(laws, [false, false, true, true, true]);
    Ok(())
}

#[test]
fn algebra_inverses_and_quotients_block_1() -> Result<(), ricemath_algebras::Error> {
    use ricemath_algebras::{Signature, div_left, div_right, inverse};
    let sig = Signature::QUATERNION;
    let i = [0.0_f64, 1.0, 0.0, 0.0]; // Dimensionless coefficients.
    let j = [0.0_f64, 0.0, 1.0, 0.0];
    let [mut inv, mut right, mut left] = [[0.0_f64; 4]; 3];
    inverse(&sig, &j, &mut inv)?;
    div_right(&sig, &i, &j, &mut right)?;
    div_left(&sig, &i, &j, &mut left)?;
    println!("inverse(j) = {inv:?}; i inverse(j) = {right:?}; inverse(j) i = {left:?}");
    assert!((right[3] + 1.0).abs() <= f64::EPSILON);
    assert!((left[3] - 1.0).abs() <= f64::EPSILON);
    Ok(())
}

#[test]
fn algebra_exponentials_logarithms_and_powers_block_1() -> Result<(), ricemath_algebras::Error> {
    use ricemath_algebras::{Signature, exp, ln, powf};
    let sig = Signature::DUAL;
    let a = [1.0_f64, 1.0]; // Dimensionless: 1 + epsilon, epsilon squared is zero.
    let [mut logarithm, mut recovered, mut square] = [[0.0_f64; 2]; 3];
    ln(&sig, &a, &mut logarithm)?;
    exp(&sig, &logarithm, &mut recovered)?;
    powf(&sig, &a, 2.0, &mut square)?;
    println!("ln(a) = {logarithm:?}; exp(ln(a)) = {recovered:?}; a^2 = {square:?}");
    assert!((recovered[0] - a[0]).abs() <= f64::EPSILON);
    assert!((square[1] - 2.0).abs() <= f64::EPSILON);
    Ok(())
}

#[test]
fn split_complex_polar_and_null_coordinates_block_1() -> Result<(), ricemath_algebras::Error> {
    use ricemath_algebras::{from_null_basis, split_from_polar, split_polar, to_null_basis};
    let z = [2.0_f64, 1.0]; // Dimensionless coefficients in the right sector.
    let [rho, phi] = split_polar(&z)?; // rho: unit 1; phi: rad.
    let recovered = split_from_polar(rho, phi)?;
    let null = to_null_basis(&z)?;
    let cartesian = from_null_basis(&null)?;
    println!("rho = {rho}, phi = {phi} rad; recovered = {recovered:?}; null = {null:?}");
    for (actual, expected) in recovered.iter().zip(z) {
        assert!((actual - expected).abs() <= 16.0 * f64::EPSILON * expected.abs());
    }
    assert!((cartesian[0] - z[0]).abs() <= f64::EPSILON);
    Ok(())
}

#[test]
fn guide_index_covers_readme_tasks() -> Result<(), Box<dyn core::error::Error>> {
    // Given README task links, when consulting the index, then every page and question map is present.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    assert!(index.contains("## Which function do I need?"));
    for tail in include_str!("../README.md").split("](docs/guide/").skip(1) {
        let (page, _) = tail.split_once(')').ok_or("unclosed guide link")?;
        if page != "index.md" {
            assert!(root.join("docs/guide").join(page).is_file(), "{page}");
            assert!(index.matches(&format!("]({page})")).count() >= 2, "{page}");
        }
    }
    Ok(())
}

#[test]
fn split_quaternion_matrix_form_block_1() -> Result<(), ricemath_algebras::Error> {
    use ricemath_algebras::{
        split_quaternion_from_matrix, split_quaternion_kind, split_quaternion_to_matrix,
    };
    let q = [1.0_f64, 2.0, 3.0, 4.0]; // Dimensionless, in the split-quaternion basis.
    let matrix = split_quaternion_to_matrix(&q)?; // Row-major [m00, m01, m10, m11].
    let recovered = split_quaternion_from_matrix(&matrix)?;
    let kind = split_quaternion_kind(&q)?;
    println!("matrix = {matrix:?}; recovered = {recovered:?}; kind = {kind}");
    for (actual, expected) in recovered.iter().zip(q) {
        assert!((actual - expected).abs() <= f64::EPSILON * expected.abs());
    }
    assert_eq!(kind, -1); // Hyperbolic vector part.
    Ok(())
}

#[test]
fn dual_number_derivatives_block_1() -> Result<(), ricemath_algebras::Error> {
    use ricemath_algebras::{dual_powf, dual_sqrt};
    let x = [2.0_f64, 1.0]; // Value and derivative seed, both dimensionless.
    let squared = dual_powf(&x, 2.0)?;
    let recovered = dual_sqrt(&squared)?; // Carries the derivative through the chain.
    println!("x squared = {squared:?}; square root = {recovered:?}");
    for (actual, expected) in recovered.iter().zip(x) {
        assert!((actual - expected).abs() <= 16.0 * f64::EPSILON * expected.abs());
    }
    Ok(())
}

#[test]
fn multiplication_matrices_and_seven_dimensional_cross_product_block_1()
-> Result<(), ricemath_algebras::Error> {
    use ricemath_algebras::{Signature, cross7, left_mul_matrix, right_mul_matrix};
    let sig = Signature::QUATERNION;
    let a = [0_i64, 1, 0, 0]; // Dimensionless quaternion i.
    let [mut left, mut right] = [[0_i64; 16]; 2];
    left_mul_matrix(&sig, &a, &mut left)?;
    right_mul_matrix(&sig, &a, &mut right)?;
    assert_ne!(left, right); // a x and x a are different maps.
    let u = [1_i64, 0, 0, 0, 0, 0, 0]; // e1 through e7, without a real coefficient.
    let v = [0_i64, 1, 0, 0, 0, 0, 0];
    let cross = cross7(&u, &v)?;
    assert_eq!(cross, [0, 0, 1, 0, 0, 0, 0]);
    assert_eq!(cross7(&u, &u)?, [0; 7]);
    println!("left = {left:?}; right = {right:?}; cross = {cross:?}");
    Ok(())
}
