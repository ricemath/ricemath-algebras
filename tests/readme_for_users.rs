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
    assert_eq!(lines.next(), Some(""));
    let languages = lines.next().unwrap_or("");
    assert!(languages.starts_with("**Languages:**"));
    assert_eq!(lines.next(), Some(""));
    let heading = README.find("\n## Install").expect("## Install");
    let description = README[..heading]
        .lines()
        .skip(4)
        .find(|line| !line.is_empty());
    assert!(description.is_some_and(|text| !text.starts_with('#') && text.contains("arithmetic")));
}

#[test]
fn readme_sections_come_in_user_order() {
    // Given the README, when finding the main headings, then they follow the user order.
    let languages = README.find("**Languages:**").expect("Languages line");
    let mut previous = heading_position("## Install").expect("## Install");
    assert!(languages < previous, "Languages line comes before Install");
    for heading in [
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading_position(heading).unwrap_or_else(|| panic!("missing {heading}"));
        assert!(previous < at, "{heading} is out of order");
        previous = at;
    }
    let command = README
        .find("cargo add ricemath-algebras")
        .expect("cargo add line");
    assert!(heading_position("## Install").is_some_and(|install| install < command));
    assert!(heading_position("## Other languages").is_none());
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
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
fn readme_has_release_notes_and_footer() {
    // Given the README, when searching it, then dated release notes and the footer are present.
    for text in [
        "### 0.1.1 (2026-12-08)",
        "### 0.1.0 (2026-12-07)",
        "https://justanyone.com",
        "Copyright (c) 2026 Kevin J. Rice",
        "LICENSE-MIT",
        "LICENSE-APACHE",
    ] {
        assert!(README.contains(text), "README lacks {text:?}");
    }
    assert!(!README.contains("not yet published"));
}

#[test]
fn readme_gives_each_function_a_full_section() {
    // Given the README, when reading each function section, then every part of the form is there.
    let sections: Vec<_> = README.split("\n### `").skip(1).collect();
    assert_eq!(sections.len(), 55);
    for section in sections {
        let name = section.split('`').next().unwrap_or("");
        for part in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(section.contains(part), "{name} lacks {part}");
        }
    }
}
