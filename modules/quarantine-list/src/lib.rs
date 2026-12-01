//! Where merge-net's quarantine list lives on a commit, and how it reads.
//!
//! The list was one file, [`FILE`], which commits before the move still
//! keep and which moved in 121 of main's merges in the 14 days to 30
//! November, so a change taking its test off often met another's listing
//! and went back for a rebase and a fresh round. It moves to a folder holding a file for each test,
//! `<test>.json`, holding that test's entries alone, so two changes to
//! different tests' files never meet.
//!
//! Every reader decides where a commit keeps it the same way, from one
//! listing of both places over the whole tree ([`kept_at`]): the folder's
//! files once it holds a test's file, and the one file only while it holds
//! none, so a commit holding both is read once. A file the rule refuses
//! leaves the whole list unread ([`read`]), as the one file broken did,
//! rather than read short: a hand edit can't hide an entry under another
//! test's name.
//!
//! merge-net, changed-checks, nix-offload and cadence's hour read it
//! through here, and the check `the-quarantine-holds-one-test-a-file` holds
//! commits to it with a program built on it, `quarantine-holds`, so the
//! check and the readers parse with one parser. run-subtests, written in
//! Python, reads it with another, `quarantine-at`, so no copy of the rule
//! or the parser is kept anywhere else. Both are commands on the terminal
//! kit, so they're a crate of their own (programs/), and the readers take
//! `serde_json` alone from here.

use serde_json::Value;

pub mod holds;

/// The one file the list was.
pub const FILE: &str = "tools/merge-net/quarantine.json";

/// The folder holding a file for each test.
pub const FOLDER: &str = "tools/merge-net/quarantine";

/// What judges the list: this folder, which holds its rule and, under
/// programs/, the check's program, and the file defining `the-quarantine-holds-one-test-a-file`,
/// which hands the program the list. A folder ends with a slash.
pub const JUDGES: [&str; 2] = ["modules/quarantine-list/", "tools/merge-net/checks.nix"];

/// A file of the list one side holds that the other side judges anew: the
/// first of `moved`, files main moved, holding the list, when `change`
/// touches what judges it, or else the first of `change` holding it when
/// `moved` does. No crate's build reads the list, so a gate counts a list
/// file as reaching none of the other side; but a list file was judged by
/// the rule its side saw, and must be again where the other side changed
/// that rule.
#[must_use]
pub fn judged_anew<'files>(
    change: &'files [String],
    moved: &'files [String],
) -> Option<&'files String> {
    let judges = |file: &str| {
        JUDGES.iter().any(|judge| {
            judge.strip_suffix('/').map_or(file == *judge, |folder| {
                file.strip_prefix(folder)
                    .is_some_and(|rest| rest.starts_with('/'))
            })
        })
    };
    let anew = |judging: &[String], judged: &'files [String]| {
        judging
            .iter()
            .any(|file| judges(file))
            .then(|| judged.iter().find(|file| holds_list(file)))
            .flatten()
    };
    anew(change, moved).or_else(|| anew(moved, change))
}

/// What git printed for the arguments it was given, or why it failed.
pub type Git<'git> = &'git dyn Fn(&[&str]) -> Result<String, String>;

/// Whether `path` holds any of the list: a .json directly in the folder,
/// the only files read, or the one file it was before.
#[must_use]
pub fn holds_list(path: &str) -> bool {
    path == FILE
        || path
            .strip_prefix(FOLDER)
            .and_then(|rest| rest.strip_prefix('/'))
            .is_some_and(|name| is_test_file(name) && !name.contains('/'))
}

/// Where a commit keeps the list, which its readers and the net's writer
/// all go by, so none reads it from one place while another writes it to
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
/// the whole tree so a reader started in a subfolder still finds it, and
/// with `-z`, so a name is read as it is, never as `core.quotePath` quotes
/// it. Only a .json is a test's file: a stray one, an editor's swap file or
/// a .gitkeep, mustn't make the folder win over the one file.
///
/// # Errors
///
/// Where git can't list the tree.
pub fn kept_at(git: Git, commit: &str) -> Result<Kept, String> {
    let folder = format!("{FOLDER}/");
    let asked = ["ls-tree", "-z", "--name-only", "--full-tree", commit];
    let listed = git(&[&asked[..], &[FILE, &folder]].concat())?;
    let paths: Vec<&str> = listed.split('\0').filter(|path| !path.is_empty()).collect();
    let files: Vec<String> = paths
        .iter()
        .filter(|path| path.strip_prefix(&folder).is_some_and(is_test_file))
        .map(|path| (*path).to_owned())
        .collect();
    Ok(if !files.is_empty() {
        Kept::Folder(files)
    } else if paths.contains(&FILE) {
        Kept::File
    } else if paths.iter().any(|path| path.starts_with(&folder)) {
        Kept::Empty
    } else {
        Kept::Neither
    })
}

