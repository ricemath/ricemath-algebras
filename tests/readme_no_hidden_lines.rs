//! Checks that no Rust example of README.md has a line that only rustdoc hides.

const README: &str = include_str!("../README.md");

/// Returns "line N: text" for each line of a `rust` block that rustdoc would hide.
fn hidden_lines(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut in_rust = false;
    for (index, line) in text.lines().enumerate() {
        let number = index + 1;
        if let Some(info) = line.strip_prefix("```") {
            if in_rust {
                in_rust = false;
            } else {
                in_rust = info.trim() == "rust";
            }
            continue;
        }
        if in_rust && (line.starts_with("# ") || line == "#") {
            found.push(format!("line {number}: {line}"));
        }
    }
    found
}

#[test]
fn readme_rust_examples_show_no_hidden_line() {
    // Given README.md, when scanning its rust blocks, then no line starts with "# " or is "#".
    let found = hidden_lines(README);
    assert!(
        found.is_empty(),
        "hidden lines in README.md rust blocks: {found:?}"
    );
}

#[test]
fn hidden_line_scan_finds_a_rust_block_line() {
    // Given a rust block with a "# " line, when scanning, then the line number is reported.
    let sample = "text\n```rust\nlet x = 1;\n# Ok::<(), ()>(())\n```\n# not rust\n";
    assert_eq!(
        hidden_lines(sample),
        vec!["line 4: # Ok::<(), ()>(())".to_string()]
    );
}

#[test]
fn hidden_line_scan_ignores_other_blocks() {
    // Given a non-rust block with a "# " line, when scanning, then nothing is reported.
    let sample = "```sh\n# a comment\n```\n```rust\nlet x = 1;\n#\n```\n";
    assert_eq!(hidden_lines(sample), vec!["line 6: #".to_string()]);
}
