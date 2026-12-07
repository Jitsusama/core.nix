//! What an earlier pass of a head's change named, which `ready` builds
//! again at the merge where main has since moved what that pass read.
//!
//! A pass goes stale where main moves a file the change moved too, or
//! one in a crate its crates are in, read or are read by. Until 7
//! December such a head took main in and ran changed-checks again at
//! the head that made: every check named again, main's own evaluated
//! as its base, 16 to 33 minutes for a change to a crate every command
//! reads. Main moved one of those crates inside every such run, and on
//! 7 December one head was refused seven times, each pass stale as it
//! ended. By Joel's ruling of 6 December a writer whose main moved
//! runs again only what the overlap can break.
//!
//! The earlier pass built every check the change moves, against a base
//! on main, and what the head lands as differs from what passed there
//! only by main's moves. So each check that pass named is asked of nix
//! at the merge, beside the checks that judge the whole tree
//! (`merged.rs`): one whose derivation main's moves left alone builds
//! nothing, and one they reach is built now. Nothing is taken in and
//! no head is made. A VM test is left out: `needs` names those a
//! change owes before its merge, and each passes at a head of its own.
//! Not built: a check main added since, or first made read the
//! change's files, which the net runs after the merge as it does all
//! of main's.

use serde_json::Value;

use crate::SYSTEM;
use crate::state::short;

/// How many of the files main moved are named in what `ready` says.
const NAMED: usize = 3;

/// The checks `record`, nix-offload's for a commit, says passed there
/// for this system at the repository's top, VM tests apart, each once
/// and in the record's order. A name nix wouldn't read as one is left
/// out: each is handed to nix as part of a flake's address.
pub fn named(record: &str) -> Vec<String> {
    let ours = format!("checks.{SYSTEM}.");
    let plain = |name: &str| {
        !name.is_empty()
            && name
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || "-_".contains(letter))
    };
    let mut named: Vec<String> = Vec::new();
    for line in record.lines() {
        let Ok(line) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let name = line["check"]
            .as_str()
            .filter(|_| line["dir"].is_null())
            .and_then(|check| check.strip_prefix(&ours));
        let Some(name) = name else {
            continue;
        };
        if plain(name) && !name.starts_with("vm-") && !named.iter().any(|kept| kept == name) {
            named.push(name.to_owned());
        }
    }
    named
}

/// What `ready` says of a head that merges on its pass at `checked`,
/// which main's moves in `shared` left stale, once the `named` checks
/// that pass named are built at what the head lands as. `stands` says
/// where the head stands against main.
pub fn said(stands: &str, checked: &str, shared: &[String], named: usize) -> String {
    let more = match shared.len().saturating_sub(NAMED) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    let moved = shared
        .iter()
        .take(NAMED)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "ready: {stands} and changed-checks built what it named at {}, the same change; \
         origin's main has since moved {moved}{more}, which that run didn't see, and the \
         {named} checks it named, VM tests apart, pass at what the head lands as",
        short(checked)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_names_each_check_that_passed_at_the_top_for_this_system_once() {
        let record = [
            r#"{"dir":null,"printed":"changed  one\n","run":["--system","x86_64-linux"]}"#,
            r#"{"check":"checks.x86_64-linux.one","dir":null}"#,
            r#"{"check":"checks.x86_64-linux.two-of_them","dir":null}"#,
            r#"{"check":"checks.x86_64-linux.one","dir":null}"#,
            "not a line of the record",
            r#"{"check":"checks.aarch64-darwin.a-macs","dir":null}"#,
            r#"{"check":"checks.x86_64-linux.in-a-folder","dir":"modules/a"}"#,
            r#"{"check":"checks.x86_64-linux.vm-boots","dir":null}"#,
            r#"{"check":"checks.x86_64-linux.","dir":null}"#,
            r#"{"check":"checks.x86_64-linux.a#b?rev=c","dir":null}"#,
            r#"{"check":"packages.x86_64-linux.a-package","dir":null}"#,
        ]
        .join("\n");
        assert_eq!(
            named(&record),
            ["one", "two-of_them"],
            "a record's checks were read as other than those that passed at the top for \
             this system, VM tests apart, each once"
        );
    }

    #[test]
    fn what_ready_says_names_the_pass_and_the_first_of_what_main_moved() {
        let moved = |files: &[&str]| -> Vec<String> {
            files.iter().map(|file| (*file).to_owned()).collect()
        };
        let pass = "c".repeat(40);
        let few = said("abc sits on origin's main,", &pass, &moved(&["a", "b"]), 7);
        assert_eq!(
            few,
            "ready: abc sits on origin's main, and changed-checks built what it named at \
             cccccccccccc, the same change; origin's main has since moved a, b, which that \
             run didn't see, and the 7 checks it named, VM tests apart, pass at what the \
             head lands as",
            "a head that merges on a pass built again at the merge isn't said so"
        );
        let many = said(
            "abc is behind",
            &pass,
            &moved(&["a", "b", "c", "d", "e"]),
            1,
        );
        assert!(
            many.contains("has since moved a, b, c and 2 more, which"),
            "more files than are named aren't counted: {many}"
        );
    }
}
