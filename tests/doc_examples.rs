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
