//! `quarantine-at <folder> <commit>`: print, as one JSON list, every entry
//! of the net's quarantine list as `commit` holds it in the repository at
//! `folder`, read by [`quarantine_list::read`]. run-subtests, written in
//! Python, reads the list through it, so it takes the list by the Rust
//! readers' rule and parser rather than by a copy of them, whose parser
//! takes numbers, constants and nesting `serde_json` refuses. A commit
//! holding no list prints `[]`; one whose list doesn't read prints why and
//! exits 1, as every Rust reader then holds none.

use std::process::{Command, ExitCode};

use serde_json::Value;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [folder, commit] = arguments.as_slice() else {
        eprintln!("quarantine-at: give the repository's folder and the commit");
        return ExitCode::from(2);
    };
    // git as merge-net runs it, a byte that isn't UTF-8 replaced.
    let git = |asked: &[&str]| {
        let ran = Command::new("git")
            .arg("-C")
            .arg(folder)
            .args(asked)
            .output()
            .map_err(|error| format!("git doesn't run: {error}"))?;
        if ran.status.success() {
            Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
        } else {
            Err(String::from_utf8_lossy(&ran.stderr).trim().to_owned())
        }
    };
    match quarantine_list::read(&git, commit) {
        Ok(entries) => {
            println!("{}", Value::Array(entries.unwrap_or_default()));
            ExitCode::SUCCESS
        }
        Err(why) => {
            eprintln!("quarantine-at: {commit}'s quarantine list doesn't read: {why}");
            ExitCode::FAILURE
        }
    }
}
