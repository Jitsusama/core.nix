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
//! ended. The ruling of 6 December that ended the merge train has a
//! writer whose main moved run again only what the overlap can break.
//!
//! The earlier pass built every check the change moves, against a base
//! on main, and what the head lands as differs from what passed there
//! only by main's moves. So each check that pass named is asked of nix
//! at the merge, beside the checks that judge the whole tree
//! (`merged.rs`): one whose derivation main's moves left alone builds
//! nothing, and one they reach is built now. Nothing is taken in and
//! no head is made.
//!
//! It is done only where it weighs what a run at a head that took main
//! in would (`weighs`). The head takes main in, as before, where:
//!
//! - the machine doesn't build its own checks. A pass sent to a lent
//!   builder left what it built there, so each check named would be
//!   built here from nothing, beside the person's work.
//! - `needs` named a VM test to run before the merge, or wasn't heard.
//!   A VM test passes only at the head merged, and none is built here.
//! - main moved a crate's manifest or lock since the pass. That is how
//!   a crate comes to read another, and a check of one that newly
//!   reads the change's was named by no pass.
//! - the run that passed kept no names.
//!
//! Still not built: a check main added since, or one main's nix files
//! renamed or first made read the change's files. The net runs each
//! after the merge, as it does all of main's, and a head whose files
//! main left alone merges on its pass with the same left unbuilt.

use std::path::PathBuf;

use serde_json::Value;

use crate::SYSTEM;
use crate::gated::Heard;
use crate::state::short;

/// How many of the files main moved are named in what `ready` says.
const NAMED: usize = 3;

/// The file, under the account's config folder, that says the machine
/// builds its own checks: nix-offload's home module declares it, or a
/// hand makes it (docs/delivery.md).
const BUILDS_ITSELF: &str = "nix-offload/builds-itself";

/// Whether this machine builds its own checks, so its store holds what
/// a pass kept here built.
pub fn builds_itself() -> bool {
    use std::env::var_os;
    var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .is_some_and(|config| config.join(BUILDS_ITSELF).exists())
}

/// The checks the runs kept in `record`, nix-offload's for a commit,
/// named and built there for this system at the repository's top, VM
/// tests apart, each once and in the runs' order. They are read from
/// what each run printed, which is kept in one line with the pass
/// itself: the record's own line for each check is written after it,
/// by a write of its own that can fail, and beside those of single
/// checks built at the commit, so a record can hold a pass and only
/// some of its checks' lines. A name nix wouldn't read as one is left
/// out: each is handed to nix as part of a flake's address.
pub fn named(record: &str) -> Vec<String> {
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
        if !line["dir"].is_null() || !built_ours(&line["run"]) {
            continue;
        }
        for printed in line["printed"].as_str().unwrap_or_default().lines() {
            let mut words = printed.split_whitespace();
            let (Some("added" | "changed"), Some(name), None) =
                (words.next(), words.next(), words.next())
            else {
                continue;
            };
            if plain(name) && !name.starts_with("vm-") && !named.iter().any(|kept| kept == name) {
                named.push(name.to_owned());
            }
        }
    }
    named
}

/// Whether `run`, a run's arguments as its record keeps them, built
/// what it named for this system (`built_there`).
fn built_ours(run: &Value) -> bool {
    let Some(run) = run.as_array() else {
        return false;
    };
    let words: Vec<&str> = run.iter().filter_map(Value::as_str).collect();
    let system = words
        .iter()
        .position(|word| *word == "--system")
        .and_then(|at| words.get(at + 1));
    !words
        .iter()
        .any(|word| matches!(*word, "--name-only" | "--keep-base"))
        && system.is_none_or(|system| *system == SYSTEM)
}

/// Whether a VM test stands before the merge of a change whose `needs`
/// was `heard` so: one it named, or any at all where it wasn't heard or
/// its line keeps no names this program can hold.
pub fn owes_vm(heard: Option<&Heard>) -> bool {
    heard
        .and_then(|heard| heard.named.as_ref())
        .is_none_or(|named| !named.whole.is_empty() || !named.subtests.is_empty())
}

