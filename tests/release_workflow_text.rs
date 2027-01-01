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

#[test]
fn csharp_and_java_pages_put_install_commands_before_source_steps() {
    let csharp = read("csharp/README.md");
    let csharp_install = csharp
        .find("dotnet add package RiceMath.Algebras --version 0.1.2")
        .expect("C# install command");
    let csharp_fallback = csharp
        .find("If the registry does not have this version")
        .expect("C# source fallback");
    assert!(csharp_install < csharp_fallback);
    for step in [
        "cargo build --release -p ricemath-algebras-capi",
        "dotnet build csharp/src/RiceMath.Algebras.csproj",
        "RICEMATH_ALGEBRAS_LIB",
    ] {
        assert!(
            csharp[csharp_fallback..].contains(step),
            "C# missing {step}"
        );
    }

    let java = read("java/README.md");
    let java_install = java
        .find("<artifactId>ricemath-algebras</artifactId>")
        .expect("Maven install command");
    let java_fallback = java
        .find("If the registry does not have this version")
        .expect("Java source fallback");
    assert!(java_install < java_fallback);
    for step in [
        "implementation(\"com.ricemath:ricemath-algebras:0.1.2\")",
        "cargo build --release -p ricemath-algebras-capi",
        "javac --release 22",
        "jar --create",
        "ricemath.algebras.lib",
    ] {
        assert!(java[java_install..].contains(step), "Java missing {step}");
    }
    assert!(Path::new("csharp/src/RiceMath.Algebras.csproj").exists());
    assert!(
        read("csharp/src/RiceMath.Algebras.csproj").contains("<Authors>Kevin J. Rice</Authors>")
    );
}

#[test]
fn ada_page_does_not_say_alr_with_works_without_use() {
    let text = read("docs/ada.md");
    assert!(text.contains("--use=<path of the copy>/ada"));

    assert!(read("ada/alire.toml").contains("name = \"ricemath_algebras\""));
    assert!(!text.contains("use `alr with ricemath_algebras` in your application"));
}

#[test]
fn nuget_workflow_publishes_nothing_and_holds_no_key() {
    let wf = read(".github/workflows/nuget.yml");
    assert!(!wf.contains("NUGET_API_KEY"), "no key may be named");
    assert!(!wf.contains("secrets."), "no secret may be referenced");
    assert!(!wf.contains("nuget push"), "no push may run");
    assert!(!wf.contains("\n  publish:"), "no publish job may exist");
}

#[test]
fn nuget_workflow_starts_on_tags_and_nuget_branches() {
    let wf = read(".github/workflows/nuget.yml");
    assert!(wf.contains("tags: ['v*']"));
    assert!(wf.contains("branches: ['nuget/**']"));
}

#[test]
fn nuget_workflow_uploads_the_tested_package_from_the_ubuntu_leg() {
    let wf = read(".github/workflows/nuget.yml");
    let package = wf.find("\n  package:").expect("package job");
    let part = &wf[package..];
    assert!(part.contains("name: nuget-package"));
    assert!(part.contains("path: target/csharp/pkg/*.nupkg"));
    assert!(part.contains("if: matrix.os == 'ubuntu-24.04'"));
    assert!(part.find("csharp/pack.sh") < part.find("name: nuget-package"));
}
