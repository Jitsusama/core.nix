//! The lists each change adds a line to, and what one shared by a
//! rebase still needs before it merges: only its own check, which takes
//! a minute where changed-checks takes ten.

use std::process::ExitCode;

use crate::answers::{Rerun, Verdict, keep};
use crate::state::short;

/// A list each change adds a line to, which on a busy day main moves in
/// the minutes a run at a rebased head takes: on 9 November #2576 was
/// refused five times after a green run, each time because main had moved
/// the checks' descriptions, then one table, or quarantine.json meanwhile.
/// Each description is a file of its own now,
/// `check-descriptions/<check>.nix`, so changes to different checks' never
/// share one.
#[derive(Debug, PartialEq, Eq)]
pub enum List {
    /// Read by the one check named, which says whether the list holds.
    Judged(String),
    /// The net's quarantine list, a file for each test or the one file it
    /// was: the net, changed-checks and run-subtests read it from main, so
    /// it holds when it reads as a list of tests (quarantine.rs), each held
    /// whole once or each of its subtests once, however many owners'
    /// entries hold them, and [`HELD`], the one check that builds from it,
    /// passed.
    Quarantine,
}

/// The check holding each file of the quarantine list to the readers' rule,
/// which builds from the list, so a change to it that met another's on
/// main still runs it again.
pub const HELD: &str = "the-quarantine-holds-one-test-a-file";

/// The list at `path`, or none for a file that isn't one. A rule's
/// waiting list is a folder of a file an entry, `tests/rules/<rule>-waiting/`
/// (tests/rules/waiting.nix), so an entry's file is its list; the folder's
/// README.md is read by every-long-file-says-why rather than the rule, so
/// it isn't. A check's description, `check-descriptions/<check>.nix`, is
/// read by every-check-says-what-it-proves, as its folder's note isn't.
pub fn list(path: &str) -> Option<List> {
    if crate::quarantine::holds_list(path) {
        return Some(List::Quarantine);
    }
    if let Some(entry) = path.strip_prefix("check-descriptions/") {
        let nix = std::path::Path::new(entry)
            .extension()
            .is_some_and(|extension| extension == "nix");
        return (nix && !entry.contains('/'))
            .then(|| List::Judged("every-check-says-what-it-proves".to_owned()));
    }
    let (folder, entry) = path.strip_prefix("tests/rules/")?.split_once('/')?;
    let check = folder.strip_suffix("-waiting")?;
    let nix = std::path::Path::new(entry)
        .extension()
        .is_some_and(|extension| extension == "nix");
    (nix && !entry.contains('/')).then(|| List::Judged(check.to_owned()))
}

/// What shared lists say of a head, when every shared file is one.
#[derive(Debug, PartialEq, Eq)]
pub enum Lists {
    /// Some shared file is no list, so changed-checks runs again.
    NotAll,
    /// Each list holds, and these checks of theirs haven't passed at the
    /// head yet; none left means it may merge.
    Need(Vec<String>),
    /// The quarantine list no longer reads as one, saying why.
    Broken(String),
}

/// Whether `shared` are all lists, and what they still need at a head
/// whose `record` says what passed there and whose quarantine list reads
/// as `quarantine`, or why it doesn't. A list's own check is all that
/// reads it, so it's all that runs again.
pub fn lists(
    shared: &[String],
    record: &str,
    quarantine: &Result<serde_json::Value, String>,
) -> Lists {
    let passed: Vec<String> = record
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|line| line["dir"].is_null())
        .filter_map(|line| line["check"].as_str().map(str::to_owned))
        .collect();
    let mut need = Vec::new();
    for file in shared {
        let check = match list(file) {
            None => return Lists::NotAll,
            Some(List::Quarantine) => {
                if let Err(why) = holds_tests(quarantine) {
                    return Lists::Broken(why);
                }
                HELD.to_owned()
            }
            Some(List::Judged(check)) => check,
        };
        let built = passed
            .iter()
            .any(|run| run.starts_with("checks.") && run.ends_with(&format!(".{check}")));
        if !built && !need.contains(&check) {
            need.push(check);
        }
    }
    Lists::Need(need)
}

