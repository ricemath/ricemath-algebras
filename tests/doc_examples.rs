//! Runnable README examples and coverage of the crate-root function index.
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