/// What `weighs` is asked of.
pub struct Asked<'a> {
    /// nix-offload's record of the commit the change passed at.
    pub record: &'a str,
    /// Each file main moved since that pass's base, or none where git
    /// didn't say.
    pub moved: Option<&'a [String]>,
    /// Whether a VM test stands before the merge (`owes_vm`).
    pub owes_vm: bool,
    /// Whether the machine builds the checks' system, and its own
    /// checks.
    pub builds: bool,
}

/// The checks to build at the merge for a head whose pass main's moves
/// left stale, or why it takes main in instead, as the module says.
pub fn weighs(asked: &Asked) -> Result<Vec<String>, String> {
    if !asked.builds {
        return Err(
            "this machine doesn't build its own checks, so each would be built here from \
             nothing"
                .to_owned(),
        );
    }
    if asked.owes_vm {
        return Err(
            "merge-net needs named a VM test to run before the merge, or wasn't heard, and \
             a VM test passes only at the head merged"
                .to_owned(),
        );
    }
    let Some(moved) = asked.moved else {
        return Err("git didn't say what main has moved since the pass".to_owned());
    };
    let rewires =
        |file: &&String| matches!(file.rsplit('/').next(), Some("Cargo.toml" | "Cargo.lock"));
    if let Some(file) = moved.iter().find(rewires) {
        return Err(format!(
            "main has moved {file} since the pass, and a crate's manifest or lock can make \
             a check read this change that its pass never named"
        ));
    }
    let named = named(asked.record);
    if named.is_empty() {
        return Err("the run that passed kept no names of what it built".to_owned());
    }
    Ok(named)
}

/// [`weighs`], of a change that passed at `checked` and whose `needs`
/// was `heard` so, asking git, nix-offload's record and this machine.
pub fn weighs_here(
    checked: &str,
    main: &str,
    heard: Option<&Heard>,
) -> Result<Vec<String>, String> {
    // Three dots: what main moved since it and the pass parted.
    let since = format!("{checked}...{main}");
    let moved: Option<Vec<String>> = crate::git(&["diff", "--name-only", "--no-renames", &since])
        .ok()
        .map(|moved| moved.lines().map(str::to_owned).collect());
    weighs(&Asked {
        record: &super::record(checked),
        moved: moved.as_deref(),
        owes_vm: owes_vm(heard),
        builds: super::merged::builds_here() && builds_itself(),
    })
}

