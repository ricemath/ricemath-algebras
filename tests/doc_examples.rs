//! Runnable README and how-to examples, with documentation coverage checks.
#[cfg(test)]
mod common;

#[test]
fn readme_block_1() -> Result<(), ricemath_algebras::Error> {
    use ricemath_algebras::{Signature, mul, norm};
    let sig = Signature::QUATERNION;
    let i = [0_i64, 1, 0, 0];
    let j = [0_i64, 0, 1, 0];
    let mut product = [0_i64; 4];
    mul(&sig, &i, &j, &mut product)?;
    assert_eq!(product, [0, 0, 0, 1]); // i j = k
    assert_eq!(norm(&sig, &product)?, 1);
    assert_eq!(norm(&Signature::SPLIT_COMPLEX, &[1_i64, 1])?, 0);
    Ok(())
}

#[test]
fn readme_indexes_every_root_function() {
    // Given root function exports, when reading the index, then each has one row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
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
            if !name.is_empty() {
                assert_eq!(
                    readme.matches(&format!("| [`{name}`](#{name}) | ")).count(),
                    1
                );
            }
        }
    }
}

#[test]
fn readme_rust_blocks_have_runnable_copies() {
    // Given README Rust blocks, when checking test source, then every body is copied.
    let source: Vec<_> = include_str!("doc_examples.rs")
        .lines()
        .map(str::trim)
        .collect();
    let mut count = 0;
    for tail in include_str!("../README.md").split("```rust\n").skip(1) {
        let Some((body, _)) = tail.split_once("```") else {
            assert!(tail.is_empty(), "unclosed Rust block");
            continue;
        };
        let lines: Vec<_> = body.trim_end().lines().map(str::trim).collect();
        let empty: [&str; 0] = [];
        assert_ne!(lines, empty);
        assert!(source.windows(lines.len()).any(|window| window == lines));
        count += 1;
    }
    assert_eq!(count, readme_examples::EXAMPLES.len());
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
        let lines: Vec<_> = body.trim_end().lines().map(str::trim).collect();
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
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    // Given README and guides, when following local links, then targets stay in the repo and exist.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let mut documents = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "md") {
            documents.push(path);
        }
    }
    for document in documents {
        let contents = std::fs::read_to_string(&document)?;
        for tail in contents.split("](").skip(1) {
            let (link, _) = tail.split_once(')').ok_or("unclosed link")?;
            if link.starts_with("https://") {
                // Absolute links point to the public repository or to other public pages.
                assert!(!link.contains(' '), "{link}");
                continue;
            }
            let (target, _) = link.split_once('#').unwrap_or((link, ""));
            let parent = document.parent().ok_or("document parent")?;
            let resolved = if target.is_empty() {
                document.clone()
            } else {
                parent.join(target)
            };
            assert!(resolved.exists(), "{}: {link}", document.display());
            assert!(resolved.canonicalize()?.starts_with(&root), "{link}");
        }
    }
    Ok(())
}

