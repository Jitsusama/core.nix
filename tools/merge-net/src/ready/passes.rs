//! Whether each VM test `needs` named for a change passed at it, asked by
//! `ready` once `needs` was heard. Until 5 December `ready` held only that
//! `needs` was asked: a head merged with every test it named unrun, and
//! only whoever gated it by hand knew to run them. A lane lands its own
//! change by what `ready` says, so the tests are held here.
//!
//! A pass is a line nix-offload kept for the commit (`passed.rs` there):
//! the whole check, built at a clean tree, or subtests of it sent with
//! `run-subtests`. A timing test runs alone on a quiet machine, so a pass
//! made on another machine counts: its lines for the commit, copied into
//! `passed-elsewhere/COMMIT` under the net's state folder, are read
//! beside this machine's own. Neither file is signed, as nix-offload's
//! record isn't where no keeper stands; they keep a lane from forgetting
//! a test, not from lying about one.
//!
//! A test on main's quarantine list is named and not held. Its listed
//! tests fail without blocking anything, and the whole check keeps no
//! pass when one does, so no record tells such a run from one never
//! made; `ready` says it for the landing note to carry what was found.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::gated::Heard;
use crate::state::{State, short};
use crate::{SYSTEM, quarantine, rules};

/// Whether `record`, nix-offload's lines for a commit, keeps a pass of
/// `test`, which may be a pattern as `needs` names one where it has no
/// list of the checks: the whole check, or subtests of it.
pub fn passed(record: &str, test: &str) -> bool {
    let checks = format!("checks.{SYSTEM}.");
    let named = |part: &str| !part.is_empty() && rules::matches(test, part);
    record
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|line| line["dir"].is_null())
        .any(|line| {
            let whole = line["check"]
                .as_str()
                .and_then(|check| check.strip_prefix(&checks))
                .is_some_and(named);
            // A run of subtests names its test among the words of what
            // it applied.
            let some = line["subtests"].as_str().is_some_and(|run| {
                run.split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '-'))
                    .any(named)
            });
            whole || some
        })
}

/// What `ready` makes of the tests `needs` named.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Owed {
    /// Those no record keeps a pass of, which hold the merge.
    pub unpassed: Vec<String>,
    /// Those on main's quarantine list.
    pub listed: Vec<String>,
}

/// Each of `tests` no `records` keep a pass of, sorted by whether main's
/// quarantine list, `listed`, excuses it.
pub fn owed(tests: &[String], records: &[String], listed: &BTreeSet<String>) -> Owed {
    let mut owed = Owed::default();
    for test in tests {
        if records.iter().any(|record| passed(record, test)) {
            continue;
        }
        if listed.contains(test) {
            owed.listed.push(test.clone());
        } else {
            owed.unpassed.push(test.clone());
        }
    }
    owed
}

/// Where a pass at `commit` made on another machine is brought, under the
/// net's state folder at `root`.
pub fn brought(root: &Path, commit: &str) -> PathBuf {
    root.join("passed-elsewhere").join(commit)
}

/// What was brought to `root` of passes at `commit` made elsewhere, or
/// nothing, saying why when a file there doesn't read.
fn brought_at(root: &Path, commit: &str) -> String {
    let file = brought(root, commit);
    match fs::read_to_string(&file) {
        Ok(lines) => lines,
        Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
        Err(error) => {
            eprintln!(
                "merge-net: {} doesn't read, so no pass brought there counts: {error}",
                file.display()
            );
            String::new()
        }
    }
}

/// Why `commit` can't merge yet for the `tests` its `needs` named, read
/// against the records of each commit in `at`, or nothing when each
/// passed or is excused, saying which were excused.
pub fn held(commit: &str, main: &str, at: &[&str], tests: Option<&[String]>) -> Option<String> {
    let Some(tests) = tests else {
        return Some(format!(
            "merge-net needs was asked at {} by a merge-net that kept no names of the VM \
             tests it answered with, so no pass can be held against them; ask merge-net needs \
             there again and merge again",
            short(commit)
        ));
    };
    if tests.is_empty() {
        return None;
    }
    let root = State::from_env().root;
    let records: Vec<String> = at
        .iter()
        .flat_map(|commit| [super::record(commit), brought_at(&root, commit)])
        .collect();
    // Main's list, as `needs` reads it, so a branch can't excuse itself.
    let list = quarantine::at(&crate::git, main).unwrap_or_else(|why| {
        eprintln!("merge-net: main's quarantine list doesn't read, so none is excused: {why}");
        serde_json::Value::Null
    });
    let owed = owed(tests, &records, &quarantine::tests(&list));
    for test in &owed.listed {
        eprintln!(
            "merge-net: no pass is kept for {test}, which is on main's quarantine list, so \
             it isn't held: run it all the same, since no record says which of its tests \
             failed, and name what did in the landing note"
        );
    }
    (!owed.unpassed.is_empty()).then(|| refusal(commit, &owed.unpassed, &root))
}

