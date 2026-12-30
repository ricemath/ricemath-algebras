//! Checks that README.md, the crates.io page, is written for users of the crate.

#[cfg(test)]
mod common;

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
fn readme_starts_with_crate_name_languages_and_description() {
    // Given the README, when reading the start, then the name, the Languages line and a description come before Install.
    let mut lines = README.lines();
    assert_eq!(lines.next(), Some("# ricemath-algebras"));
    assert_eq!(lines.next(), Some(""));
    assert!(lines.next().unwrap_or("").starts_with("**Languages:**"));
    let install = heading_position("## Install").expect("## Install");
    let description = README
        .find("This library does arithmetic")
        .expect("description");
    assert!(description < install);
}

#[test]
fn readme_sections_come_in_user_order() {
    // Given the README, when finding the main headings, then they follow in the order of the page.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut previous = 0;
    for heading in order {
        let at = heading_position(heading).unwrap_or_else(|| panic!("missing {heading}"));
        assert!(at > previous, "{heading} is out of order");
        previous = at;
    }
    let command = README
        .find("cargo add ricemath-algebras")
        .expect("cargo add line");
    assert!(heading_position("## Install").expect("install") < command);
    assert!(heading_position("## Other languages").is_none());
    assert!(README.ends_with("<!-- user-page -->\n"));
}

#[test]
fn readme_has_a_full_section_for_each_function() {
    // Given the README, when reading each function section, then it has the seven parts in order.
    let starts: Vec<usize> = README.match_indices("\n### `").map(|(at, _)| at).collect();
    assert_eq!(starts.len(), 65);
    for (k, &start) in starts.iter().enumerate() {
        let end = starts.get(k + 1).copied().unwrap_or(README.len());
        let section = &README[start..end];
        let mut at = 0;
        for label in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            let found = section[at..]
                .find(label)
                .unwrap_or_else(|| panic!("{label} missing or out of order in {}", &section[..40]));
            at += found;
        }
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
fn readme_sources_link_to_recorded_read_status() {
    // Given the Sources link, when its target is read, then citations state read status and locators.
    let shown = std::process::Command::new("python3")
        .args(["-I", "tools/parts.py", "--show", "PROVENANCE.md"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(shown.status.success(), "tools/parts.py --show failed");
    let provenance = String::from_utf8(shown.stdout).unwrap();
    assert!(
        README.contains("https://github.com/ricemath/ricemath-algebras/blob/main/PROVENANCE.md")
    );
    assert!(provenance.contains("| Source | Locator | Read |"));
    assert!(
        provenance
            .contains("| Schafer, An Introduction to Nonassociative Algebras | missing | none |")
    );
    assert!(provenance.contains("| Baez, The Octonions | Sections 1.1, 2.1 and 2.2 | listing |"));
}
