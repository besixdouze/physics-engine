//! Runs a part of a test in a process of its own. What these tests look for can end the
//! process (a panic that crosses the C boundary, an allocation that fails), and a test binary
//! that ends reports nothing about any of its tests. So the part that can die runs in a
//! child, and the test in the parent says how the child ended.
//!
//! The child is this same test binary, started for this one test, with the name of the part in
//! an environment variable. It is the same engine code: the variable is read here, in the
//! test, and the engine never sees it.

use std::process::Command;

const PART: &str = "PHYS_P05_CHILD_PART";
/// The last line of a child that got to its end.
const DONE: &str = "child part finished";

/// How a child ended.
#[derive(Debug)]
pub struct Ended {
    /// It ran its part to the end and the test harness reported success.
    pub finished: bool,
    /// The status and the last lines it wrote, for a message.
    pub told: String,
}

/// The part this process is asked to run, if it is a child.
pub fn part() -> Option<String> {
    std::env::var(PART).ok()
}

/// Called by a child at the end of its part.
pub fn done() {
    println!("{DONE}");
}

/// Runs `part` of the test `test` in a child and waits for it.
pub fn run(test: &str, part: &str) -> Ended {
    let program = std::env::current_exe().expect("the path of this test binary");
    let output = Command::new(program)
        .args(["--exact", test, "--nocapture", "--test-threads=1"])
        .env(PART, part)
        .output()
        .expect("starting this test binary again");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    // The harness's summary of the child is not quoted. The child is always started for one test,
    // so it says "5 filtered out", and the gate, which reads every such line of the output, took
    // that for tests left out of the run itself. How the child ended is in its status, and what
    // failed is in the lines that are quoted.
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with("test result: "))
        .collect();
    let tail = lines[lines.len().saturating_sub(12)..].join("\n    ");
    Ended {
        finished: output.status.success() && text.contains(DONE),
        told: format!("{}\n    {tail}", output.status),
    }
}
