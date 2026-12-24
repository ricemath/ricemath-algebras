//! Checks the release workflow text and the install sentences of the user pages.

use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(rel)).expect("file must be readable")
}

#[test]
fn release_workflow_uses_trusted_publishing_without_secrets() {
    let wf = read(".github/workflows/release.yml");
    assert!(
        !wf.contains("secrets."),
        "no stored secret may be referenced"
    );
    assert!(wf.contains("id-token: write"));
    assert!(wf.contains("environment: crates-io"));
    assert!(wf.contains("tags: [\"v*\"]"));
}

#[test]
fn release_check_job_does_not_run_the_gate() {
    let wf = read(".github/workflows/release.yml");
    let check_end = wf.find("publish-crate:").expect("publish-crate job");
    let check_part = &wf[..check_end];
    assert!(!check_part.contains("tools/gate.sh"));
}

#[test]
fn user_pages_do_not_say_published_packages_are_unreleased() {
    let pages = [
        "README.md",
        "docs/go.md",
        "go/README.md",
        "docs/perl.md",
        "perl/README.md",
    ];
    let banned = [
        "does not work yet",
        "not released as of",
        "no release today",
        "It is not on CPAN",
    ];
    for page in pages {
        let text = read(page);
        for phrase in banned {
            assert!(!text.contains(phrase), "{page} contains {phrase:?}");
        }
    }
}

#[test]
fn go_install_command_comes_before_the_checkout_build() {
    for page in ["README.md", "docs/go.md", "go/README.md"] {
        let text = read(page);
        let install = text
            .find("go get ricemath.com/algebras@v0.1.2")
            .unwrap_or_else(|| panic!("{page} lacks the install command"));
        let build = text
            .find("Build from a checkout")
            .or_else(|| text.find("build from a checkout"));
        if let Some(build) = build {
            assert!(install < build, "{page}: install must come first");
        }
    }
}

#[test]
fn perl_page_names_the_cpan_install_command() {
    let text = read("docs/perl.md");
    assert!(text.contains("cpanm Math::RiceMath::Algebras"));
    assert!(text.contains("The module is on CPAN"));
}