#[test]
fn guide_index_covers_readme_tasks() -> Result<(), Box<dyn core::error::Error>> {
    // Given README task links, when consulting the index, then every page and question map is present.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    assert!(index.contains("## Which function do I need?"));
    for tail in include_str!("../README.md")
        .split("](https://github.com/ricemath/ricemath-algebras/blob/main/docs/guide/")
        .skip(1)
    {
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

mod readme_examples {
    //! Runs each README example and compares its output with the block after it.
    use core::cell::RefCell;
    use core::fmt::Write as _;
    use ricemath_algebras::Error;

    thread_local! {
        static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
    }

    fn push(args: core::fmt::Arguments<'_>) {
        OUTPUT.with(|text| {
            let _ = writeln!(text.borrow_mut(), "{args}");
        });
    }

    // The example text uses println!. This macro keeps each line for the comparison.
    macro_rules! println {
        ($($arg:tt)*) => {
            push(format_args!($($arg)*))
        };
    }

    mod quick_start_1 {
        use super::push;
        macro_rules! println { ($($arg:tt)*) => { push(format_args!($($arg)*)) }; }
        use ricemath_algebras::{Signature, mul, norm};

        fn main() -> Result<(), ricemath_algebras::Error> {
            let sig = Signature::QUATERNION;
            let i = [0_i64, 1, 0, 0];
            let j = [0_i64, 0, 1, 0];
            let mut product = [0_i64; 4];
            mul(&sig, &i, &j, &mut product)?; // i j = k
            println!("i j = {product:?}");
            println!("norm = {}", norm(&sig, &product)?);
            // A split-complex number can have norm 0 and not be zero.
            println!(
                "null element norm = {}",
                norm(&Signature::SPLIT_COMPLEX, &[1_i64, 1])?
            );
            Ok(())
        }
        pub(super) fn run() -> Result<(), ricemath_algebras::Error> {
            main()
        }
    }

    mod quick_start_2 {
        use super::push;
        macro_rules! println { ($($arg:tt)*) => { push(format_args!($($arg)*)) }; }
        use ricemath_algebras::{Signature, norm};

        fn main() {
            let sig = Signature::QUATERNION;
            let too_short = [1_i64, 2, 3]; // A quaternion has 4 parts.
            match norm(&sig, &too_short) {
                Ok(value) => println!("norm = {value}"),
                Err(error) => println!("error: {error}"),
            }
        }
        pub(super) fn run() -> Result<(), ricemath_algebras::Error> {
            main();
            Ok(())
        }
    }

    fn ex_basis_product() -> Result<(), Error> {
        use ricemath_algebras::{Signature, basis_product};
        let (sign, index) = basis_product(&Signature::QUATERNION, 1, 2)?; // i j
        println!("sign = {sign}, index = {index}");
        Ok(())
    }

    fn ex_mul() -> Result<(), Error> {
        use ricemath_algebras::{Signature, mul};
        let sig = Signature::QUATERNION;
        let i = [0_i64, 1, 0, 0];
        let j = [0_i64, 0, 1, 0];
        let mut out = [0_i64; 4];
        mul(&sig, &i, &j, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_conj() -> Result<(), Error> {
        use ricemath_algebras::{Signature, conj};
        let a = [1_i64, 2, 3, 4];
        let mut out = [0_i64; 4];
        conj(&Signature::QUATERNION, &a, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_norm() -> Result<(), Error> {
        use ricemath_algebras::{Signature, norm};
        let a = [1_i64, 2, 3, 4];
        println!("{}", norm(&Signature::QUATERNION, &a)?);
        Ok(())
    }

    fn ex_inverse() -> Result<(), Error> {
        use ricemath_algebras::{Signature, inverse};
        let a = [1.0_f64, 2.0, 2.0, 4.0];
        let mut out = [0.0_f64; 4];
        inverse(&Signature::QUATERNION, &a, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_div_right() -> Result<(), Error> {
        use ricemath_algebras::{Signature, div_right};
        let a = [1.0_f64, 2.0, 0.0, 0.0];
        let b = [0.0_f64, 1.0, 0.0, 0.0];
        let mut out = [0.0_f64; 4];
        div_right(&Signature::QUATERNION, &a, &b, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_div_left() -> Result<(), Error> {
        use ricemath_algebras::{Signature, div_left};
        let a = [1.0_f64, 2.0, 0.0, 0.0];
        let b = [0.0_f64, 1.0, 0.0, 0.0];
        let mut out = [0.0_f64; 4];
        div_left(&Signature::QUATERNION, &a, &b, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_commutator() -> Result<(), Error> {
        use ricemath_algebras::{Signature, commutator};
        let i = [0_i64, 1, 0, 0];
        let j = [0_i64, 0, 1, 0];
        let mut out = [0_i64; 4];
        commutator(&Signature::QUATERNION, &i, &j, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_associator() -> Result<(), Error> {
        use ricemath_algebras::{Signature, associator};
        let a = [0_i64, 1, 0, 0, 0, 0, 0, 0];
        let b = [0_i64, 0, 1, 0, 0, 0, 0, 0];
        let c = [0_i64, 0, 0, 0, 1, 0, 0, 0];
        let mut out = [0_i64; 8];
        associator(&Signature::OCTONION, &a, &b, &c, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_moufang_left() -> Result<(), Error> {
        use ricemath_algebras::{Signature, division::moufang_left};
        let x = [0_i64, 1, 0, 0, 0, 0, 0, 0];
        let y = [0_i64, 0, 1, 0, 0, 0, 0, 0];
        let z = [1_i64, 1, 0, 0, 0, 0, 0, 0];
        let mut out = [0_i64; 8];
        moufang_left(&Signature::OCTONION, &x, &y, &z, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_moufang_right() -> Result<(), Error> {
        use ricemath_algebras::{Signature, division::moufang_right};
        let x = [0_i64, 1, 0, 0, 0, 0, 0, 0];
        let y = [0_i64, 0, 1, 0, 0, 0, 0, 0];
        let z = [1_i64, 1, 0, 0, 0, 0, 0, 0];
        let mut out = [0_i64; 8];
        moufang_right(&Signature::OCTONION, &x, &y, &z, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_moufang_middle() -> Result<(), Error> {
        use ricemath_algebras::{Signature, division::moufang_middle};
        let x = [0_i64, 1, 0, 0, 0, 0, 0, 0];
        let y = [0_i64, 0, 1, 0, 0, 0, 0, 0];
        let z = [1_i64, 1, 0, 0, 0, 0, 0, 0];
        let mut out = [0_i64; 8];
        moufang_middle(&Signature::OCTONION, &x, &y, &z, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_is_commutative() -> Result<(), Error> {
        use ricemath_algebras::{Signature, is_commutative};
        println!("quaternion: {}", is_commutative(&Signature::QUATERNION));
        println!("octonion: {}", is_commutative(&Signature::OCTONION));
        Ok(())
    }

    fn ex_is_associative() -> Result<(), Error> {
        use ricemath_algebras::{Signature, is_associative};
        println!("quaternion: {}", is_associative(&Signature::QUATERNION));
        println!("octonion: {}", is_associative(&Signature::OCTONION));
        Ok(())
    }

    fn ex_is_alternative() -> Result<(), Error> {
        use ricemath_algebras::{Signature, is_alternative};
        println!("quaternion: {}", is_alternative(&Signature::QUATERNION));
        println!("octonion: {}", is_alternative(&Signature::OCTONION));
        Ok(())
    }

    fn ex_is_flexible() -> Result<(), Error> {
        use ricemath_algebras::{Signature, is_flexible};
        println!("quaternion: {}", is_flexible(&Signature::QUATERNION));
        println!("octonion: {}", is_flexible(&Signature::OCTONION));
        Ok(())
    }

    fn ex_is_composition() -> Result<(), Error> {
        use ricemath_algebras::{Signature, is_composition};
        println!("quaternion: {}", is_composition(&Signature::QUATERNION));
        println!("octonion: {}", is_composition(&Signature::OCTONION));
        Ok(())
    }

    fn ex_exp() -> Result<(), Error> {
        use ricemath_algebras::{Signature, exp};
        let a = [0.0_f64, 1.5707963267948966, 0.0, 0.0]; // pi/2 along i
        let mut out = [0.0_f64; 4];
        exp(&Signature::QUATERNION, &a, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_ln() -> Result<(), Error> {
        use ricemath_algebras::{Signature, ln};
        let a = [1.0_f64, 1.0, 0.0, 0.0];
        let mut out = [0.0_f64; 4];
        ln(&Signature::QUATERNION, &a, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_powf() -> Result<(), Error> {
        use ricemath_algebras::{Signature, powf};
        let a = [1.0_f64, 1.0, 0.0, 0.0];
        let mut out = [0.0_f64; 4];
        powf(&Signature::QUATERNION, &a, 2.0, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_sin() -> Result<(), Error> {
        use ricemath_algebras::{Signature, exp_log::sin};
        let a = [0.5_f64, 1.0, 0.0, 0.0];
        let mut out = [0.0_f64; 4];
        sin(&Signature::QUATERNION, &a, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_cos() -> Result<(), Error> {
        use ricemath_algebras::{Signature, exp_log::cos};
        let a = [0.5_f64, 1.0, 0.0, 0.0];
        let mut out = [0.0_f64; 4];
        cos(&Signature::QUATERNION, &a, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_sinh() -> Result<(), Error> {
        use ricemath_algebras::{Signature, exp_log::sinh};
        let a = [0.5_f64, 1.0, 0.0, 0.0];
        let mut out = [0.0_f64; 4];
        sinh(&Signature::QUATERNION, &a, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_cosh() -> Result<(), Error> {
        use ricemath_algebras::{Signature, exp_log::cosh};
        let a = [0.5_f64, 1.0, 0.0, 0.0];
        let mut out = [0.0_f64; 4];
        cosh(&Signature::QUATERNION, &a, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_split_polar() -> Result<(), Error> {
        use ricemath_algebras::split_polar;
        let z = [2.0_f64, 1.0];
        println!("{:?}", split_polar(&z)?);
        Ok(())
    }

    fn ex_split_from_polar() -> Result<(), Error> {
        use ricemath_algebras::split_from_polar;
        println!("{:?}", split_from_polar(1.7320508075688772_f64, 0.5)?);
        Ok(())
    }

    fn ex_to_null_basis() -> Result<(), Error> {
        use ricemath_algebras::to_null_basis;
        let z = [3_i64, 1];
        println!("{:?}", to_null_basis(&z)?);
        Ok(())
    }

    fn ex_from_null_basis() -> Result<(), Error> {
        use ricemath_algebras::from_null_basis;
        let p = [4.0_f64, 2.0];
        println!("{:?}", from_null_basis(&p)?);
        Ok(())
    }

    fn ex_split_sqrt() -> Result<(), Error> {
        use ricemath_algebras::split_complex::split_sqrt;
        let z = [5.0_f64, 3.0];
        println!("{:?}", split_sqrt(&z)?);
        Ok(())
    }

    fn ex_split_sin() -> Result<(), Error> {
        use ricemath_algebras::split_complex::split_sin;
        let z = [0.5_f64, 0.25];
        println!("{:?}", split_sin(&z)?);
        Ok(())
    }

    fn ex_split_cos() -> Result<(), Error> {
        use ricemath_algebras::split_complex::split_cos;
        let z = [0.5_f64, 0.25];
        println!("{:?}", split_cos(&z)?);
        Ok(())
    }

    fn ex_split_quaternion_to_matrix() -> Result<(), Error> {
        use ricemath_algebras::split_quaternion_to_matrix;
        let q = [1_i64, 2, 3, 4];
        println!("{:?}", split_quaternion_to_matrix(&q)?);
        Ok(())
    }

    fn ex_split_quaternion_from_matrix() -> Result<(), Error> {
        use ricemath_algebras::split_quaternion_from_matrix;
        let m = [5.0_f64, 5.0, 1.0, -3.0];
        println!("{:?}", split_quaternion_from_matrix(&m)?);
        Ok(())
    }

    fn ex_split_quaternion_kind() -> Result<(), Error> {
        use ricemath_algebras::split_quaternion_kind;
        let q = [1_i64, 2, 3, 4];
        println!("{}", split_quaternion_kind(&q)?);
        Ok(())
    }

    fn ex_dual_sin() -> Result<(), Error> {
        use ricemath_algebras::dual_sin;
        let x = [0.5_f64, 1.0]; // value, slope
        println!("{:?}", dual_sin(&x)?);
        Ok(())
    }

    fn ex_dual_cos() -> Result<(), Error> {
        use ricemath_algebras::dual_cos;
        let x = [0.5_f64, 1.0]; // value, slope
        println!("{:?}", dual_cos(&x)?);
        Ok(())
    }

    fn ex_dual_tan() -> Result<(), Error> {
        use ricemath_algebras::dual_tan;
        let x = [0.5_f64, 1.0]; // value, slope
        println!("{:?}", dual_tan(&x)?);
        Ok(())
    }

    fn ex_dual_sinh() -> Result<(), Error> {
        use ricemath_algebras::dual_sinh;
        let x = [0.5_f64, 1.0]; // value, slope
        println!("{:?}", dual_sinh(&x)?);
        Ok(())
    }

    fn ex_dual_cosh() -> Result<(), Error> {
        use ricemath_algebras::dual_cosh;
        let x = [0.5_f64, 1.0]; // value, slope
        println!("{:?}", dual_cosh(&x)?);
        Ok(())
    }

    fn ex_dual_tanh() -> Result<(), Error> {
        use ricemath_algebras::dual_tanh;
        let x = [0.5_f64, 1.0]; // value, slope
        println!("{:?}", dual_tanh(&x)?);
        Ok(())
    }

    fn ex_dual_atan() -> Result<(), Error> {
        use ricemath_algebras::dual_atan;
        let x = [0.5_f64, 1.0]; // value, slope
        println!("{:?}", dual_atan(&x)?);
        Ok(())
    }

    fn ex_dual_sqrt() -> Result<(), Error> {
        use ricemath_algebras::dual_sqrt;
        let x = [4.0_f64, 1.0]; // value, slope
        println!("{:?}", dual_sqrt(&x)?);
        Ok(())
    }

    fn ex_dual_powf() -> Result<(), Error> {
        use ricemath_algebras::dual_powf;
        let x = [2.0_f64, 1.0]; // value, slope
        println!("{:?}", dual_powf(&x, 3.0)?);
        Ok(())
    }

    fn ex_dual_asin() -> Result<(), Error> {
        use ricemath_algebras::dual::dual_asin;
        let x = [0.5_f64, 1.0]; // value, slope
        println!("{:?}", dual_asin(&x)?);
        Ok(())
    }

    fn ex_dual_acos() -> Result<(), Error> {
        use ricemath_algebras::dual::dual_acos;
        let x = [0.5_f64, 1.0]; // value, slope
        println!("{:?}", dual_acos(&x)?);
        Ok(())
    }

    fn ex_dual_asinh() -> Result<(), Error> {
        use ricemath_algebras::dual::dual_asinh;
        let x = [0.5_f64, 1.0]; // value, slope
        println!("{:?}", dual_asinh(&x)?);
        Ok(())
    }

    fn ex_dual_acosh() -> Result<(), Error> {
        use ricemath_algebras::dual::dual_acosh;
        let x = [2.0_f64, 1.0]; // value, slope
        println!("{:?}", dual_acosh(&x)?);
        Ok(())
    }

    fn ex_dual_atanh() -> Result<(), Error> {
        use ricemath_algebras::dual::dual_atanh;
        let x = [0.5_f64, 1.0]; // value, slope
        println!("{:?}", dual_atanh(&x)?);
        Ok(())
    }

    fn ex_dual_exp_m1() -> Result<(), Error> {
        use ricemath_algebras::dual::dual_exp_m1;
        let x = [0.5_f64, 1.0]; // value, slope
        println!("{:?}", dual_exp_m1(&x)?);
        Ok(())
    }

    fn ex_dual_ln_1p() -> Result<(), Error> {
        use ricemath_algebras::dual::dual_ln_1p;
        let x = [0.5_f64, 1.0]; // value, slope
        println!("{:?}", dual_ln_1p(&x)?);
        Ok(())
    }

    fn ex_left_mul_matrix() -> Result<(), Error> {
        use ricemath_algebras::{Signature, left_mul_matrix};
        let i = [0_i64, 1, 0, 0];
        let mut out = [0_i64; 16];
        left_mul_matrix(&Signature::QUATERNION, &i, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_right_mul_matrix() -> Result<(), Error> {
        use ricemath_algebras::{Signature, right_mul_matrix};
        let i = [0_i64, 1, 0, 0];
        let mut out = [0_i64; 16];
        right_mul_matrix(&Signature::QUATERNION, &i, &mut out)?;
        println!("{out:?}");
        Ok(())
    }

    fn ex_cross7() -> Result<(), Error> {
        use ricemath_algebras::cross7;
        let u = [1_i64, 0, 0, 0, 0, 0, 0];
        let v = [0_i64, 1, 0, 0, 0, 0, 0];
        println!("{:?}", cross7(&u, &v)?);
        Ok(())
    }

    fn ex_two_term_zero_divisors() -> Result<(), Error> {
        use ricemath_algebras::{Signature, matrix::two_term_zero_divisors};
        let mut pairs = [[0_i8; 6]; 4];
        let count = two_term_zero_divisors(&Signature::SPLIT_COMPLEX, &mut pairs);
        println!("count = {count}");
        println!("first pair = {:?}", pairs[0]);
        Ok(())
    }

    fn ex_is_zero_divisor_pair() -> Result<(), Error> {
        use ricemath_algebras::{Signature, matrix::is_zero_divisor_pair};
        let a = [1_i64, 1];
        let b = [1_i64, -1];
        println!(
            "{}",
            is_zero_divisor_pair(&Signature::SPLIT_COMPLEX, &a, &b)?
        );
        Ok(())
    }

    type Example = (&'static str, fn() -> Result<(), Error>);
    pub(crate) const EXAMPLES: [Example; 57] = [
        ("quick_start_1", quick_start_1::run),
        ("quick_start_2", quick_start_2::run),
        ("basis_product", ex_basis_product),
        ("mul", ex_mul),
        ("conj", ex_conj),
        ("norm", ex_norm),
        ("inverse", ex_inverse),
        ("div_right", ex_div_right),
        ("div_left", ex_div_left),
        ("commutator", ex_commutator),
        ("associator", ex_associator),
        ("moufang_left", ex_moufang_left),
        ("moufang_right", ex_moufang_right),
        ("moufang_middle", ex_moufang_middle),
        ("is_commutative", ex_is_commutative),
        ("is_associative", ex_is_associative),
        ("is_alternative", ex_is_alternative),
        ("is_flexible", ex_is_flexible),
        ("is_composition", ex_is_composition),
        ("exp", ex_exp),
        ("ln", ex_ln),
        ("powf", ex_powf),
        ("sin", ex_sin),
        ("cos", ex_cos),
        ("sinh", ex_sinh),
        ("cosh", ex_cosh),
        ("split_polar", ex_split_polar),
        ("split_from_polar", ex_split_from_polar),
        ("to_null_basis", ex_to_null_basis),
        ("from_null_basis", ex_from_null_basis),
        ("split_sqrt", ex_split_sqrt),
        ("split_sin", ex_split_sin),
        ("split_cos", ex_split_cos),
        ("split_quaternion_to_matrix", ex_split_quaternion_to_matrix),
        (
            "split_quaternion_from_matrix",
            ex_split_quaternion_from_matrix,
        ),
        ("split_quaternion_kind", ex_split_quaternion_kind),
        ("dual_sin", ex_dual_sin),
        ("dual_cos", ex_dual_cos),
        ("dual_tan", ex_dual_tan),
        ("dual_sinh", ex_dual_sinh),
        ("dual_cosh", ex_dual_cosh),
        ("dual_tanh", ex_dual_tanh),
        ("dual_atan", ex_dual_atan),
        ("dual_sqrt", ex_dual_sqrt),
        ("dual_powf", ex_dual_powf),
        ("dual_asin", ex_dual_asin),
        ("dual_acos", ex_dual_acos),
        ("dual_asinh", ex_dual_asinh),
        ("dual_acosh", ex_dual_acosh),
        ("dual_atanh", ex_dual_atanh),
        ("dual_exp_m1", ex_dual_exp_m1),
        ("dual_ln_1p", ex_dual_ln_1p),
        ("left_mul_matrix", ex_left_mul_matrix),
        ("right_mul_matrix", ex_right_mul_matrix),
        ("cross7", ex_cross7),
        ("two_term_zero_divisors", ex_two_term_zero_divisors),
        ("is_zero_divisor_pair", ex_is_zero_divisor_pair),
    ];

    #[test]
    fn every_readme_example_prints_the_block_after_it() -> Result<(), Box<dyn core::error::Error>> {
        // Given each README Rust block, when its copy runs, then it prints the text block after it.
        let mut rest = include_str!("../README.md");
        let mut count = 0;
        while let Some((_, tail)) = rest.split_once("```rust\n") {
            let (_, after) = tail.split_once("```text\n").ok_or("no output block")?;
            let (expected, next) = after.split_once("```").ok_or("unclosed output block")?;
            let (name, run) = EXAMPLES.get(count).ok_or("more blocks than examples")?;
            OUTPUT.with(|text| text.borrow_mut().clear());
            run()?;
            let printed = OUTPUT.with(|text| text.borrow().clone());
            let lines = |text: &str| {
                text.lines()
                    .map(|line| line.trim().to_owned())
                    .filter(|line| !line.is_empty())
                    .collect::<Vec<_>>()
            };
            assert_eq!(lines(&printed), lines(expected), "{name}");
            count += 1;
            rest = next;
        }
        assert_eq!(count, EXAMPLES.len());
        Ok(())
    }
}
