//! The tests the net holds in quarantine, as origin's main lists them.
//!
//! A test that failed and then passed on the same input goes on the net's
//! quarantine list (`tools/merge-net/quarantine.json`), with its reason and
//! the PR that owns it. Such a test still runs before a merge, but its
//! failure says nothing about the change, so it blocks nothing. The list is
//! read from origin's main rather than the working tree, so a branch can't
//! quarantine its own failure.
//!
//! An entry naming subtests excuses a failure only in them: on 12 November
//! a change broke a new subtest of a test quarantined for another, and
//! every gate let it through. `run-subtests --there` and
//! `nix-offload there --changed` judge an entry the same way.
//!
//! A test may have several entries, one for each time the net listed it,
//! each owned by the PR that broke what it lists: on 13 November #4054
//! filed three subtests #4004 broke under #3737, the first owner, so the
//! owner named was never the one to mend them. A test's entries are read
//! together, a whole one excusing everything, and a failure excused is
//! said with the owner of each subtest that failed.

use std::collections::BTreeSet;
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Command, ExitStatus, Stdio};

use serde_json::Value;

/// Where the net kept its quarantine list in one file, read only where
/// main hasn't [`FOLDER`].
pub const LIST: &str = "tools/merge-net/quarantine.json";

/// Where the net keeps its quarantine list as a file for each test,
/// `<test>.json`, holding that test's entries alone, as merge-net's own
/// quarantine.rs keeps and reads it: the one file moved in 121 of main's
/// merges in the 14 days to 30 November, so changes to different tests met
/// in it.
pub const FOLDER: &str = "tools/merge-net/quarantine";

/// One entry for a test: why it's there, the PR that owns it, and the
/// subtests it holds, none when it holds the whole test.
#[derive(Debug, PartialEq, Eq)]
pub struct Listing {
    pub reason: String,
    pub owner: Option<u64>,
    pub subtests: BTreeSet<String>,
}

impl Listing {
    fn said(&self) -> String {
        let owner = self
            .owner
            .map_or_else(String::new, |pr| format!("; #{pr} owns it"));
        format!("({}{owner})", self.reason)
    }
}

/// A test on the list, with every entry that holds it.
#[derive(Debug, PartialEq, Eq)]
pub struct Held {
    pub test: String,
    pub listings: Vec<Listing>,
}

impl Held {
    /// Say why a failure in `failed` blocks nothing, naming the entry of
    /// each subtest that failed, or the one holding the whole test.
    pub fn said(&self, failed: &BTreeSet<String>) -> String {
        if let Some(whole) = self
            .listings
            .iter()
            .find(|listing| listing.subtests.is_empty())
        {
            return format!("main quarantines it {}", whole.said());
        }
        let each: Vec<String> = self
            .listings
            .iter()
            .filter_map(|listing| {
                let met: Vec<&str> = listing
                    .subtests
                    .intersection(failed)
                    .map(String::as_str)
                    .collect();
                (!met.is_empty()).then(|| format!("{} {}", met.join(", "), listing.said()))
            })
            .collect();
        format!("main quarantines {}", each.join(" and "))
    }

    /// Whether a failure in `failed`, the subtests its log says failed,
    /// blocks nothing: any failure when an entry holds the whole test, and
    /// otherwise one naming only subtests its entries hold, so a log naming
    /// none, as a build that never ran its tests gives, still blocks.
    pub fn excuses(&self, failed: &BTreeSet<String>) -> bool {
        self.listings
            .iter()
            .any(|listing| listing.subtests.is_empty())
            || (!failed.is_empty() && self.unlisted(failed).is_empty())
    }

    /// The subtests in `failed` no entry holds.
    pub fn unlisted<'failed>(&self, failed: &'failed BTreeSet<String>) -> Vec<&'failed str> {
        failed
            .iter()
            .filter(|subtest| {
                !self
                    .listings
                    .iter()
                    .any(|listing| listing.subtests.contains(*subtest))
            })
            .map(String::as_str)
            .collect()
    }
}

