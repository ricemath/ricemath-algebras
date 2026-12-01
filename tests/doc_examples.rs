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
                assert_eq!(readme.matches(&format!("| `{name}` | ")).count(), 1);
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
        let lines: Vec<_> = body.lines().map(str::trim).collect();
        let empty: [&str; 0] = [];
        assert_ne!(lines, empty);
        assert!(source.windows(lines.len()).any(|window| window == lines));
        count += 1;
    }
    assert_eq!(count, 1);
}

#[test]
fn guide_pages_have_sections_and_runnable_blocks() {
    // Given the five guide pages, when inspected, then sections and runnable copies exist.
    let pages = [
        include_str!("../docs/guide/cayley-dickson-products-and-norms.md"),
        include_str!("../docs/guide/check-algebra-properties.md"),
        include_str!("../docs/guide/algebra-inverses-and-quotients.md"),
        include_str!("../docs/guide/algebra-exponentials-logarithms-and-powers.md"),
        include_str!("../docs/guide/split-complex-polar-and-null-coordinates.md"),
    ];
    let source: Vec<_> = include_str!("doc_examples.rs")
        .lines()
        .map(str::trim)
        .collect();
    for page in pages {
        for section in [
            "## Inputs",
            "## Errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(section), "missing {section}");
        }
        assert!(page.lines().count() <= 70);
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert_eq!(blocks.len(), 1);
        for tail in blocks {
            let (body, _) = tail.split_once("```").expect("closed Rust block");
            let lines: Vec<_> = body.lines().map(str::trim).collect();
            let empty: [&str; 0] = [];
            assert_ne!(lines, empty);
            assert!(source.windows(lines.len()).any(|window| window == lines));
        }
    }
}

#[test]
fn cayley_dickson_products_and_norms_block_1() -> Result<(), ricemath_algebras::Error> {
    use ricemath_algebras::{Error, Signature, basis_product, conj, mul, norm};
    let sig = Signature::QUATERNION;
    let i = [0_i64, 1, 0, 0]; // Dimensionless basis coefficients.
    let j = [0_i64, 0, 1, 0];
    let mut product = [0_i64; 4];
    mul(&sig, &i, &j, &mut product)?;
    let mut conjugate = [0_i64; 4];
    conj(&sig, &product, &mut conjugate)?;
    assert_eq!(basis_product(&sig, 1, 2)?, (1, 3));
    assert_eq!(product, [0, 0, 0, 1]);
    println!(
        "i j = {product:?}; conjugate = {conjugate:?}; N = {}",
        norm(&sig, &product)?
    );
    assert_eq!(norm(&Signature::SPLIT_COMPLEX, &[1_i64, 1])?, 0);
    assert!(matches!(
        norm(&Signature::REAL, &[i64::MAX]),
        Err(Error::NoValue { .. })
    ));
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
    assert!(!is_composition(&Signature::SEDENION));
    Ok(())
}

#[test]
fn algebra_inverses_and_quotients_block_1() -> Result<(), ricemath_algebras::Error> {
    use ricemath_algebras::{Error, Signature, div_left, div_right, inverse};
    let sig = Signature::QUATERNION;
    let i = [0.0_f64, 1.0, 0.0, 0.0]; // Dimensionless coefficients.
    let j = [0.0_f64, 0.0, 1.0, 0.0];
    let mut inv = [0.0_f64; 4];
    let mut right = [0.0_f64; 4];
    let mut left = [0.0_f64; 4];
    inverse(&sig, &j, &mut inv)?;
    div_right(&sig, &i, &j, &mut right)?;
    div_left(&sig, &i, &j, &mut left)?;
    println!("inverse(j) = {inv:?}; i inverse(j) = {right:?}; inverse(j) i = {left:?}");
    assert!((right[3] + 1.0).abs() <= f64::EPSILON);
    assert!((left[3] - 1.0).abs() <= f64::EPSILON);
    let mut out = [0.0_f64; 2];
    assert!(matches!(
        inverse(&Signature::SPLIT_COMPLEX, &[1.0, 1.0], &mut out),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}

#[test]
fn algebra_exponentials_logarithms_and_powers_block_1() -> Result<(), ricemath_algebras::Error> {
    use ricemath_algebras::{Error, Signature, exp, ln, powf};
    let sig = Signature::DUAL;
    let a = [1.0_f64, 1.0]; // Dimensionless: 1 + epsilon, epsilon squared is zero.
    let mut logarithm = [0.0_f64; 2];
    let mut recovered = [0.0_f64; 2];
    let mut square = [0.0_f64; 2];
    ln(&sig, &a, &mut logarithm)?;
    exp(&sig, &logarithm, &mut recovered)?;
    powf(&sig, &a, 2.0, &mut square)?;
    println!("ln(a) = {logarithm:?}; exp(ln(a)) = {recovered:?}; a^2 = {square:?}");
    assert!((recovered[0] - a[0]).abs() <= f64::EPSILON);
    assert!((square[1] - 2.0).abs() <= f64::EPSILON);
    assert!(matches!(
        ln(&sig, &[0.0, 1.0], &mut logarithm),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}

#[test]
fn split_complex_polar_and_null_coordinates_block_1() -> Result<(), ricemath_algebras::Error> {
    use ricemath_algebras::{Error, from_null_basis, split_from_polar, split_polar, to_null_basis};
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
    assert_eq!(to_null_basis(&[1_i64, 1])?, [2, 0]);
    assert!(matches!(
        split_polar(&[1.0_f64, 1.0]),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}
