//! What the quarantine list excuses: a whole test, or only the subtests
//! its entry names. On 12 November eleven launcher tests sat on the list
//! whole, some for two days after their owners' fixes merged, and merges
//! broke six of them in other subtests meanwhile: the net ran each twice,
//! saw them fail, and said every head passed. An entry naming `subtests`
//! excuses a failed run only when every subtest that failed in it is one
//! of them, so a new failure in the same test is searched for and
//! reverted like any other. An entry naming none excuses the whole test,
//! as every entry did before.
//!
//! A test may have several entries, one for each time the net listed it,
//! each owned by the PR that broke what it lists. On 13 November #4054
//! filed three subtests #4004 broke into vm-desktop-captures' entry, owned
//! by #3737, so the net named one owner and wrote another, and #3737 taking
//! its own subtests off would have taken #4004's with them. Each listing
//! now adds an entry of its own for the subtests not yet held, and a test's
//! entries are read together. A reader not yet built with this reads only
//! a test's first entry, so it excuses less, never more.

use std::collections::BTreeSet;

use serde_json::{Value, json};

/// The tests `list` excuses whole: those whose entries name no subtests.
#[must_use]
pub fn whole(list: &Value) -> Vec<String> {
    entries(list)
        .filter(|entry| named(entry).is_empty())
        .filter_map(|entry| entry["test"].as_str().map(str::to_owned))
        .collect()
}

/// Every test `list` has an entry for, whole or by its subtests.
#[must_use]
pub fn tests(list: &Value) -> BTreeSet<String> {
    entries(list)
        .filter_map(|entry| entry["test"].as_str().map(str::to_owned))
        .collect()
}

/// The subtests `list`'s entries for `test` name between them, none when
/// it lists the test only whole or not at all.
#[must_use]
pub fn subtests_of(list: &Value, test: &str) -> BTreeSet<String> {
    entries(list)
        .filter(|entry| entry["test"] == test)
        .flat_map(named)
        .collect()
}

/// Whether a failed run whose log names `failing` is excused by an entry
/// naming `listed`: every subtest that failed is listed. A run naming no
/// failed subtest, as when it timed out or didn't build, is excused by
/// nothing, since what broke in it can't be told.
#[must_use]
pub fn excuses(listed: &BTreeSet<String>, failing: &BTreeSet<String>) -> bool {
    !failing.is_empty() && failing.is_subset(listed)
}

/// Whether `list` still holds what failed in `test`: the whole test, or,
/// where `failing` names subtests, every one of them between its entries.
/// A failure naming none is held by any entry for the test, as every
/// entry held a whole test before entries named subtests.
#[must_use]
pub fn covers(list: &Value, test: &str, failing: &BTreeSet<String>) -> bool {
    if whole(list).iter().any(|held| held == test) {
        return true;
    }
    if failing.is_empty() {
        return entries(list).any(|entry| entry["test"] == test);
    }
    failing.is_subset(&subtests_of(list, test))
}

/// List `test` in `entries` with `fields`, its owner and reason among
/// them, excusing `subtests` of it, or the whole test when none are named.
/// A test already listed gets an entry of its own for the subtests not
/// held yet, leaving every other owner's entry as it was; one listed whole
/// stays whole, and one listed by its subtests isn't listed whole. An
/// entry is `due` off the list two days after its `at`, unless `fields`
/// name a date, and is [`UNOWNED`] unless they name the session that owns
/// it. Gives whether the list changed.
pub fn list(
    entries: &mut Vec<Value>,
    test: &str,
    subtests: &BTreeSet<String>,
    fields: Value,
) -> bool {
    let earlier: Vec<&Value> = entries
        .iter()
        .filter(|entry| entry["test"] == test)
        .collect();
    let fresh: BTreeSet<String> = if earlier.is_empty() {
        subtests.clone()
    } else if earlier.iter().any(|entry| named(entry).is_empty()) || subtests.is_empty() {
        return false;
    } else {
        let held: BTreeSet<String> = earlier.into_iter().flat_map(named).collect();
        let fresh: BTreeSet<String> = subtests.difference(&held).cloned().collect();
        if fresh.is_empty() {
            return false;
        }
        fresh
    };
    let mut entry = fields;
    if entry.get("due").is_none()
        && let Some(at) = entry["at"].as_u64()
    {
        entry["due"] = json!(date(at + DUE_AFTER));
    }
    if entry.get("owner_session").is_none() {
        entry["owner_session"] = json!(UNOWNED);
    }
    entry["test"] = json!(test);
    if !fresh.is_empty() {
        entry["subtests"] = json!(fresh);
    }
    entries.push(entry);
    true
}