/// The subtest a line of a VM test's log says failed, as pytest says it:
/// `FAILED vm-pytest-x/x-vm-test.py::test_y - why`, or `ERROR` for one
/// that erred in a fixture, a parametrized case by its function's name.
/// Only pytest's own line counts, past what Nix puts before it, so a
/// guest's echoed `FAILED` names none. It is merge-net's `failed_on` in
/// subtests.rs, nix-offload's in changed/pytest.rs and run-subtests.py's,
/// copied, so the four change together.
pub fn failed_on(line: &str) -> Option<&str> {
    let said = pytests_own(line);
    let rest = said
        .strip_prefix("FAILED ")
        .or_else(|| said.strip_prefix("ERROR "))?;
    let (_, name) = rest.split_whitespace().next()?.rsplit_once("::")?;
    let name = name.split('[').next().unwrap_or(name);
    (name.starts_with("test_") && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .then_some(name)
}

/// What pytest wrote on one line of a build's log, past what Nix puts
/// before it: `vm-test-run-x> ` on a line, or spaces then `> ` on those
/// that follow it.
fn pytests_own(line: &str) -> &str {
    if let Some(rest) = line.trim_start().strip_prefix("> ") {
        return rest;
    }
    match line.split_once("> ") {
        Some((build, rest)) if !build.is_empty() && !build.contains(' ') => rest,
        _ => line,
    }
}

/// Run `command` to its end, passing on every line it says on stderr,
/// where a build's log comes, and gathering the subtests those lines say
/// failed, for `Held::excuses` to judge.
pub fn heard(command: &mut Command) -> io::Result<(ExitStatus, BTreeSet<String>)> {
    let mut child = command.stderr(Stdio::piped()).spawn()?;
    let mut failed = BTreeSet::new();
    if let Some(said) = child.stderr.take() {
        let mut here = io::stderr();
        for line in BufReader::new(said).split(b'\n').map_while(Result::ok) {
            let line = String::from_utf8_lossy(&line);
            let _ = writeln!(here, "{line}");
            failed.extend(failed_on(&line).map(str::to_owned));
        }
    }
    Ok((child.wait()?, failed))
}

/// The list as origin's main holds it in the repository at `root`. A
/// repository without one quarantines nothing; a list that doesn't read is
/// said so, and quarantines nothing either, so every failure still blocks.
pub fn on_main(root: &str, main: &str) -> Vec<Held> {
    let git = |arguments: &[&str]| {
        Command::new("git")
            .args(["-C", root])
            .args(arguments)
            .stderr(Stdio::null())
            .output()
            .ok()
            .filter(|shown| shown.status.success())
            .map(|shown| String::from_utf8_lossy(&shown.stdout).into_owned())
    };
    let Some(listed) = listed(&git, main) else {
        return Vec::new();
    };
    listed.and_then(|list| parse(&list)).unwrap_or_else(|why| {
        eprintln!("changed-checks: main's quarantine list doesn't read, so none is held: {why}");
        Vec::new()
    })
}

/// The list as `main` holds it, read with `git`, which gives what git
/// printed, kept where merge-net's `kept_at` decides: the folder's files
/// where it holds a test's file, and the one file only where it holds
/// none, so a main holding both is read once; a folder with no test's file
/// and no one file holds nothing. None where main has neither; why it
/// doesn't read where the one file doesn't show or one of the folder's
/// files is refused ([`held_in`]).
fn listed(git: &dyn Fn(&[&str]) -> Option<String>, main: &str) -> Option<Result<String, String>> {
    let folder = format!("{FOLDER}/");
    // One listing of both places, asked of the whole tree so a run from a
    // subfolder still finds them. Only a .json is a test's file: a stray
    // one, an editor's swap file or a .gitkeep, mustn't make the folder win.
    let listed = git(&["ls-tree", "--name-only", "--full-tree", main, LIST, &folder])?;
    let files: Vec<(&str, &str)> = listed
        .lines()
        .filter_map(|path| Some((path, path.strip_prefix(&folder)?)))
        .filter(|(_, name)| name.ends_with(".json"))
        .collect();
    if files.is_empty() {
        if listed.lines().any(|path| path == LIST) {
            let shown = git(&["show", &format!("{main}:{LIST}")]);
            return Some(shown.ok_or_else(|| format!("{LIST} doesn't show")));
        }
        // The folder with no test's file stands before its first and after
        // its last, so once the one file is gone it holds none.
        let folder_stands = listed.lines().any(|path| path.starts_with(&folder));
        return folder_stands.then(|| Ok("[]".to_owned()));
    }
    let mut list = Vec::new();
    for (path, name) in files {
        let held = git(&["show", &format!("{main}:{path}")])
            .ok_or_else(|| format!("{path} doesn't show"))
            .and_then(|text| held_in(name, &text));
        match held {
            Ok(entries) => list.extend(entries),
            Err(why) => return Some(Err(why)),
        }
    }
    Some(Ok(Value::Array(list).to_string()))
}

/// The entries the folder's file `name` holds, as `text` says them, or why
/// it's refused, as merge-net refuses it: a name other than `<test>.json`
/// for a test whose name neither is empty, starts with `.` nor holds `/`,
/// text that isn't a list, a list holding nothing, or an entry naming any
/// test but its file's, so a hand edit can't hide an entry.
fn held_in(name: &str, text: &str) -> Result<Vec<Value>, String> {
    let refused = |why: &str| format!("{FOLDER}/{name} {why}");
    let test = name
        .strip_suffix(".json")
        .filter(|test| !test.is_empty() && !test.starts_with('.') && !test.contains('/'))
        .ok_or_else(|| refused("isn't named for a test, <test>.json"))?;
    let entries: Vec<Value> =
        serde_json::from_str(text).map_err(|error| refused(&format!("isn't a list: {error}")))?;
    if entries.is_empty() {
        return Err(refused("holds no entry: a test taken off has no file"));
    }
    if let Some(other) = entries.iter().find(|entry| entry["test"] != test) {
        return Err(refused(&format!(
            "holds an entry for {}, not {test}",
            other["test"]
        )));
    }
    Ok(entries)
}

/// Read a quarantine list: entries with a test, a reason and an owner PR,
/// each test's entries gathered into one, in the order they're listed.
pub fn parse(listed: &str) -> Result<Vec<Held>, String> {
    let list: Value = serde_json::from_str(listed).map_err(|error| error.to_string())?;
    let entries = list.as_array().ok_or("it isn't a list")?;
    let mut held: Vec<Held> = Vec::new();
    for entry in entries {
        let test = entry["test"]
            .as_str()
            .ok_or_else(|| format!("an entry names no test: {entry}"))?;
        let listing = Listing {
            reason: entry["reason"]
                .as_str()
                .unwrap_or("no reason given")
                .to_owned(),
            owner: entry["owner_pr"].as_u64(),
            subtests: entry["subtests"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
        };
        match held.iter_mut().find(|held| held.test == test) {
            Some(earlier) => earlier.listings.push(listing),
            None => held.push(Held {
                test: test.to_owned(),
                listings: vec![listing],
            }),
        }
    }
    Ok(held)
}

/// The entry holding `check`, a test or one of its parts, such as its
/// gallery, `vm-a.gallery`, which fails as its test does.
pub fn find<'list>(list: &'list [Held], check: &str) -> Option<&'list Held> {
    let test = check.split('.').next().unwrap_or(check);
    list.iter().find(|held| held.test == test)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTED: &str = r#"[
      {"test": "vm-a", "reason": "failed then passed at abc", "owner_pr": 12, "commit": "abc"},
      {"test": "vm-b"}
    ]"#;

    fn failed(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    /// A git that shows `files`, by their paths, at any commit, and lists
    /// those under a folder asked for.
    fn shown<'a>(files: &'a [(&'a str, &'a str)]) -> impl Fn(&[&str]) -> Option<String> + 'a {
        move |arguments: &[&str]| match arguments {
            ["ls-tree", "--name-only", "--full-tree", _, asked @ ..] => Some(
                files
                    .iter()
                    .filter(|(path, _)| {
                        asked
                            .iter()
                            .any(|one| path == one || (one.ends_with('/') && path.starts_with(one)))
                    })
                    .map(|(path, _)| *path)
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            ["show", shown] => {
                let (_, path) = shown.split_once(':')?;
                files
                    .iter()
                    .find(|(kept, _)| kept == &path)
                    .map(|(_, text)| (*text).to_owned())
            }
            _ => None,
        }
    }

    fn tests_of(listed: Option<Result<String, String>>) -> Vec<String> {
        let list = parse(&listed.expect("nothing showed").expect("it was refused")).unwrap();
        list.into_iter().map(|held| held.test).collect()
    }

    #[test]
    fn the_folder_is_read_alone_wherever_main_has_it() {
        let old = (LIST, r#"[{"test": "vm-old"}]"#);
        let note = ("tools/merge-net/quarantine/README.md", "# The list");
        let a = (
            "tools/merge-net/quarantine/vm-a.json",
            r#"[{"test": "vm-a"}]"#,
        );
        let b = (
            "tools/merge-net/quarantine/vm-b.json",
            r#"[{"test": "vm-b", "owner_pr": 1, "subtests": ["test_x"]},
                {"test": "vm-b", "owner_pr": 2, "subtests": ["test_y"]}]"#,
        );
        let files = [old, note, a, b];
        assert_eq!(
            tests_of(listed(&shown(&files), "main")),
            ["vm-a", "vm-b"],
            "a main holding the folder and the one file wasn't read from the folder alone"
        );
        assert_eq!(
            tests_of(listed(&shown(&[old]), "main")),
            ["vm-old"],
            "a main without the folder wasn't read from the one file"
        );
        assert_eq!(
            tests_of(listed(&shown(&[old, note]), "main")),
            ["vm-old"],
            "a folder holding its note alone hid the one file"
        );
        assert_eq!(
            tests_of(listed(&shown(&[note]), "main")),
            Vec::<String>::new(),
            "a folder holding its note alone, the one file gone, didn't read as empty"
        );
        assert!(
            listed(&shown(&[]), "main").is_none(),
            "a main holding neither quarantined something"
        );
    }

    #[test]
    fn a_file_named_for_one_test_and_holding_another_is_refused() {
        let a = (
            "tools/merge-net/quarantine/vm-a.json",
            r#"[{"test": "vm-a"}]"#,
        );
        for (refused, why) in [
            (
                (
                    "tools/merge-net/quarantine/vm-b.json",
                    r#"[{"test": "vm-c"}]"#,
                ),
                "not vm-b",
            ),
            (
                ("tools/merge-net/quarantine/vm-b.json", "[]"),
                "holds no entry",
            ),
            (
                ("tools/merge-net/quarantine/vm-b.json", "{"),
                "isn't a list",
            ),
            (
                ("tools/merge-net/quarantine/.b.json", r#"[{"test": ".b"}]"#),
                "isn't named",
            ),
        ] {
            let files = [a, refused];
            let said = listed(&shown(&files), "main")
                .expect("nothing showed")
                .unwrap_err();
            assert!(
                said.starts_with(&format!("{} ", refused.0)) && said.contains(why),
                "{}: {said}",
                refused.0
            );
        }
        let stray = ("tools/merge-net/quarantine/vm-b", r#"[{"test": "vm-c"}]"#);
        assert_eq!(
            tests_of(listed(&shown(&[a, stray]), "main")),
            ["vm-a"],
            "a file that isn't a .json was read as a test's"
        );
        let old = (LIST, r#"[{"test": "vm-old"}]"#);
        let note = ("tools/merge-net/quarantine/README.md", "# The list");
        let files = [old, note];
        let listing = shown(&files);
        let unshown = |arguments: &[&str]| match arguments {
            ["show", _] => None,
            _ => listing(arguments),
        };
        assert!(
            listed(&unshown, "main").expect("nothing listed").is_err(),
            "the one file listed but not shown read as a list holding nothing"
        );
        assert!(
            listed(&shown(&[]), "main").is_none(),
            "a main holding neither read as a list"
        );
    }

    #[test]
    fn a_list_gives_each_test_its_reason_and_owner() {
        let list = parse(LISTED).expect("it reads");
        assert_eq!(
            list[0],
            Held {
                test: "vm-a".to_owned(),
                listings: vec![Listing {
                    reason: "failed then passed at abc".to_owned(),
                    owner: Some(12),
                    subtests: BTreeSet::new(),
                }],
            }
        );
        assert_eq!(
            list[0].said(&failed(&[])),
            "main quarantines it (failed then passed at abc; #12 owns it)"
        );
        assert_eq!(
            list[1].said(&failed(&[])),
            "main quarantines it (no reason given)"
        );
        assert_eq!(
            parse("[]").expect("it reads"),
            [] as [crate::quarantine::Held; 0]
        );
    }

    #[test]
    fn an_entry_naming_subtests_excuses_only_a_failure_in_them() {
        let list =
            parse(r#"[{"test": "vm-a", "subtests": ["test_p", "test_q"]}, {"test": "vm-b"}]"#)
                .expect("it reads");
        assert!(
            list[0].excuses(&failed(&["test_q"])),
            "a listed subtest blocked"
        );
        assert!(
            !list[0].excuses(&failed(&["test_q", "test_r"])),
            "an unlisted subtest was excused"
        );
        assert!(
            !list[0].excuses(&failed(&[])),
            "a log naming no subtest was excused"
        );
        assert!(
            list[1].excuses(&failed(&[])),
            "a whole entry didn't excuse a failure"
        );
        assert!(
            list[1].excuses(&failed(&["test_r"])),
            "a whole entry didn't excuse a subtest"
        );
    }

    #[test]
    fn a_tests_entries_are_read_together_each_failure_said_with_its_owner() {
        let list = parse(
            r#"[{"test": "vm-a", "reason": "r1", "owner_pr": 1, "subtests": ["test_p"]},
                {"test": "vm-b", "subtests": ["test_p"]},
                {"test": "vm-a", "reason": "r2", "owner_pr": 2, "subtests": ["test_q"]}]"#,
        )
        .expect("it reads");
        assert_eq!(list.len(), 2, "vm-a's two entries weren't read as one test");
        let held = find(&list, "vm-a").expect("vm-a is held");
        assert!(
            held.excuses(&failed(&["test_p", "test_q"])),
            "a failure in subtests two owners hold blocked"
        );
        assert_eq!(
            held.said(&failed(&["test_q"])),
            "main quarantines test_q (r2; #2 owns it)",
            "a failure wasn't said with its own owner alone"
        );
        assert_eq!(
            held.said(&failed(&["test_p", "test_q"])),
            "main quarantines test_p (r1; #1 owns it) and test_q (r2; #2 owns it)"
        );
        assert_eq!(held.unlisted(&failed(&["test_q", "test_r"])), ["test_r"]);
        let whole =
            parse(r#"[{"test": "vm-a", "subtests": ["test_p"]}, {"test": "vm-a", "reason": "r"}]"#)
                .expect("it reads");
        assert!(
            whole[0].excuses(&failed(&[])),
            "an entry holding the whole test didn't excuse every failure"
        );
    }

    #[test]
    fn a_failed_subtest_is_read_from_its_line_of_the_log() {
        let line = "vm-test-run-x> FAILED vm-pytest-x/x-vm-test.py::test_y[2] - AssertionError";
        assert_eq!(
            failed_on(line),
            Some("test_y"),
            "a parametrized case wasn't named"
        );
        assert_eq!(
            failed_on("vm-test-run-x> 1 passed"),
            None,
            "a passing line named one"
        );
        assert_eq!(
            failed_on("FAILED x.py::helper - e"),
            None,
            "a non-test was named"
        );
        assert_eq!(
            failed_on("       > ERROR vm-pytest-x/x-vm-test.py::test_z - Timeout"),
            Some("test_z"),
            "a subtest that erred in a fixture wasn't named"
        );
        assert_eq!(
            failed_on("vm-test-run-x> machine # FAILED x-vm-test.py::test_w - echoed"),
            None,
            "a guest's echoed failure was named"
        );
    }

    #[test]
    fn a_build_is_heard_line_by_line_for_the_subtests_it_failed() {
        let (ended, failed) = heard(Command::new("sh").args([
            "-c",
            "echo 'FAILED a.py::test_p - e' >&2; echo 'fine' >&2; exit 3",
        ]))
        .expect("it ran");
        assert_eq!(ended.code(), Some(3), "its status wasn't kept");
        assert_eq!(
            failed,
            BTreeSet::from(["test_p".to_owned()]),
            "its failed subtest wasn't gathered"
        );
    }

    #[test]
    fn a_list_that_isnt_one_is_refused() {
        for (listed, why) in [
            ("{}", "an object was read as the list"),
            (r#"[{"reason": "r"}]"#, "an entry naming no test was read"),
            ("not json", "text that isn't JSON was read"),
        ] {
            let read = parse(listed);
            assert!(read.is_err(), "{why}: {read:?}");
        }
    }

    #[test]
    fn a_test_is_held_by_its_name_and_its_parts_with_it() {
        let list = parse(LISTED).expect("it reads");
        assert_eq!(
            find(&list, "vm-a").map(|held| held.listings[0].owner),
            Some(Some(12))
        );
        assert!(
            find(&list, "vm-a.gallery").is_some(),
            "a part of a held test wasn't held"
        );
        assert_eq!(
            find(&list, "vm-ab"),
            None,
            "a test whose name only begins with a held one's was held"
        );
        assert_eq!(find(&list, "vm-c"), None, "a test not listed was held");
    }
}