/// What `ready` says of `commit`, when every file it shares with main's
/// moves is a list each change adds to: whether each holds there with its
/// own check passed, as its record and `quarantine`, the net's list there,
/// say, merging by `passes` when it may, which holds a ready one back
/// while an earlier gate runs. None when some file isn't one.
pub fn say(
    commit: &str,
    shared: &[String],
    quarantine: &Result<serde_json::Value, String>,
    passes: &dyn Fn(&str) -> ExitCode,
) -> Option<ExitCode> {
    match lists(shared, &crate::ready::record(commit), quarantine) {
        Lists::Need(need) if need.is_empty() => {
            return Some(passes(&format!(
                "ready: {} sits on origin's main, and main moved only lists of its ({}), whose \
                 own checks passed there",
                short(commit),
                shared.join(", ")
            )));
        }
        Lists::Need(need) => {
            eprintln!(
                "merge-net: main has since moved only lists of {} ({}); build {} there, \
                 committed so it's sent, and merge again",
                short(commit),
                shared.join(", "),
                need.iter()
                    .map(|check| format!("`nix-offload there . checks.{}.{check}`", crate::SYSTEM))
                    .collect::<Vec<_>>()
                    .join(" and ")
            );
            keep(commit, Verdict::Regate(Rerun::Lists), shared);
        }
        Lists::Broken(why) => eprintln!(
            "merge-net: the quarantine list at {} no longer reads as the net's: {why}",
            short(commit)
        ),
        Lists::NotAll => return None,
    }
    Some(ExitCode::FAILURE)
}