/// Whether each VM test the `heard` needs named for `commit` passed, at
/// it, at one of `passes` or where needs was asked, saying why not
/// ([`held`]).
pub fn each_passed(commit: &str, main: &str, passes: &[&str], heard: &Heard) -> bool {
    let at: Vec<&str> = passes
        .iter()
        .copied()
        .chain([commit, heard.head.as_str()])
        .collect();
    let held = held(commit, main, &at, heard.tests.as_deref());
    if let Some(said) = &held {
        eprintln!("merge-net: {said}");
    }
    held.is_none()
}

/// What `ready` says of `commit` while no pass is kept for `unpassed`,
/// with where a pass made elsewhere is brought under `root`.
fn refusal(commit: &str, unpassed: &[String], root: &Path) -> String {
    format!(
        "merge-net needs named {} to run whole before {} merges, and no pass at that commit \
         is kept here; run each at a clean tree there with nix-offload there --here . \
         checks.{SYSTEM}.NAME, which keeps its pass, or where another machine ran it, copy \
         the commit's lines from that machine's nix-offload record of what passed into {}, \
         and merge again",
        unpassed.join(" "),
        short(commit),
        brought(root, commit).display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(tests: &[&str]) -> Vec<String> {
        tests.iter().map(|test| (*test).to_owned()).collect()
    }

    fn check(name: &str) -> String {
        format!("{{\"check\":\"checks.x86_64-linux.{name}\",\"dir\":null}}\n")
    }

    #[test]
    fn a_whole_check_kept_at_the_commit_is_a_pass() {
        let record = [
            "not a line\n".to_owned(),
            check("vm-boots"),
            "{\"run\":[\"--system\",\"x86_64-linux\"],\"printed\":\"vm-sleeps\",\"dir\":null}\n"
                .to_owned(),
            "{\"check\":\"checks.x86_64-linux.vm-in-a-folder\",\"dir\":\"sub\"}\n".to_owned(),
            "{\"check\":\"checks.aarch64-darwin.vm-on-a-mac\",\"dir\":null}\n".to_owned(),
        ]
        .concat();
        assert!(passed(&record, "vm-boots"), "a kept check wasn't a pass");
        for unkept in ["vm-boot", "vm-sleeps", "vm-in-a-folder", "vm-on-a-mac"] {
            assert!(
                !passed(&record, unkept),
                "{unkept} was read as passed from a line that isn't its check here"
            );
        }
        assert!(
            passed(&record, "vm-bo*"),
            "a pattern needs named matched no kept check"
        );
    }

    #[test]
    fn subtests_sent_for_a_test_are_a_pass_of_it() {
        let record = "{\"dir\":null,\"out\":\"/tmp/x\",\"subtests\":\"legacyPackages.\
                      x86_64-linux.subtests tests: tests.vm-desktop-starts-clean [ \\\"a\\\" ]\"}\n";
        assert!(
            passed(record, "vm-desktop-starts-clean"),
            "subtests sent for a test weren't a pass of it"
        );
        assert!(
            !passed(record, "vm-desktop-starts"),
            "subtests of one test were a pass of another whose name begins it"
        );
    }

    #[test]
    fn only_a_test_with_no_pass_and_no_excuse_holds_the_merge() {
        let tests = names(&["vm-passed", "vm-flaky", "vm-unrun", "vm-elsewhere"]);
        let records = [check("vm-passed"), String::new(), check("vm-elsewhere")];
        let listed = BTreeSet::from(["vm-flaky".to_owned(), "vm-passed".to_owned()]);
        assert_eq!(
            owed(&tests, &records, &listed),
            Owed {
                unpassed: names(&["vm-unrun"]),
                listed: names(&["vm-flaky"]),
            },
            "a test was held that passed or is excused, or one with neither wasn't"
        );
        assert_eq!(
            owed(&tests, &[], &BTreeSet::new()).unpassed,
            tests,
            "with no record and no excuse a test wasn't held"
        );
    }

    #[test]
    fn the_refusal_names_each_test_the_commit_and_both_ways_to_a_pass() {
        let said = refusal(
            "0123456789abcdef",
            &names(&["vm-a", "vm-b"]),
            Path::new("/state"),
        );
        for part in [
            "vm-a vm-b",
            "0123456789ab ",
            "nix-offload there --here . checks.x86_64-linux.NAME",
            "/state/passed-elsewhere/0123456789abcdef",
        ] {
            assert!(said.contains(part), "the refusal lacks {part:?}: {said}");
        }
    }

    #[test]
    fn a_needs_that_kept_no_names_is_asked_again() {
        let said = held("0123456789abcdef", "main", &[], None)
            .expect("a needs that kept no names let the head merge");
        assert!(
            said.contains("ask merge-net needs there again"),
            "the refusal doesn't say to ask needs again: {said}"
        );
        assert_eq!(
            held("0123456789abcdef", "main", &[], Some(&[])),
            None,
            "a needs that named no test held the head"
        );
    }
}
