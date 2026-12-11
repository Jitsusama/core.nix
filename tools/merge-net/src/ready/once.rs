//! A pass stands at a merge git makes with no conflict, and what the
//! two changes make together is the net's to judge after it.
//!
//! Until 11 December a head whose pass main's moves left stale, which
//! is main moving a file the change moved or one in a crate its crates
//! are in, read or are read by, had each check that pass named asked
//! of nix again at what it lands as (`overlap.rs`), and a VM test the
//! merge builds otherwise than the head wanted a pass of its own
//! (`carried.rs`). In the hour to 08:27Z that day nine of core's
//! landings ran over twenty minutes from last commit to merge, 155.4
//! minutes over between them, and the desktop's writer counted 25 of
//! one landing's 57 in `ready`, building again what had passed. Each
//! such head waits behind every other writer's merge to the files
//! beside it: a queue by another name.
//!
//! So where git merges the head onto main with no conflict, the pass
//! at the head stands: `ready` asks the head's own steps as of any
//! head (`own.rs`), builds the checks that judge the whole tree at
//! what it lands as (`merged.rs`), and builds nothing else a second
//! time. The ruling is the velocity seat's, of 11 December, in place
//! of its line of 6 December on a stale pass.
//!
//! What it costs: two changes to one file or crate that pass apart
//! and break together stand red on main until one is fixed forward
//! or reverted, found by the net's round after the merge, and a
//! switch made before that round ends can carry such a main to a
//! machine. Each yes said this way is kept as a line of `left.jsonl`
//! under the net's state folder, with the main and what it moved, so
//! a red main can be traced to one and they can be counted.
//!
//! Still as before: a head git can't merge takes main in
//! (`stale.rs`); so does one that shares the flake's own file or its
//! lock with main's moves, which every check's derivation is read
//! from, and whose pass is weighed at the merge as it was; and a list
//! file both sides add to is judged by its own check (`lists.rs`).
//! The way back is this file's call in `main.rs` taken out: what it
//! steps over is all still there.

use std::fs;
use std::io::Write;
use std::path::Path;

use serde_json::json;

use super::merged::among;
use crate::state::{State, now, short};

/// The files that end this say where main's moves share one with the
/// change: the flake's own file and its lock.
const THE_FLAKES: [&str; 2] = ["flake.nix", "flake.lock"];

/// What `ready` says of the head `commit`, whose change passed at
/// `checked` before origin's main, now `main`, moved `shared`, where
/// that pass stands at the merge: git merges the two with no conflict
/// and `shared` names neither of the flake's own files. `stands` says
/// where the head stands against main. None where it doesn't stand, so
/// what main moved is weighed as it was. A yes said this way is kept.
pub fn says(
    commit: &str,
    main: &str,
    checked: &str,
    shared: &[String],
    stands: &str,
) -> Option<String> {
    let clean = || crate::earlier::merged_tree(Path::new("."), main, commit).is_some();
    let said = left_to_the_net(stands, checked, shared, &clean)?;
    keep(
        &State::from_env().root,
        (commit, main, checked),
        shared,
        now(),
    );
    Some(said)
}

/// [`says`], `clean` saying whether git merges the head onto main with
/// no conflict, asked only where `shared` leaves the say standing.
fn left_to_the_net(
    stands: &str,
    checked: &str,
    shared: &[String],
    clean: &dyn Fn() -> bool,
) -> Option<String> {
    let flakes = shared
        .iter()
        .any(|file| THE_FLAKES.contains(&file.as_str()));
    (!flakes && clean()).then(|| {
        format!(
            "ready: {stands} and changed-checks built what it named at {}, the same \
             change; origin's main has since moved {}, which git merges with it and no \
             conflict, so that pass stands, and what the two make together is the \
             net's to judge after the merge",
            short(checked),
            super::plainly(&among(shared))
        )
    })
}

