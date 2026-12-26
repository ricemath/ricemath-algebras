//! Checks that `release-ci.yml` tests the crate package as a user gets it, in the jobs native, Alpine and emulated.

#![cfg(test)]

use std::path::Path;

fn read(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The text of the job `name`, up to the next job.
fn job(text: &str, name: &str) -> String {
    let head = format!("\n  {name}:\n");
    let start = text.find(&head).unwrap_or_else(|| panic!("job {name}"));
    let rest = &text[start + head.len()..];
    let end = rest
        .lines()
        .scan(0_usize, |pos, line| {
            let at = *pos;
            *pos += line.len() + 1;
            Some((at, line))
        })
        .find(|(_, line)| line.starts_with("  ") && !line.starts_with("   ") && line.ends_with(':'))
        .map_or(rest.len(), |(at, _)| at);
    rest[..end].to_string()
}

fn check_package_step(job_text: &str, name: &str) {
    assert!(
        job_text.contains("cargo package --locked"),
        "{name}: cargo package --locked"
    );
    assert!(
        job_text.contains("--config \"$LIB_CORE_PATCH\""),
        "{name}: core patch by --config"
    );
    assert!(job_text.contains(".crate"), "{name}: .crate file");
    assert!(job_text.contains("exactly one"), "{name}: one .crate file");
    assert!(
        job_text.contains("vendor/generated/num-core"),
        "{name}: copy of the core crate"
    );
    assert!(
        job_text.contains("--workspace --exclude \"$LIB_CRATE\""),
        "{name}: other crates keep their tests"
    );
}

#[test]
fn release_ci_tests_the_unpacked_package() {
    // Given release-ci.yml, when reading the three test jobs, then each tests the unpacked package.
    let text = read(".github/workflows/release-ci.yml");
    assert!(text.contains(
        "LIB_CORE_PATCH: 'patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\"'"
    ));

    let native = job(&text, "native");
    check_package_step(&native, "native");
    assert!(native.contains("cygpath -u"), "native: Windows path");
    assert!(native.contains("cargo test --release --config \"$LIB_CORE_PATCH\""));

    let musl = job(&text, "musl");
    check_package_step(&musl, "musl");
    assert!(musl.contains("\"${CARGO_TARGET_DIR:-target}\"/package/"));
    assert!(musl.contains("-e LIB_CRATE -e LIB_CORE_PATCH"));

    let emulated = job(&text, "emulated");
    check_package_step(&emulated, "emulated");
    assert!(emulated.contains("cross test --release --target ${{ matrix.target }} --config"));
    assert!(emulated.contains("CROSS_CONFIG: ${{ github.workspace }}/.github/cross.toml"));
}

#[test]
fn cross_config_has_each_emulated_target() {
    // Given cross.toml, when reading it, then each target of the matrix has a table and two use the native runner.
    let text = read(".github/workflows/release-ci.yml");
    let emulated = job(&text, "emulated");
    let cross = read(".github/cross.toml");
    let targets: Vec<&str> = emulated
        .lines()
        .filter_map(|l| l.trim().strip_prefix("- "))
        .filter(|t| t.contains("-unknown-linux-"))
        .collect();
    assert_eq!(targets.len(), 5);
    for target in targets {
        let table = format!("[target.{target}]");
        let at = cross.find(&table).unwrap_or_else(|| panic!("{table}"));
        let body = cross[at + table.len()..].split('[').next().unwrap_or("");
        let native = body.contains("runner = \"native\"");
        assert_eq!(
            native,
            target.starts_with("s390x") || target.starts_with("powerpc64le"),
            "{target}"
        );
    }
}
