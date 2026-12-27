//! Checks the C archive workflow and rejects unsafe release edits without network access.
#![cfg(test)]

use std::path::Path;

const RELEASE_IF: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

fn workflow() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/c-release.yml");
    std::fs::read_to_string(path).unwrap_or_default()
}

fn valid_workflow(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let Some((release_config, release_steps)) = release.split_once("    steps:\n") else {
        return false;
    };
    let conditions: Vec<_> = release_config
        .lines()
        .filter(|line| line.trim_start().starts_with("if:"))
        .collect();
    let pins: Vec<_> = text
        .lines()
        .filter_map(|line| line.trim().trim_start_matches("- ").strip_prefix("uses: "))
        .collect();
    conditions == [RELEASE_IF]
        && release_config.contains("    needs: build\n")
        && release_config.contains("      contents: write\n")
        && !build.contains("gh release")
        && !build.contains("contents: write")
        && text.contains("\npermissions:\n  contents: read\n")
        && text.contains("\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:\n")
        && TARGETS.iter().all(|target| build.contains(target))
        && build.contains("fail-fast: false")
        && build.contains("cargo build --offline --locked --release --target")
        && text.contains("LIB_HEADER: ricemath_algebras.h")
        && build.contains("for header in capi/include/*.h; do")
        && build.contains("cp \"$header\" \"$package/include/\"")
        && ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]
            .iter()
            .all(|name| build.contains(name))
        && release_steps.contains("sha256sum *.tar.gz *.zip > SHA256SUMS.txt")
        && release_steps.contains("sha256sum -c SHA256SUMS.txt")
        && release_steps.contains("gh release upload")
        && release_steps.contains("GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}")
        && pins.len() == 7
        && pins.iter().all(|action| {
            action.split_once('@').is_some_and(|(_, rest)| {
                rest.split_whitespace().next().is_some_and(|sha| {
                    sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
            })
        })
}

#[test]
fn tag_archives_have_pins_checksums_and_a_push_only_release() {
    // Given the workflow, when checked, then every archive and release guard is present.
    assert!(valid_workflow(&workflow()));
}

#[test]
fn rejects_manual_release_and_removed_action_pins() {
    // Given unsafe edits, when checked, then manual publishing and unpinned actions fail.
    let text = workflow();
    assert!(valid_workflow(&text));
    for condition in [
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        assert!(!valid_workflow(&text.replace(RELEASE_IF, condition)));
    }
    for pin in [
        "3d3c42e5aac5ba805825da76410c181273ba90b1",
        "cf430e030ddbb5b0abf93d22962f4752f3646cd9",
        "9000827ccba6bdab643e8b6fd33ac0654aef8333",
    ] {
        assert!(!valid_workflow(&text.replace(pin, "v1")));
    }
}

#[test]
fn documents_prebuilt_archives_and_checksum_verification() {
    // Given the C guide, when read, then users can find and verify each platform archive.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md");
    let page = std::fs::read_to_string(path).unwrap_or_default();
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-algebras/releases",
        "ricemath-algebras-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(page.contains(required), "missing {required}");
    }
    for target in TARGETS {
        assert!(page.contains(target), "missing {target}");
    }
}

#[test]
fn matrix_has_ten_entries_with_fma_off_levels_and_count() {
    // Given the workflow, when the matrix is read, then it has 10 entries, the level flags and the count.
    let text = workflow();
    let build = text
        .split_once("\n  release:\n")
        .map_or("", |parts| parts.0);
    let matrix = build
        .split_once("        include:\n")
        .map_or("", |parts| parts.1);
    let matrix = matrix
        .split_once("    runs-on:")
        .map_or("", |parts| parts.0);
    assert_eq!(matrix.matches("          - target: ").count(), 10);
    assert_eq!(matrix.matches("level: baseline").count(), 6);
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert_eq!(matrix.matches(&format!("level: {level}")).count(), 2);
    }
    assert!(matrix.contains("os: windows-11-arm"));
    assert!(build.contains("RUSTFLAGS=-C target-cpu=${LEVEL} -C target-feature=-fma"));
    assert!(!build.contains("target-cpu=native"));
    assert!(build.contains("-arch=$arch -host_arch=$arch"));
    assert!(build.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(build.contains("built and not run"));
    assert!(build.contains("RICEMATH_ALGEBRAS_LIB"));
    assert!(text.contains("-eq 10"));
    assert!(!text.contains("-eq 5"));
}

#[test]
fn archive_table_lists_normal_archive_first() {
    // Given the C guide, when read, then the table starts with the normal archive and lists the levels.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md");
    let page = std::fs::read_to_string(path).unwrap_or_default();
    let table = page
        .split_once("## Prebuilt archives")
        .map_or("", |parts| parts.1);
    let rows: Vec<_> = table
        .lines()
        .filter(|line| line.starts_with("| `ricemath"))
        .collect();
    assert_eq!(rows.len(), 10);
    assert!(rows[0].contains("normal, recommended"));
    for needle in [
        "aarch64-pc-windows-msvc",
        "x86-64-v3",
        "x86-64-v4",
        "/lib64/ld-linux-x86-64.so.2 --help",
    ] {
        assert!(table.contains(needle), "missing {needle}");
    }
}