/// Keep that the head `commit` was said to merge at `main` on its pass
/// at `checked`, main having since moved `shared`, as a line of
/// `left.jsonl` under `root` dated `at`. One that can't be kept is
/// said, and the answer stands either way.
fn keep(root: &Path, (commit, main, checked): (&str, &str, &str), shared: &[String], at: u64) {
    let line = json!({
        "at": at, "head": commit, "main": main, "passed_at": checked, "moved": shared,
    });
    let file = root.join("left.jsonl");
    let added = fs::create_dir_all(root)
        .and_then(|()| fs::OpenOptions::new().create(true).append(true).open(&file))
        .and_then(|mut file| writeln!(file, "{line}"));
    if let Err(why) = added {
        eprintln!(
            "merge-net: a pass left standing over what main moved wasn't kept in {}: {why}",
            file.display()
        );
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    const STANDS: &str =
        "0123456789ab is behind origin's main, ba9876543210, and merges as it stands,";

    fn owned(files: &[&str]) -> Vec<String> {
        files.iter().map(|&file| file.to_owned()).collect()
    }

    #[test]
    fn a_pass_stands_where_git_merges_with_no_conflict_and_the_net_is_named() {
        let shared = owned(&["modules/a/checks.nix", "modules/a/b.rs"]);
        let said = left_to_the_net(STANDS, "cccccccccccccccc", &shared, &|| true)
            .expect("a head git merges with no conflict was sent to weigh main's moves");
        assert_eq!(
            said,
            "ready: 0123456789ab is behind origin's main, ba9876543210, and merges as it \
             stands, and changed-checks built what it named at cccccccccccc, the same \
             change; origin's main has since moved modules/a/checks.nix, modules/a/b.rs, \
             which git merges with it and no conflict, so that pass stands, and what the \
             two make together is the net's to judge after the merge",
            "the yes didn't say what main moved and who judges the two together"
        );
    }

    #[test]
    fn a_head_git_cannot_merge_is_left_to_take_main_in() {
        let shared = owned(&["modules/a/b.rs"]);
        let said = left_to_the_net(STANDS, "cccccccccccccccc", &shared, &|| false);
        assert_eq!(said, None, "a conflict was said to merge: {said:?}");
    }

    #[test]
    fn the_flakes_own_files_end_the_say_and_git_is_never_asked() {
        for flake in THE_FLAKES {
            let asked = Cell::new(false);
            let clean = || {
                asked.set(true);
                true
            };
            let shared = owned(&["modules/a/b.rs", flake]);
            let said = left_to_the_net(STANDS, "cccccccccccccccc", &shared, &clean);
            assert_eq!(
                said, None,
                "a pass stood over main's move of {flake}: {said:?}"
            );
            assert!(
                !asked.get(),
                "git was asked to merge over main's move of {flake}"
            );
        }
        // A file of the same name deeper in the tree is a crate's or a
        // module's own, and ends nothing.
        let shared = owned(&["tools/x/flake.lock"]);
        let said = left_to_the_net(STANDS, "cccccccccccccccc", &shared, &|| true);
        assert!(said.is_some(), "a far flake.lock ended the say");
    }

    #[test]
    fn each_yes_is_kept_as_a_line_with_its_main_and_what_main_moved() {
        let root = std::env::temp_dir().join(format!("merge-net-once-kept-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let shared = owned(&["modules/a/b.rs"]);
        keep(&root, ("head", "main", "passed"), &shared, 7);
        keep(&root, ("next", "main", "passed"), &shared, 8);
        let kept = fs::read_to_string(root.join("left.jsonl"));
        let _ = fs::remove_dir_all(&root);
        let kept = kept.expect("left.jsonl wasn't written");
        let lines: Vec<serde_json::Value> = kept
            .lines()
            .map(|line| serde_json::from_str(line).expect("a kept line isn't JSON"))
            .collect();
        assert_eq!(
            lines,
            [
                json!({"at": 7, "head": "head", "main": "main", "passed_at": "passed",
                       "moved": ["modules/a/b.rs"]}),
                json!({"at": 8, "head": "next", "main": "main", "passed_at": "passed",
                       "moved": ["modules/a/b.rs"]}),
            ],
            "the kept lines don't say each yes with its main and what main moved"
        );
    }
}
