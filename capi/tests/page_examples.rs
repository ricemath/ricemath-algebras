//! Compiles each program and example block of docs/c-api.md and compares the output with the page.
// These tests compile C with `cc` and link the library, so they run on Unix only, not on musl.
#![cfg(all(test, unix, not(target_env = "musl")))]
use core::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

const HEAD: &str = "#include \"ricemath_algebras.h\"\n#include \"ricemath_algebras_octonion.h\"\n#include <inttypes.h>\n#include <stdio.h>\n#include <stdlib.h>\n";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Skips lines up to the `open` fence, then returns the lines up to the closing fence.
fn take_block<'a, I: Iterator<Item = &'a str>>(lines: &mut I, open: &str) -> String {
    for line in lines.by_ref() {
        if line == open {
            break;
        }
    }
    let mut text = String::new();
    for line in lines.by_ref() {
        if line == "```" {
            break;
        }
        text.push_str(line);
        text.push('\n');
    }
    text
}

/// Returns the pairs (C block, text block) that follow the given marker line.
fn blocks(page: &str, marker: &str) -> Vec<(String, String)> {
    let mut lines = page.lines();
    let mut found = Vec::new();
    while let Some(line) = lines.next() {
        if line != marker {
            continue;
        }
        let code = take_block(&mut lines, "```c");
        let shown = take_block(&mut lines, "```text");
        found.push((code, shown));
    }
    found
}

fn static_library() -> PathBuf {
    let target = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("target"));
    for profile in ["release", "debug"] {
        let lib = target.join(profile).join("libricemath_algebras_capi.a");
        if lib.exists() {
            return lib;
        }
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let built = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-algebras-capi",
        ])
        .current_dir(root())
        .status();
    assert!(
        built.is_ok_and(|s| s.success()),
        "cargo build of the C library failed"
    );
    target.join("debug").join("libricemath_algebras_capi.a")
}

/// The standard error text of a finished process, or the error that stopped it from starting.
fn describe(result: &std::io::Result<Output>) -> String {
    match result {
        Ok(out) => String::from_utf8_lossy(&out.stderr).into_owned(),
        Err(e) => e.to_string(),
    }
}

fn compile_and_run(dir: &Path, name: &str, source: &str) -> String {
    let c_file = dir.join(format!("{name}.c"));
    let exe = dir.join(name);
    let written = std::fs::write(&c_file, source);
    assert!(written.is_ok(), "cannot write {}", c_file.display());
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(&c_file)
        .arg(static_library())
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output();
    assert!(
        build.as_ref().is_ok_and(|o| o.status.success()),
        "{}",
        describe(&build)
    );
    let run = Command::new(&exe).output();
    assert!(
        run.as_ref().is_ok_and(|o| o.status.success()),
        "{name} did not exit successfully: {}",
        describe(&run)
    );
    run.map_or_else(
        |_| String::new(),
        |o| String::from_utf8_lossy(&o.stdout).into_owned(),
    )
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let made = std::fs::create_dir_all(&dir);
    assert!(made.is_ok(), "cannot create {}", dir.display());
    dir
}

#[test]
fn quick_start_programs_print_what_the_page_shows() {
    if !tool_present("cc", "--version") {
        return;
    }
    let page = std::fs::read_to_string(root().join("docs/c-api.md")).unwrap();
    let programs = blocks(&page, "<!-- program -->");
    assert_eq!(
        programs.len(),
        2,
        "the page has a program with a result and a program with an error"
    );
    let dir = scratch("page_programs");
    for (n, (code, shown)) in programs.iter().enumerate() {
        let out = compile_and_run(&dir, &format!("program{n}"), code);
        assert_eq!(out, *shown, "program {n}");
    }
}

#[test]
fn every_function_example_prints_what_the_page_shows() {
    if !tool_present("cc", "--version") {
        return;
    }
    let page = std::fs::read_to_string(root().join("docs/c-api.md")).unwrap();
    let examples = blocks(&page, "<!-- example -->");
    assert_eq!(
        examples.len(),
        60,
        "one example for each exported function of the page, and two for the integral functions"
    );
    let mut source = String::from(HEAD);
    for (n, (code, _)) in examples.iter().enumerate() {
        let _ = write!(source, "static void ex{n}(void)\n{{\n{code}}}\n");
    }
    source.push_str("int main(void)\n{\n");
    for n in 0..examples.len() {
        let _ = write!(source, "(void)puts(\"--{n}\");\nex{n}();\n");
    }
    source.push_str("return 0;\n}\n");
    let dir = scratch("page_examples");
    let out = compile_and_run(&dir, "examples", &source);
    let mut expected = String::new();
    for (n, (_, shown)) in examples.iter().enumerate() {
        let _ = write!(expected, "--{n}\n{shown}");
    }
    assert_eq!(out, expected);
}
