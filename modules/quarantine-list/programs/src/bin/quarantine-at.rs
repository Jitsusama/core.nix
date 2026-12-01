//! `quarantine-at <folder> <commit>`: print, as one JSON list, every entry
//! of the net's quarantine list as `commit` holds it in the repository at
//! `folder`, read by [`quarantine_list::read`]. run-subtests, written in
//! Python, reads the list through it, so it takes the list by the Rust
//! readers' rule and parser rather than by a copy of them, whose parser
//! takes numbers, constants and nesting `serde_json` refuses. A commit
//! holding no list prints `[]`; one whose list doesn't read says why and
//! fails, as every Rust reader then holds none.
//!
//! It takes its help, exits and failures from the terminal kit
//! (docs/commands.md); its answer is JSON whatever form is asked, since
//! a program reads it.

use std::process::{Command, ExitCode};

use serde_json::Value;
use terminal_kit::{Exit, Failure, Help};

fn help() -> Help {
    Help::new("quarantine-at", "prints a commit's quarantine list as JSON")
        .example(
            "quarantine-at . refs/remotes/origin/main",
            "main's list, as run-subtests reads it",
        )
        .argument("<folder>", "the repository it's read in")
        .argument("<commit>", "the commit whose list it prints")
        .exit(Exit::Failed, "the list doesn't read, so none is held")
}

/// The entries `commit` holds in the repository at `folder`, through git as
/// merge-net runs it, a byte that isn't UTF-8 replaced.
fn list(folder: &str, commit: &str) -> Result<Value, String> {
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
    quarantine_list::read(&git, commit).map(|entries| Value::Array(entries.unwrap_or_default()))
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        let [folder, commit] = context.args.as_slice() else {
            return Err(
                Failure::new(Exit::Usage, "give the repository's folder and the commit")
                    .try_this("quarantine-at . refs/remotes/origin/main"),
            );
        };
        let entries = list(folder, commit).map_err(|why| {
            Failure::new(
                Exit::Failed,
                format!("{commit}'s quarantine list doesn't read: {why}"),
            )
        })?;
        println!("{entries}");
        Ok(())
    })
}