/// Who owns an entry no session has taken yet: the orchestrator, which
/// gives it to the session whose area it's in. The net knows only the PR
/// that met the failure, and that PR's session has often ended: on 16
/// November 11 entries fell due naming merged PRs with no session behind
/// any.
pub const UNOWNED: &str = "orchestrator";

/// How long after it's listed an entry is due off the list, for its owner
/// to fix it forward: past it, the hourly loop counts the entry as a slip.
/// On 14 November 44 entries named no date, so all counted as slips.
const DUE_AFTER: u64 = 2 * 86_400;

/// The day `at`, seconds since 1970, falls on in UTC, as `2026-11-16`:
/// Howard Hinnant's days-to-civil, over eras of 400 years from 1 March of
/// the year 0.
#[must_use]
pub fn date(at: u64) -> String {
    let days = at / 86_400 + 719_468;
    let era = days / 146_097;
    let in_era = days % 146_097;
    let years = (in_era - in_era / 1460 + in_era / 36_524 - in_era / 146_096) / 365;
    let in_year = in_era - (365 * years + years / 4 - years / 100);
    let shifted = (5 * in_year + 2) / 153;
    let day = in_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = years + era * 400 + u64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Where the list lives as a file for each test, `<test>.json`, holding
/// that test's entries alone. In the 14 days to 30 November the one file
/// moved in 121 of main's merges, the net's own quarantines among them, so
/// a change taking its test off often met another's listing and went back
/// for a rebase and a fresh round. Two changes to different tests' files
/// now never meet.
pub const FOLDER: &str = "tools/merge-net/quarantine";

/// Whether `path` holds any of the list: a .json directly in the folder,
/// the only files read, or the one file it was before.
#[must_use]
pub fn holds_list(path: &str) -> bool {
    path == crate::world::QUARANTINE
        || path
            .strip_prefix(FOLDER)
            .and_then(|rest| rest.strip_prefix('/'))
            .is_some_and(|name| name.ends_with(".json") && !name.contains('/'))
}

/// Where a commit keeps the list, which its readers and the net's writer
/// both go by, so none reads it from one place while another writes it to
/// another.
#[derive(Debug, PartialEq, Eq)]
pub enum Kept {
    /// The folder's test files, by path: once it holds a .json, only those.
    Folder(Vec<String>),
    /// The one file, while the folder holds no test's file.
    File,
    /// The folder with no test's file and no one file: a list holding none,
    /// as before its first test's file once the one file is gone, or after
    /// its last.
    Empty,
    /// Neither the folder nor the one file.
    Neither,
}

/// Where `commit` keeps the list, from one listing of both places, asked of
/// the whole tree so a reader started in a subfolder still finds it. Only a
/// .json is a test's file: a stray one, an editor's swap file or a
/// .gitkeep, mustn't make the folder win over the one file.
///
/// Other tools read the list without merge-net, each by a copy of this
/// rule and of [`held_in`]'s refusals, so a change to either is made in all
/// of them: changed-checks' quarantine.rs, nix-offload's changed.rs, the
/// hour's quarantine.rs in cadence and run-subtests.py read it, and the
/// check `the-quarantine-holds-one-test-a-file` holds commits to it.
/// Paths alone are told apart as the list's by nix-offload's replay.rs,
/// crate-reach's lib.rs and code-health's measure.rs.
///
/// # Errors
///
/// Where git can't list the tree.
pub fn kept_at(
    git: &dyn Fn(&[&str]) -> Result<String, String>,
    commit: &str,
) -> Result<Kept, String> {
    let folder = format!("{FOLDER}/");
    let asked = ["ls-tree", "--name-only", "--full-tree", commit];
    let listed = git(&[&asked[..], &[crate::world::QUARANTINE, &folder]].concat())?;
    let files: Vec<String> = listed
        .lines()
        .filter(|path| {
            path.strip_prefix(&folder)
                .is_some_and(|name| name.ends_with(".json"))
        })
        .map(str::to_owned)
        .collect();
    Ok(if !files.is_empty() {
        Kept::Folder(files)
    } else if listed.lines().any(|path| path == crate::world::QUARANTINE) {
        Kept::File
    } else if listed.lines().any(|path| path.starts_with(&folder)) {
        Kept::Empty
    } else {
        Kept::Neither
    })
}

/// The list as `commit` holds it, read with `git`, which gives what git
/// printed, from where [`kept_at`] says it's kept: the folder's files where
/// the folder holds a test's file, and the one file only where it holds
/// none, so a commit holding both is read once. A reader built before the
/// folder reads the one file alone, which is why it stays on main until
/// every reader is this one. Gives why it doesn't read where one of the
/// folder's files is refused ([`held_in`]), as a list that didn't parse
/// did: a hand edit can't hide an entry under another test's name.
///
/// # Errors
///
/// Where git can't show the list, the commit holds none, or a file of it is
/// refused.
pub fn at(git: &dyn Fn(&[&str]) -> Result<String, String>, commit: &str) -> Result<Value, String> {
    match kept_at(git, commit)? {
        Kept::Folder(files) => {
            let mut list = Vec::new();
            for path in files {
                let text = git(&["show", &format!("{commit}:{path}")])?;
                let name = path.strip_prefix(&format!("{FOLDER}/")).unwrap_or(&path);
                list.extend(held_in(name, &text)?);
            }
            Ok(Value::Array(list))
        }
        Kept::File => {
            let text = git(&["show", &format!("{commit}:{}", crate::world::QUARANTINE)])?;
            serde_json::from_str(&text)
                .map_err(|error| format!("{} isn't a list: {error}", crate::world::QUARANTINE))
        }
        Kept::Empty => Ok(Value::Array(Vec::new())),
        Kept::Neither => Err(format!(
            "{commit} holds neither {} nor {FOLDER}/",
            crate::world::QUARANTINE
        )),
    }
}

/// The entries the folder's file `name` holds, as `text` says them, or why
/// it's refused: a name other than `<test>.json`, text that isn't a list,
/// a list holding nothing, which a test taken off leaves as no file, or an
/// entry naming any test but its file's.
///
/// # Errors
///
/// Where the file is refused, naming it and why.
pub fn held_in(name: &str, text: &str) -> Result<Vec<Value>, String> {
    let refused = |why: String| format!("{FOLDER}/{name} {why}");
    let test =
        test_of(name).ok_or_else(|| refused("isn't named for a test, <test>.json".into()))?;
    let entries: Vec<Value> =
        serde_json::from_str(text).map_err(|error| refused(format!("isn't a list: {error}")))?;
    if entries.is_empty() {
        return Err(refused(
            "holds no entry: a test taken off has no file".into(),
        ));
    }
    if let Some(other) = entries.iter().find(|entry| entry["test"] != test) {
        return Err(refused(format!(
            "holds an entry for {}, not {test}",
            other["test"]
        )));
    }
    Ok(entries)
}

/// The test the folder's file `name` is for, or none when it isn't named
/// `<test>.json` for a test that may have a file: one whose name is empty,
/// starts with `.`, which git and `ls` hide, or holds `/`, which would put
/// it in a folder of its own.
#[must_use]
pub fn test_of(name: &str) -> Option<&str> {
    let test = name.strip_suffix(".json")?;
    (!test.is_empty() && !test.starts_with('.') && !test.contains('/')).then_some(test)
}

fn entries(list: &Value) -> impl Iterator<Item = &Value> {
    list.as_array().into_iter().flatten()
}

fn named(entry: &Value) -> BTreeSet<String> {
    entry["subtests"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|subtest| subtest.as_str().map(str::to_owned))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(names: &str) -> BTreeSet<String> {
        names.split_whitespace().map(str::to_owned).collect()
    }

    fn sample() -> Value {
        json!([
            {"test": "vm-a"},
            {"test": "vm-b", "subtests": ["test_x", "test_y"]},
        ])
    }

    #[test]
    fn only_entries_naming_no_subtests_excuse_a_whole_test() {
        assert_eq!(
            whole(&sample()),
            ["vm-a"],
            "vm-b names subtests, so isn't whole"
        );
        assert!(
            whole(&json!({})).is_empty(),
            "a list that isn't one excuses nothing"
        );
    }

    #[test]
    fn an_entry_gives_the_subtests_it_names() {
        assert_eq!(subtests_of(&sample(), "vm-b"), set("test_x test_y"));
        assert!(
            subtests_of(&sample(), "vm-a").is_empty(),
            "vm-a is listed whole"
        );
        assert!(
            subtests_of(&sample(), "vm-c").is_empty(),
            "vm-c isn't listed"
        );
    }

    #[test]
    fn a_run_is_excused_only_when_every_failed_subtest_is_listed() {
        let listed = set("test_x test_y");
        assert!(excuses(&listed, &set("test_x")), "test_x alone is listed");
        assert!(
            !excuses(&listed, &set("test_x test_z")),
            "test_z isn't listed"
        );
        assert!(
            !excuses(&listed, &set("")),
            "a run naming no failure can't be excused"
        );
    }

    #[test]
    fn a_list_covers_a_failure_only_while_it_holds_every_failed_subtest() {
        let list = json!([
            {"test": "vm-a"},
            {"test": "vm-b", "owner_pr": 1, "subtests": ["test_x"]},
            {"test": "vm-b", "owner_pr": 2, "subtests": ["test_y"]},
        ]);
        assert!(
            covers(&list, "vm-a", &set("test_q")),
            "vm-a is listed whole"
        );
        assert!(
            covers(&list, "vm-b", &set("test_x test_y")),
            "vm-b's two entries hold both its failures between them"
        );
        assert!(
            !covers(&list, "vm-b", &set("test_x test_z")),
            "test_z isn't held"
        );
        assert!(
            covers(&list, "vm-b", &set("")),
            "a failure naming no subtest is held by any entry for its test"
        );
        assert!(!covers(&list, "vm-c", &set("")), "vm-c isn't listed");
    }

    #[test]
    fn a_tests_entries_give_every_subtest_they_name_between_them() {
        let list = json!([
            {"test": "vm-b", "owner_pr": 1, "subtests": ["test_x"]},
            {"test": "vm-c", "subtests": ["test_q"]},
            {"test": "vm-b", "owner_pr": 2, "subtests": ["test_y"]},
        ]);
        assert_eq!(
            subtests_of(&list, "vm-b"),
            set("test_x test_y"),
            "a second owner's entry for vm-b wasn't read"
        );
        assert!(
            whole(&list).is_empty(),
            "an entry naming subtests read as whole"
        );
    }

    #[test]
    fn listing_adds_an_entry_for_what_isnt_held_yet() {
        let mut entries = sample().as_array().unwrap().clone();
        assert!(
            list(&mut entries, "vm-c", &set("test_q"), json!({"owner_pr": 3})),
            "a test not listed wasn't added"
        );
        assert_eq!(
            entries[2],
            json!({
                "test": "vm-c", "owner_pr": 3, "owner_session": UNOWNED, "subtests": ["test_q"]
            }),
            "a new entry wasn't listed whole, owned by the orchestrator"
        );
        assert!(
            list(
                &mut entries,
                "vm-b",
                &set("test_y test_z"),
                json!({"owner_pr": 4})
            ),
            "a new subtest of a listed test wasn't listed"
        );
        assert_eq!(
            entries.get(3),
            Some(&json!({
                "test": "vm-b", "owner_pr": 4, "owner_session": UNOWNED, "subtests": ["test_z"]
            })),
            "a new subtest wasn't listed under its own owner, alone"
        );
        assert_eq!(
            entries[1],
            json!({"test": "vm-b", "subtests": ["test_x", "test_y"]}),
            "the first owner's entry changed"
        );
        assert_eq!(
            subtests_of(&json!(entries), "vm-b"),
            set("test_x test_y test_z")
        );
        assert!(
            !list(&mut entries, "vm-b", &set("test_x test_z"), json!({})),
            "test_x and test_z are listed"
        );
        assert!(
            !list(&mut entries, "vm-a", &set("test_q"), json!({})),
            "vm-a stays whole"
        );
        assert!(
            list(&mut entries, "vm-d", &set(""), json!({})),
            "a test with no failed subtest named wasn't added"
        );
        assert!(
            whole(&json!(entries)).contains(&"vm-d".to_owned()),
            "vm-d is listed whole"
        );
        assert_eq!(
            entries.len(),
            5,
            "a listing that changed nothing added an entry"
        );
    }

    #[test]
    fn a_listing_no_session_owns_goes_to_the_orchestrator() {
        // On 16 November 11 entries fell due naming only merged PRs, with
        // no session behind any, so the orchestrator had to share them out.
        let mut entries = Vec::new();
        assert!(
            list(&mut entries, "vm-c", &set("test_q"), json!({"owner_pr": 3})),
            "vm-c wasn't listed"
        );
        assert_eq!(
            entries[0]["owner_session"], "orchestrator",
            "an entry no session owns wasn't the orchestrator's to share out"
        );
        let owned = json!({"owner_pr": 4, "owner_session": "S"});
        assert!(
            list(&mut entries, "vm-d", &set(""), owned),
            "vm-d wasn't listed"
        );
        assert_eq!(
            entries[1]["owner_session"], "S",
            "a session that owns an entry was replaced"
        );
    }

    #[test]
    fn a_listing_is_due_off_the_list_two_days_on() {
        let mut entries = Vec::new();
        // 14 November 2026, 23:30 UTC.
        let at = json!({"owner_pr": 3, "at": 1_794_699_000});
        assert!(
            list(&mut entries, "vm-c", &set("test_q"), at),
            "vm-c wasn't listed"
        );
        assert_eq!(
            entries[0]["due"], "2026-11-16",
            "an entry wasn't due two days after it was listed"
        );
        let given = json!({"owner_pr": 4, "at": 1_794_699_000, "due": "2026-11-15"});
        assert!(
            list(&mut entries, "vm-d", &set(""), given),
            "vm-d wasn't listed"
        );
        assert_eq!(
            entries[1]["due"], "2026-11-15",
            "a date its owner gave was replaced"
        );
        assert_eq!(
            date(951_782_400),
            "2000-02-29",
            "a leap day was dated wrong"
        );
    }

    /// A git that shows `files`, by their paths under the repository, at
    /// any commit, and lists each asked for over the whole tree: a file by
    /// its path, a folder, its path ending `/`, by what it holds. Asked
    /// without `--full-tree`, it refuses, as a reader in a subfolder would
    /// find nothing.
    fn shown(files: &[(&str, &str)]) -> impl Fn(&[&str]) -> Result<String, String> {
        let files: Vec<(String, String)> = files
            .iter()
            .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
            .collect();
        move |arguments: &[&str]| match arguments {
            ["ls-tree", "--name-only", "--full-tree", _, asked @ ..] => Ok(files
                .iter()
                .filter(|(path, _)| {
                    asked
                        .iter()
                        .any(|one| path == one || (one.ends_with('/') && path.starts_with(one)))
                })
                .map(|(path, _)| path.as_str())
                .collect::<Vec<_>>()
                .join("\n")),
            ["show", shown] => {
                let (_, path) = shown.split_once(':').ok_or("no path")?;
                files
                    .iter()
                    .find(|(kept, _)| kept == path)
                    .map(|(_, text)| text.clone())
                    .ok_or_else(|| format!("{path} isn't there"))
            }
            _ => Err(format!("git {} wasn't expected", arguments.join(" "))),
        }
    }

    #[test]
    fn the_folder_is_read_alone_wherever_it_is() {
        let old = (crate::world::QUARANTINE, r#"[{"test": "vm-old"}]"#);
        let note = ("tools/merge-net/quarantine/README.md", "# The list");
        let a = (
            "tools/merge-net/quarantine/vm-a.json",
            r#"[{"test": "vm-a"}]"#,
        );
        let b = (
            "tools/merge-net/quarantine/vm-b.json",
            r#"[{"test": "vm-b", "subtests": ["test_x"]}, {"test": "vm-b"}]"#,
        );
        let both = at(&shown(&[old, note, a, b]), "main").unwrap();
        assert_eq!(
            tests(&both),
            set("vm-a vm-b"),
            "a commit holding the folder and the one file wasn't read from the folder alone"
        );
        assert_eq!(entries(&both).count(), 3, "a file's entries were dropped");
        assert_eq!(
            tests(&at(&shown(&[old]), "main").unwrap()),
            set("vm-old"),
            "a commit without the folder wasn't read from the one file"
        );
        assert_eq!(
            tests(&at(&shown(&[old, note]), "main").unwrap()),
            set("vm-old"),
            "a folder holding its note alone hid the one file"
        );
        assert_eq!(
            entries(&at(&shown(&[note]), "main").unwrap()).count(),
            0,
            "a folder holding its note alone, the one file gone, didn't read as empty"
        );
        let stray = ("tools/merge-net/quarantine/.gitkeep", "");
        assert_eq!(
            tests(&at(&shown(&[old, note, stray]), "main").unwrap()),
            set("vm-old"),
            "a stray file that isn't a test's made the folder win over the one file"
        );
        let broken = ("tools/merge-net/quarantine/vm-b.json", "{");
        assert!(
            at(&shown(&[old, broken]), "main").is_err(),
            "a test's file that doesn't parse read as no entry"
        );
        assert!(
            at(&shown(&[]), "main").is_err(),
            "a commit holding neither read as a list holding nothing"
        );
        let kept = [old, note];
        let listed = shown(&kept);
        let unshown = |arguments: &[&str]| match arguments {
            ["show", _] => Err("git show failed".to_owned()),
            _ => listed(arguments),
        };
        assert!(
            at(&unshown, "main").is_err(),
            "the one file listed but not shown read as a list holding nothing"
        );
        assert_eq!(kept_at(&shown(&[note, stray]), "main"), Ok(Kept::Empty));
        assert_eq!(kept_at(&shown(&[old, stray]), "main"), Ok(Kept::File));
        assert_eq!(kept_at(&shown(&[stray]), "main"), Ok(Kept::Empty));
        assert_eq!(kept_at(&shown(&[]), "main"), Ok(Kept::Neither));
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
                "holds an entry for \"vm-c\", not vm-b",
            ),
            (
                (
                    "tools/merge-net/quarantine/vm-b.json",
                    r#"[{"test": "vm-b"}, {"subtests": ["test_x"]}]"#,
                ),
                "holds an entry for null, not vm-b",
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
                (
                    "tools/merge-net/quarantine/.vm-b.json",
                    r#"[{"test": ".vm-b"}]"#,
                ),
                "isn't named for a test",
            ),
        ] {
            let said = at(&shown(&[a, refused]), "main").unwrap_err();
            assert!(
                said.starts_with(&format!("{} ", refused.0)) && said.contains(why),
                "{}: {said}",
                refused.0
            );
        }
        assert_eq!(test_of("vm-a.json"), Some("vm-a"));
        for name in ["a/b.json", ".json", "vm-a"] {
            assert_eq!(test_of(name), None, "{name} was taken as a test's file");
        }
    }

    #[test]
    fn only_the_lists_own_files_hold_it() {
        for path in [
            "tools/merge-net/quarantine.json",
            "tools/merge-net/quarantine/vm-a.json",
        ] {
            assert!(holds_list(path), "{path} wasn't taken as the list's");
        }
        for path in [
            "tools/merge-net/quarantine/README.md",
            "tools/merge-net/quarantine/.gitkeep",
            "tools/merge-net/quarantine/vm-a.json.swp",
            "tools/merge-net/quarantine",
            "tools/merge-net/quarantined.json",
            "tools/merge-net/src/quarantine.rs",
        ] {
            assert!(!holds_list(path), "{path} was taken as the list's");
        }
    }
}
