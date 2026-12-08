//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

fn heading_position(heading: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == heading {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

#[test]
fn readme_starts_with_crate_name_and_description() {
    // Given the README, when reading the start, then the crate name and a description come first.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-algebras"));
    assert_eq!(lines.next(), Some(""));
    let description = lines.next().unwrap_or("");
    assert!(!description.is_empty() && !description.starts_with('#'));
    assert!(description.contains("calculates"));
}

#[test]
fn readme_sections_come_in_user_order() {
    // Given the README, when finding the main headings, then Install, Example and Citations follow in order.
    let install = heading_position("## Install").expect("## Install");
    let example = heading_position("## Example").expect("## Example");
    let citations = heading_position("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    let command = README
        .find("cargo add ricemath-algebras")
        .expect("cargo add line");
    assert!(install < command && command < example);
    if let Some(languages) = heading_position("## Other languages") {
        assert!(example < languages && languages < citations);
    }
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when searching it, then no text about repository work or publish state is present.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README contains {text:?}");
    }
}

#[test]
fn readme_lists_each_language_with_status_and_document() {
    // Given the README, when reading Other languages, then each language has a header, a status and a link.
    let start = heading_position("## Other languages").expect("## Other languages");
    let section = &README[start..];
    let section = section[3..]
        .find("\n## ")
        .map_or(section, |end| &section[..end + 3]);
    let mut previous = 0;
    for (header, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let at = section
            .find(&format!("\n{header}\n"))
            .unwrap_or_else(|| panic!("missing {header}"));
        assert!(at >= previous, "{header} is out of order");
        previous = at;
        let body = &section[at + header.len() + 2..];
        let body = body.find("\n###").map_or(body, |end| &body[..end]);
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "{header} has no status"
        );
        assert!(
            body.contains(&format!("[{document}]({document})")),
            "{header} has no link"
        );
    }
}
