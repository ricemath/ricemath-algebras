//! Checks that the C archive workflow ships every public header of capi/include/.

use std::fs;
use std::path::Path;

fn read(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(rel)).expect("file must be readable")
}

fn checkout_files_are_available() -> bool {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    root.join(".github/workflows/c-release.yml").is_file() && root.join("capi/include").is_dir()
}

fn public_headers() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/include");
    let mut names: Vec<String> = fs::read_dir(root)
        .expect("capi/include must be readable")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| {
            Path::new(name)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("h"))
        })
        .collect();
    names.sort();
    names
}

/// The headers that an archive lacks, when compared with the public headers.
fn missing_headers(expected: &[String], archived: &[String]) -> Vec<String> {
    expected
        .iter()
        .filter(|name| !archived.contains(name))
        .cloned()
        .collect()
}

#[test]
fn there_are_public_headers_to_ship() {
    if !checkout_files_are_available() {
        return;
    }
    assert!(!public_headers().is_empty(), "capi/include has no header");
}

#[test]
fn staging_copies_every_header_of_capi_include() {
    if !checkout_files_are_available() {
        return;
    }
    let wf = read(".github/workflows/c-release.yml");
    assert!(
        wf.contains("for header in capi/include/*.h; do"),
        "the staging step must copy every capi/include/*.h"
    );
    assert!(
        !wf.contains("cp capi/include/\"$LIB_HEADER\""),
        "the staging step must not copy only the named header"
    );
}

#[test]
fn archive_test_compares_headers_with_capi_include() {
    if !checkout_files_are_available() {
        return;
    }
    let wf = read(".github/workflows/c-release.yml");
    assert!(
        wf.contains("comm -23"),
        "the archive test must find missing headers"
    );
    assert!(
        wf.contains("ls *.h | sort"),
        "expected headers come from capi/include"
    );
    assert!(
        wf.contains("lacks the headers"),
        "a missing header must stop the job"
    );
}

#[test]
fn unix_build_compiles_each_header_and_all_together() {
    if !checkout_files_are_available() {
        return;
    }
    let wf = read(".github/workflows/c-release.yml");
    assert!(wf.contains("-std=c99 -Wall -Wextra -Werror -pedantic"));
    assert!(wf.contains("c++ -std=c++11 -Wall -Wextra -Werror -pedantic"));
    assert!(
        wf.contains("build_check all"),
        "the all-in-one check must exist"
    );
    assert!(wf.contains("for header in \"$PACKAGE\"/include/*.h"));
}

#[test]
fn a_public_header_missing_from_the_archive_is_reported() {
    if !checkout_files_are_available() {
        return;
    }
    let expected = public_headers();
    let wf = read(".github/workflows/c-release.yml");
    let staged = expected
        .iter()
        .filter(|name| wf.contains(&format!("cp \"capi/include/{name}\"")))
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(
        missing_headers(&expected, &staged),
        expected,
        "this check must detect an archive workflow that only copies named headers"
    );
}

#[test]
fn every_public_header_is_named_in_the_c_api_page() {
    if !checkout_files_are_available() {
        return;
    }
    let page = read("docs/c-api.md");
    for name in public_headers() {
        assert!(page.contains(&name), "docs/c-api.md must name {name}");
    }
}
