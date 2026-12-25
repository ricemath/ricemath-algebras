//! Compiles each program and example block of docs/c-api.md and compares the output with the page.
// These tests compile C with `cc` and link the library, so they run on Unix only, not on musl.
#![cfg(all(test, unix, not(target_env = "musl")))]
use core::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "tool_present/mod.rs"]
mod tool_present;
use tool_present::tool_present;

const HEAD: &str = "#include \"ricemath_algebras.h\"\n#include \"ricemath_algebras_octonion.h\"\n#include <inttypes.h>\n#include <stdio.h>\n#include <stdlib.h>\n";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// Returns the pairs (C block, text block) that follow the given marker line.
fn blocks(page: &str, marker: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = page.lines().collect();
    let mut found = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if lines[i] != marker {
            i += 1;
            continue;
        }
        let grab = |from: &mut usize, open: &str| -> String {
            while lines[*from] != open {
                *from += 1;
            }
            *from += 1;
            let mut text = String::new();
            while lines[*from] != "```" {
                text.push_str(lines[*from]);
                text.push('\n');
                *from += 1;
            }
            *from += 1;
            text
        };
        let mut at = i + 1;
        let code = grab(&mut at, "```c");
        let shown = grab(&mut at, "```text");
        found.push((code, shown));
        i = at;
    }
    found
}

fn static_library() -> PathBuf {
    let target = root().join("target");
    for profile in ["release", "debug"] {
        let lib = target.join(profile).join("libricemath_algebras_capi.a");
        if lib.exists() {
            return lib;
        }
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-algebras-capi",
        ])
        .current_dir(root())
        .status()
        .unwrap();
    assert!(status.success(), "cargo build of the C library failed");
    target.join("debug").join("libricemath_algebras_capi.a")
}

fn compile_and_run(dir: &Path, name: &str, source: &str) -> String {
    let c_file = dir.join(format!("{name}.c"));
    let exe = dir.join(name);
    std::fs::write(&c_file, source).unwrap();
    let build = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(root().join("capi/include"))
        .arg(&c_file)
        .arg(static_library())
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let run = Command::new(&exe).output().unwrap();
    assert!(run.status.success(), "{name} exited with {:?}", run.status);
    String::from_utf8(run.stdout).unwrap()
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&dir).unwrap();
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
