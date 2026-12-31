//! Runs the Rust blocks of docs/pages/examples.md and compares each printed result with its Result block.
#[cfg(test)]
mod common;

thread_local! {
    static PRINTED: core::cell::RefCell<String> = const { core::cell::RefCell::new(String::new()) };
}

// In this file `println!` collects the text in `PRINTED`, so a test can compare it with the page.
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

fn example_1() -> String {
    example! {
        use ricemath_algebras::{Signature, mul};
        let mut out = [0.0_f64; 2];
        mul(&Signature::COMPLEX, &[3.0, 4.0], &[1.0, 2.0], &mut out)?;
        println!("{out:?}");
        Ok(())
    }
}

fn example_2() -> String {
    example! {
        use ricemath_algebras::dual_powf;
        let squared = dual_powf(&[2.0, 1.0], 2.0)?;
        println!("{squared:?}");
        Ok(())
    }
}

fn example_3() -> String {
    example! {
        use ricemath_algebras::{Signature, inverse};
        let mut out = [0.0_f64; 2];
        inverse(&Signature::COMPLEX, &[3.0, 4.0], &mut out)?;
        println!("{out:?}");
        Ok(())
    }
}

/// The printed text of each example of the page, in page order.
fn page_outputs() -> Vec<String> {
    vec![example_1(), example_2(), example_3()]
}

/// Each Rust block of the page with the text of the Result block after it.
fn page_examples(page: &str) -> Vec<(String, String, String)> {
    let mut found = Vec::new();
    for tail in page.split("```rust\n").skip(1) {
        let (body, rest) = tail.split_once("```").expect("unclosed Rust block");
        let (_, after) = rest
            .split_once("Result:\n\n```text\n")
            .expect("Rust block without a Result block");
        let (printed, _) = after.split_once("```").expect("unclosed Result block");
        let (_, python) = rest.split_once("```python\n").expect("no Python block");
        let (python, _) = python.split_once("```").expect("unclosed Python block");
        found.push((body.to_string(), python.to_string(), printed.to_string()));
    }
    found
}

#[test]
fn examples_page_has_three_complete_examples() {
    // Given the examples page, when reading it, then it has 3 to 6 examples, each with a Python block.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/pages/examples.md");
    if !path.is_file() {
        println!("docs/pages/examples.md is not in this copy; the check is skipped.");
        return;
    }
    let page = std::fs::read_to_string(path).expect("read the examples page");
    assert!(page.starts_with("# Worked examples\n"));
    let examples = page_examples(&page);
    assert!((3..=6).contains(&examples.len()));
    assert_eq!(examples.len(), page_outputs().len());
    for (_, python, _) in &examples {
        assert!(python.contains("pyrmathalgebras"));
    }
}

#[test]
fn examples_page_rust_blocks_are_run_by_this_file() {
    // Given each Rust block of the page, when checking this file, then the same lines are in a test.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/pages/examples.md");
    if !path.is_file() {
        println!("docs/pages/examples.md is not in this copy; the check is skipped.");
        return;
    }
    let page = std::fs::read_to_string(path).expect("read the examples page");
    let source: Vec<_> = include_str!("examples_page.rs")
        .lines()
        .map(str::trim)
        .collect();
    for (body, _, _) in page_examples(&page) {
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
fn examples_page_results_match_the_printed_output() {
    // Given each example of the page, when it runs, then its printed text is the Result block.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("docs/pages/examples.md");
    if !path.is_file() {
        println!("docs/pages/examples.md is not in this copy; the check is skipped.");
        return;
    }
    let page = std::fs::read_to_string(path).expect("read the examples page");
    let outputs = page_outputs();
    for (k, ((body, _, printed), output)) in page_examples(&page).iter().zip(&outputs).enumerate() {
        assert_eq!(
            printed.trim_end(),
            output.trim_end(),
            "example {} gives another result:\n{body}",
            k + 1
        );
    }
}
