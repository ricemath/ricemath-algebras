//! Checks that every workflow step which runs `maturin build` stages the licence files first
//! and checks the wheels after the build (text rules; the workflow itself runs only on GitHub).

use std::fs;
use std::path::Path;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";
const BUILD: &str = "maturin build";

fn read(rel: &str) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(root.join(rel)).expect("file must be readable")
}

/// Split a workflow text into its steps: a step starts at a line `      - ` (six spaces, dash).
fn steps(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.starts_with("      - ") || out.is_empty() {
            out.push(String::new());
        }
        if let Some(step) = out.last_mut() {
            step.push_str(line);
            step.push('\n');
        }
    }
    out
}

/// Return the problems of a workflow text; an empty list means every build step is covered.
fn problems(text: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for (index, step) in steps(text).iter().enumerate() {
        let Some(build_at) = step.find(BUILD) else {
            continue;
        };
        let before = &step[..build_at];
        let after = &step[build_at..];
        if !before.contains(STAGE) {
            errors.push(format!(
                "step {index} runs maturin build without {STAGE} before it"
            ));
        }
        if !after.contains(CHECK) {
            errors.push(format!(
                "step {index} runs maturin build without {CHECK} after it"
            ));
        }
    }
    errors
}

#[test]
fn every_maturin_build_step_stages_and_checks_licences() {
    let wf = read(".github/workflows/wheels.yml");
    let builds = steps(&wf).iter().filter(|s| s.contains(BUILD)).count();
    assert_eq!(builds, 3, "the workflow has three steps that build wheels");
    assert_eq!(problems(&wf), Vec::<String>::new());
}

#[test]
fn a_step_without_the_stage_call_is_refused() {
    let wf = read(".github/workflows/wheels.yml");
    let changed = wf.replacen(&format!("bash {STAGE}"), "cp NOTICE python/NOTICE", 1);
    assert_ne!(changed, wf, "the copy must change the text");
    assert_ne!(problems(&changed), Vec::<String>::new());
}

#[test]
fn a_wheel_job_without_the_check_is_refused() {
    let wf = read(".github/workflows/wheels.yml");
    let changed = wf.replacen(&format!("-I {CHECK} wheelhouse"), "true", 1);
    assert_ne!(changed, wf, "the copy must change the text");
    assert_ne!(problems(&changed), Vec::<String>::new());
}

#[test]
fn gate_stages_and_checks_its_wheel() {
    let gate = read("tools/gate.sh");
    assert!(gate.contains(STAGE), "the gate calls the stage script");
    assert!(gate.contains(CHECK), "the gate calls the wheel check");
}