/// What `ready` says of a head that merges on its pass at `checked`,
/// which main's moves in `shared` left stale, once the `named` checks
/// that pass named are built at what the head lands as. `stands` says
/// where the head stands against main. A check the merge no longer has
/// is passed over (`merged.rs`), so the count is of names, and said so.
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
         origin's main has since moved {moved}{more}, which that run didn't see, and each \
         of the {named} checks it named that the merge still has, VM tests apart, passes \
         at what the head lands as",
        short(checked)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gated::Named;

    /// A record's line for a run with these arguments that printed
    /// `printed`.
    fn run(args: &[&str], printed: &str) -> String {
        serde_json::json!({ "dir": null, "printed": printed, "run": args }).to_string()
    }

    const OURS: [&str; 2] = ["--system", "x86_64-linux"];

    #[test]
    fn a_record_names_what_its_runs_printed_for_this_system_once_each() {
        let printed = "KIND     CHECK\nchanged  one\nadded  two-of_them\nchanged  one\n\
                       removed  gone\nbroken  unread\nchanged  vm-boots\nchanged  a#b?rev=c\n\
                       changed  three words\n";
        let record = [
            run(&OURS, printed),
            // The record's own lines for checks aren't what a run named.
            r#"{"check":"checks.x86_64-linux.built-alone","dir":null}"#.to_owned(),
            "not a line of the record".to_owned(),
            run(&[], "changed  with-no-system\n"),
            run(&["--system", "aarch64-darwin"], "changed  a-macs\n"),
            run(&["--name-only"], "changed  only-named\n"),
            run(&["--keep-base"], "changed  a-base-kept\n"),
            r#"{"dir":"modules/a","printed":"changed  in-a-folder\n","run":[]}"#.to_owned(),
        ]
        .join("\n");
        assert_eq!(
            named(&record),
            ["one", "two-of_them", "with-no-system"],
            "a record's checks were read as other than those its runs named and built at \
             the top for this system, VM tests apart, each once"
        );
    }

    /// What `weighs` is asked of a head it weighs at the merge.
    fn weighed<'a>(record: &'a str, moved: &'a [String]) -> Asked<'a> {
        Asked {
            record,
            moved: Some(moved),
            owes_vm: false,
            builds: true,
        }
    }

    #[test]
    fn a_stale_pass_is_weighed_at_the_merge_only_where_that_weighs_what_a_run_would() {
        let record = run(&OURS, "changed  one\n");
        let files = |files: &[&str]| -> Vec<String> {
            files.iter().map(|file| (*file).to_owned()).collect()
        };
        let plain = files(&["tools/a/src/main.rs", "docs/Cargo.toml.md"]);
        assert_eq!(
            weighs(&weighed(&record, &plain)),
            Ok(vec!["one".to_owned()]),
            "a stale pass that names its checks, on a machine that builds them, with no VM \
             test owed and no manifest moved, wasn't weighed at the merge"
        );
        let no_names = run(&OURS, "KIND     CHECK\n");
        let (manifest, lock) = (files(&["a", "tools/b/Cargo.toml"]), files(&["Cargo.lock"]));
        let refused = [
            (
                "a machine that doesn't build its own checks",
                Asked {
                    builds: false,
                    ..weighed(&record, &plain)
                },
                "this machine doesn't build its own checks",
            ),
            (
                "a VM test owed",
                Asked {
                    owes_vm: true,
                    ..weighed(&record, &plain)
                },
                "a VM test passes only at the head merged",
            ),
            (
                "what main moved unsaid",
                Asked {
                    moved: None,
                    ..weighed(&record, &plain)
                },
                "git didn't say what main has moved",
            ),
            (
                "a manifest main moved",
                weighed(&record, &manifest),
                "main has moved tools/b/Cargo.toml since the pass",
            ),
            (
                "a lock main moved",
                weighed(&record, &lock),
                "main has moved Cargo.lock since the pass",
            ),
            (
                "a pass that kept no names",
                weighed(&no_names, &plain),
                "kept no names of what it built",
            ),
        ];
        for (name, asked, why) in refused {
            let weighs = weighs(&asked);
            assert!(
                weighs.as_ref().is_err_and(|said| said.contains(why)),
                "{name} was weighed at the merge, or not said so: {weighs:?}"
            );
        }
    }

    #[test]
    fn a_vm_test_stands_before_the_merge_unless_needs_was_heard_to_name_none() {
        let heard = |named: Option<Named>| Heard {
            head: "h".to_owned(),
            named,
        };
        let names = |whole: &[&str], subtests: &[&str]| {
            let owned = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
            Named {
                whole: owned(whole),
                subtests: owned(subtests),
            }
        };
        let owed = [
            ("never heard", None, true),
            ("heard with no names kept", Some(heard(None)), true),
            (
                "heard to name one whole",
                Some(heard(Some(names(&["vm-a"], &[])))),
                true,
            ),
            (
                "heard to name subtests",
                Some(heard(Some(names(&[], &["vm-b"])))),
                true,
            ),
            (
                "heard to name none",
                Some(heard(Some(names(&[], &[])))),
                false,
            ),
        ];
        for (name, heard, owes) in owed {
            assert_eq!(
                owes_vm(heard.as_ref()),
                owes,
                "whether a VM test stands before the merge was misread for a needs {name}"
            );
        }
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
             run didn't see, and each of the 7 checks it named that the merge still has, \
             VM tests apart, passes at what the head lands as",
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