/// The list's entries as `commit` holds them, from where [`kept_at`] says
/// it's kept, or none where the commit holds neither place.
///
/// # Errors
///
/// Where git can't list the tree or show a file of the list, the one file
/// isn't a list, or one of the folder's files is refused ([`held_in`]).
pub fn read(git: Git, commit: &str) -> Result<Option<Vec<Value>>, String> {
    let shown = |path: &str| {
        git(&["show", &format!("{commit}:{path}")])
            .map_err(|why| format!("{path} doesn't show: {why}"))
    };
    match kept_at(git, commit)? {
        Kept::Folder(files) => {
            let mut entries = Vec::new();
            for path in files {
                let name = path.strip_prefix(&format!("{FOLDER}/")).unwrap_or(&path);
                entries.extend(held_in(name, &shown(&path)?)?);
            }
            Ok(Some(entries))
        }
        Kept::File => serde_json::from_str(&shown(FILE)?)
            .map(Some)
            .map_err(|error| format!("{FILE} isn't a list: {error}")),
        Kept::Empty => Ok(Some(Vec::new())),
        Kept::Neither => Ok(None),
    }
}

/// The entries the folder's file `name` holds, as `body` says them, or why
/// it's refused: a name other than `<test>.json` ([`test_of`]), text that
/// isn't a list, a list holding nothing, which a test taken off leaves as
/// no file, or an entry naming any test but its file's.
///
/// # Errors
///
/// Where the file is refused, naming it and why.
pub fn held_in(name: &str, body: &str) -> Result<Vec<Value>, String> {
    let refused = |why: String| format!("{FOLDER}/{name} {why}");
    let test =
        test_of(name).ok_or_else(|| refused("isn't named for a test, <test>.json".into()))?;
    let entries: Vec<Value> =
        serde_json::from_str(body).map_err(|error| refused(format!("isn't a list: {error}")))?;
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
/// `<test>.json` for a test that may have a file: one named in plain ASCII
/// letters, digits, `.`, `_` and `-`, starting with a letter or digit. A
/// name starting with `.` is one git and `ls` hide, one holding `/` would
/// be a folder of its own, and one git would quote or a shell split is one
/// a person can't type back, so the net never writes one and no reader
/// takes one.
#[must_use]
pub fn test_of(name: &str) -> Option<&str> {
    let test = name.strip_suffix(".json")?;
    let mut characters = test.chars();
    let first = characters.next()?;
    let named = first.is_ascii_alphanumeric()
        && characters
            .all(|character| character.is_ascii_alphanumeric() || "._-".contains(character));
    named.then_some(test)
}

/// Whether the folder's file `name` is a test's file, refused or not: only
/// a lowercase .json is, as the check names one.
fn is_test_file(name: &str) -> bool {
    name.strip_suffix(".json").is_some()
}

/// A stand-in git for the readers' tests, kept out of every release build.
#[cfg(any(test, feature = "testing"))]
pub mod stand_in {
    use std::collections::BTreeSet;

    /// A git that shows `files`, by their paths, at any commit, and lists
    /// each asked for over the whole tree as `git ls-tree -z` does: a file
    /// by its path, and a folder, its path ending `/`, by what's directly in
    /// it, a folder within it by that folder's own path, each ended by a
    /// NUL. Asked another way, it refuses, as a reader in a subfolder would
    /// find nothing, and one reading quoted names would misread them.
    pub fn shown(files: &[(&str, &str)]) -> impl Fn(&[&str]) -> Result<String, String> + use<> {
        let files: Vec<(String, String)> = files
            .iter()
            .map(|(path, body)| ((*path).to_owned(), (*body).to_owned()))
            .collect();
        move |arguments: &[&str]| match arguments {
            ["ls-tree", "-z", "--name-only", "--full-tree", _, asked @ ..] => {
                let mut listed = BTreeSet::new();
                for (path, _) in &files {
                    for one in asked {
                        if path == one {
                            listed.insert(path.clone());
                        } else if let Some(rest) =
                            path.strip_prefix(one).filter(|_| one.ends_with('/'))
                        {
                            let entry = rest.split('/').next().unwrap_or(rest);
                            listed.insert(format!("{one}{entry}"));
                        }
                    }
                }
                Ok(listed.into_iter().map(|path| path + "\0").collect())
            }
            ["show", shown] => {
                let (_, path) = shown.split_once(':').ok_or("no path")?;
                files
                    .iter()
                    .find(|(kept, _)| kept == path)
                    .map(|(_, body)| body.clone())
                    .ok_or_else(|| format!("{path} isn't there"))
            }
            _ => Err(format!("git {} wasn't expected", arguments.join(" "))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::stand_in::shown;
    use super::*;

    const OLD: (&str, &str) = (FILE, r#"[{"test": "vm-old"}]"#);
    const NOTE: (&str, &str) = ("tools/merge-net/quarantine/README.md", "# The list");
    const STRAY: (&str, &str) = ("tools/merge-net/quarantine/.gitkeep", "");
    const A: (&str, &str) = (
        "tools/merge-net/quarantine/vm-a.json",
        r#"[{"test": "vm-a"}]"#,
    );

    /// The tests a read gives, in order, one for each entry.
    fn tests(files: &[(&str, &str)]) -> Vec<String> {
        read(&shown(files), "main")
            .unwrap()
            .unwrap()
            .iter()
            .map(|entry| entry["test"].as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn the_folder_is_read_alone_once_it_holds_a_tests_file() {
        let b = (
            "tools/merge-net/quarantine/vm-b.json",
            r#"[{"test": "vm-b", "subtests": ["test_x"]}, {"test": "vm-b"}]"#,
        );
        assert_eq!(
            tests(&[OLD, NOTE, A, b]),
            ["vm-a", "vm-b", "vm-b"],
            "a commit holding the folder and the one file wasn't read from the folder alone"
        );
        assert_eq!(
            tests(&[OLD]),
            ["vm-old"],
            "a commit without the folder wasn't read from the one file"
        );
        assert_eq!(
            tests(&[OLD, NOTE]),
            ["vm-old"],
            "a folder holding its note alone hid the one file"
        );
        assert_eq!(
            tests(&[OLD, NOTE, STRAY]),
            ["vm-old"],
            "a stray file that isn't a test's made the folder win over the one file"
        );
        assert!(
            tests(&[NOTE]).is_empty(),
            "a folder holding its note alone, the one file gone, didn't read as empty"
        );
        assert_eq!(
            read(&shown(&[]), "main"),
            Ok(None),
            "a commit holding neither read as a list"
        );
    }

    #[test]
    fn where_the_list_is_kept_is_decided_from_one_listing() {
        let upper = (
            "tools/merge-net/quarantine/vm-a.JSON",
            r#"[{"test": "vm-a"}]"#,
        );
        // git lists a folder within the folder by its own name, not what's in it.
        let nested = (
            "tools/merge-net/quarantine/old/vm-a.json",
            r#"[{"test": "vm-a"}]"#,
        );
        for (files, kept) in [
            (&[OLD, NOTE, A][..], Kept::Folder(vec![A.0.to_owned()])),
            (&[OLD, NOTE, STRAY][..], Kept::File),
            (&[OLD, upper][..], Kept::File),
            (&[OLD, nested][..], Kept::File),
            (&[NOTE, STRAY][..], Kept::Empty),
            (&[STRAY][..], Kept::Empty),
            (&[][..], Kept::Neither),
        ] {
            assert_eq!(kept_at(&shown(files), "main"), Ok(kept), "{files:?}");
        }
        let nowhere = |_: &[&str]| Err("not a repository".to_owned());
        assert!(
            kept_at(&nowhere, "main").is_err(),
            "a tree git can't list was taken as holding no list"
        );
    }

    #[test]
    fn a_file_that_wont_show_or_read_leaves_the_list_unread() {
        let kept = [OLD, NOTE];
        let listed = shown(&kept);
        let unshown = |arguments: &[&str]| match arguments {
            ["show", _] => Err("git show failed".to_owned()),
            _ => listed(arguments),
        };
        assert!(
            read(&unshown, "main").unwrap_err().starts_with(FILE),
            "the one file listed but not shown read as a list holding nothing"
        );
        assert!(
            read(&shown(&[(FILE, r#"{"test": "vm-old"}"#)]), "main").is_err(),
            "a one file that isn't a list read as one"
        );
    }

    #[test]
    fn a_file_the_rule_refuses_leaves_the_list_unread() {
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
            let said = read(&shown(&[OLD, A, refused]), "main").unwrap_err();
            assert!(
                said.starts_with(&format!("{} ", refused.0)) && said.contains(why),
                "{}: {said}",
                refused.0
            );
        }
    }

    #[test]
    fn a_tests_file_is_named_for_its_test_alone() {
        assert_eq!(
            test_of("vm-a.json"),
            Some("vm-a"),
            "a test's file wasn't taken"
        );
        assert_eq!(
            test_of("Vm_a.2.json"),
            Some("Vm_a.2"),
            "capitals, underscores and dots weren't taken"
        );
        for name in [
            "a/b.json",
            ".json",
            ".vm-a.json",
            "vm-a",
            "vm-a.JSON",
            "vm+a.json",
            "vm a.json",
            "vm\u{e9}.json",
            "-vm.json",
        ] {
            assert_eq!(test_of(name), None, "{name} was taken as a test's file");
        }
    }

    #[test]
    fn only_the_lists_own_files_hold_it() {
        for path in [FILE, "tools/merge-net/quarantine/vm-a.json"] {
            assert!(holds_list(path), "{path} wasn't taken as the list's");
        }
        for path in [
            "tools/merge-net/quarantine/README.md",
            "tools/merge-net/quarantine/.gitkeep",
            "tools/merge-net/quarantine/vm-a.json.swp",
            "tools/merge-net/quarantine/old/vm-a.json",
            "tools/merge-net/quarantine",
            "tools/merge-net/quarantined.json",
            "tools/merge-net/src/quarantine.rs",
        ] {
            assert!(!holds_list(path), "{path} was taken as the list's");
        }
    }

    #[test]
    fn a_list_file_main_moved_is_judged_anew_by_a_change_to_its_judges_alone() {
        let owned = |files: &[&str]| {
            files
                .iter()
                .map(|&file| file.to_owned())
                .collect::<Vec<_>>()
        };
        let moved = owned(&[
            "tools/merge-net/src/kit.rs",
            "tools/merge-net/quarantine/vm-a.json",
        ]);
        for judge in [
            "modules/quarantine-list/src/holds.rs",
            "tools/merge-net/checks.nix",
        ] {
            assert_eq!(
                judged_anew(&owned(&[judge]), &moved).map(String::as_str),
                Some("tools/merge-net/quarantine/vm-a.json"),
                "a change to {judge} wasn't judged anew over the list main moved"
            );
        }
        for other in [
            "tools/merge-net/src/kit.rs",
            "modules/quarantine-listed/src/lib.rs",
            "tools/merge-net/checks.nix.bak",
        ] {
            assert_eq!(
                judged_anew(&owned(&[other]), &moved),
                None,
                "a change to {other}, which judges no list, was judged anew"
            );
        }
        assert_eq!(
            judged_anew(
                &owned(&["tools/merge-net/checks.nix"]),
                &owned(&["tools/merge-net/src/kit.rs"])
            ),
            None,
            "a change to the judges was held where main moved no list file"
        );
        // The other way round: a change to a list file, over judges main
        // moved, was judged by the rule main no longer holds.
        let listing = owned(&["tools/merge-net/quarantine/vm-b.json"]);
        for judge in [
            "modules/quarantine-list/src/lib.rs",
            "tools/merge-net/checks.nix",
        ] {
            assert_eq!(
                judged_anew(&listing, &owned(&[judge])).map(String::as_str),
                Some("tools/merge-net/quarantine/vm-b.json"),
                "a change to a list file was carried over {judge}, which main moved"
            );
        }
        assert_eq!(
            judged_anew(&listing, &owned(&["tools/merge-net/src/kit.rs"])),
            None,
            "a change to a list file was held where main moved no judge"
        );
    }
}