/// Whether the quarantine list reads as a list of tests, each held whole
/// in one entry alone, or each of its subtests in one entry: a test has
/// an entry for each owner (quarantine.rs), but two holding the same
/// subtest, or a whole test beside another, leave who owns it unsaid.
/// Each entry names the session that fixes it forward, `owner_session`,
/// or `orchestrator` until one takes it (quarantine.rs).
fn holds_tests(quarantine: &Result<serde_json::Value, String>) -> Result<(), String> {
    let entries = quarantine
        .as_ref()
        .map_err(Clone::clone)?
        .as_array()
        .ok_or("it isn't a list")?;
    let mut held: Vec<(&str, Option<&str>)> = Vec::new();
    for entry in entries {
        let test = entry["test"]
            .as_str()
            .ok_or_else(|| format!("an entry names no test: {entry}"))?;
        if entry["owner_session"].as_str().is_none_or(str::is_empty) {
            return Err(format!("{test}'s entry names no session owning it"));
        }
        // An entry naming no subtest holds the whole test, as quarantine.rs reads it.
        let mut subtests: Vec<Option<&str>> = entry["subtests"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(serde_json::Value::as_str)
            .map(Some)
            .collect();
        let whole = subtests.is_empty();
        if whole {
            subtests.push(None);
        }
        if held
            .iter()
            .any(|(kept, part)| *kept == test && (whole || part.is_none()))
        {
            return Err(format!("{test} is on it whole and again"));
        }
        for subtest in subtests {
            if held.contains(&(test, subtest)) {
                let subtest = subtest.unwrap_or_default();
                return Err(format!("{test}'s {subtest} is on it twice"));
            }
            held.push((test, subtest));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owned(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    /// The list `text` says, or why it doesn't read, as quarantine.rs gives it.
    fn read(text: &str) -> Result<serde_json::Value, String> {
        serde_json::from_str(text).map_err(|error| format!("it isn't a list: {error}"))
    }

    #[test]
    fn shared_lists_need_only_their_own_checks() {
        let quarantine = &read(
            r#"[{"test":"vm-a","owner_session":"S"},
                {"test":"vm-b","owner_session":"S"}]"#,
        );
        let shared = owned(&[
            "check-descriptions/a-check.nix",
            "check-descriptions/another-check.nix",
            "tests/rules/every-fixed-wait-says-why-waiting/modules+guide+tests+stick.rs.nix",
            "tools/merge-net/quarantine.json",
            "tools/merge-net/quarantine/vm-a.json",
        ]);
        assert_eq!(
            lists(&shared, "", quarantine),
            Lists::Need(owned(&[
                "every-check-says-what-it-proves",
                "every-fixed-wait-says-why",
                HELD
            ]))
        );
        let record = "{\"check\":\"checks.x86_64-linux.every-fixed-wait-says-why\",\"dir\":null}\n\
                      {\"check\":\"checks.x86_64-linux.every-check-says-what-it-proves\",\
                      \"dir\":null}\n\
                      {\"check\":\"checks.x86_64-linux.the-quarantine-holds-one-test-a-file\",\
                      \"dir\":null}\n";
        assert_eq!(lists(&shared, record, quarantine), Lists::Need(Vec::new()));
        // A check passed in another folder of the repository says nothing.
        let elsewhere =
            "{\"check\":\"checks.x86_64-linux.every-fixed-wait-says-why\",\"dir\":\"sub\"}\n";
        assert_eq!(
            lists(
                &owned(&["tests/rules/every-fixed-wait-says-why-waiting/a.rs.nix"]),
                elsewhere,
                &read("")
            ),
            Lists::Need(owned(&["every-fixed-wait-says-why"]))
        );
        // One shared file that's no list, and changed-checks runs again.
        let mixed = owned(&["check-descriptions/a-check.nix", "checks.nix"]);
        assert_eq!(lists(&mixed, record, quarantine), Lists::NotAll);
        for (file, why) in [
            (
                "tests/rules/every-fixed-wait-says-why-waiting/README.md",
                "a waiting folder's note isn't one of its entries",
            ),
            (
                "tests/rules/every-fixed-wait-says-why-waiting/deeper/a.rs.nix",
                "a file in a folder under a waiting folder isn't an entry",
            ),
            (
                "tests/rules/waiting-planted/a.rs.nix",
                "a folder under tests/rules/ not named for waiting isn't a list",
            ),
            (
                "tests/every-fixed-wait-says-why-waiting/a.rs.nix",
                "a waiting folder outside tests/rules/ isn't one the net knows",
            ),
            (
                "tests/rules/every-fixed-wait-says-why.py",
                "a rule's own script isn't its list",
            ),
            (
                "tests/rules/every-fixed-wait-says-why-waiting.nix",
                "a waiting list in the old single-file shape isn't one",
            ),
            (
                "tests/rules/waiting.nix",
                "the reader of every list isn't any one list",
            ),
            (
                "check-descriptions/README.md",
                "the descriptions' note isn't a description",
            ),
            (
                "check-descriptions/deeper/a-check.nix",
                "a file in a folder under the descriptions isn't one",
            ),
            (
                "check-descriptions.nix",
                "the descriptions in the old single-file shape aren't a list",
            ),
            (
                "tests/repository/descriptions.nix",
                "the descriptions' reader isn't a description",
            ),
            (
                "tools/merge-net/quarantine/README.md",
                "the quarantine folder's note isn't the list",
            ),
        ] {
            assert_eq!(
                lists(&owned(&[file]), record, quarantine),
                Lists::NotAll,
                "{why}"
            );
        }
    }

    #[test]
    fn a_quarantine_list_that_no_longer_reads_as_one_is_broken() {
        let shared = owned(&["tools/merge-net/quarantine.json"]);
        assert_eq!(
            lists(
                &shared,
                "",
                &read(r#"[{"test":"vm-a","owner_session":"S"}]"#)
            ),
            Lists::Need(owned(&[HELD])),
            "a list that reads as one didn't need the check built from it"
        );
        let owners = r#"[{"test":"vm-a","owner_pr":1,"owner_session":"S","subtests":["test_p"]},
                         {"test":"vm-a","owner_pr":2,"owner_session":"T","subtests":["test_q"]}]"#;
        assert_eq!(
            lists(&shared, "", &read(owners)),
            Lists::Need(owned(&[HELD])),
            "a test listed by two owners, each for its own subtests, read as broken"
        );
        for (merged, why) in [
            (
                "[{\"test\":\"vm-a\"}\n{\"test\":\"vm-b\"}]",
                "it isn't a list",
            ),
            (
                r#"[{"test":"vm-a","owner_session":"S"},
                    {"test":"vm-a","owner_session":"S","subtests":["test_p"]}]"#,
                "vm-a is on it whole and again",
            ),
            (
                r#"[{"test":"vm-a","owner_session":"S","subtests":["test_p"]},
                    {"test":"vm-a","owner_session":"S","subtests":["test_q","test_p"]}]"#,
                "vm-a's test_p is on it twice",
            ),
            ("[{\"reason\":\"x\"}]", "an entry names no test"),
            // A PR merged long ago fixes nothing, so each entry names the
            // session that fixes it forward.
            (
                r#"[{"test":"vm-a","owner_pr":1}]"#,
                "vm-a's entry names no session owning it",
            ),
        ] {
            let Lists::Broken(said) = lists(&shared, "", &read(merged)) else {
                panic!("{merged} read as a list");
            };
            assert!(said.starts_with(why), "{merged}: {said}");
        }
        // The folder's reader refuses a file, naming it (quarantine.rs).
        let refused = Err("tools/merge-net/quarantine/vm-b.json holds no entry".to_owned());
        assert_eq!(
            lists(
                &owned(&["tools/merge-net/quarantine/vm-b.json"]),
                "",
                &refused
            ),
            Lists::Broken("tools/merge-net/quarantine/vm-b.json holds no entry".to_owned()),
            "a refused file of the folder didn't break the list"
        );
    }
}
