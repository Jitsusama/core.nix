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
//! machine. Each head that `ready` then said yes to this way is kept
//! as a line of `left.jsonl` under the net's state folder, with the
//! main and what it moved, so a red main can be traced to one and
//! they can be counted; a head refused after it, as a draft is, keeps
//! none.
//!
//! Still as before, each weighed as it was (`overlap.rs`) or taking
//! main in (`stale.rs`): a head git can't merge; one that shares the
//! flake's own file or its lock with main's moves, which every
//! check's derivation is read from; one that shares a list each
//! change adds to beside another file, since a list is judged by its
//! own check (`lists.rs`) and this builds none; one whose change took
//! a path away that a file main moved still names in the tree git
//! merges the two into, or where git didn't say, the one break of
//! this kind that reads off git alone; one
//! a full run of its own speaks for, which a run that failed or
//! still goes does (`rerun::speaks`); and any head on a machine that
//! doesn't build the checks' system, where no check that judges the
//! whole tree would be built at all. The way back is this file's
//! call in `main.rs` taken out: what it steps over is all still
//! there.
//!
//! Until 12 December any path taken away ended this, named or not.
//! That day two heads were so turned to take main in: one that moved a
//! crate into the tree, and one that took 64 files of two sites away
//! while main moved 69 files, none naming one once merged. Taking
//! main in owed each its gate and VM tests again, half an hour in
//! which main moved again, so both were merged by hand with the rule
//! on main off, on this weighing done by eye.

use std::cell::LazyCell;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::ExitCode;

use serde_json::json;

use super::merged::among;
use crate::state::{State, now, short};

/// The files that end this say where main's moves share one with the
/// change: the flake's own file and its lock.
const THE_FLAKES: [&str; 2] = ["flake.nix", "flake.lock"];

/// What `ready` says, by `passes`, of the head `commit`, whose change
/// passed at `checked` before origin's main, now `main`, moved
/// `shared`, where that pass stands at the merge, as the module says.
/// `stands` says where the head stands against main. None where the
/// pass doesn't stand, so what main moved is weighed as it was. A yes
/// is kept; a no that `passes` gave after it is not.
pub fn says(
    (commit, main, checked): (&str, &str, &str),
    shared: &[String],
    stands: &str,
    passes: &dyn Fn(&str) -> ExitCode,
) -> Option<ExitCode> {
    let here = Path::new(".");
    // The cheapest first: a machine's own name, a file of the state
    // folder, one diff, then the merge git makes in memory.
    let builds_none = || !super::merged::builds_here();
    let full_run = || crate::rerun::speaks(commit);
    let merged = LazyCell::new(|| crate::earlier::merged_tree(here, main, commit));
    let took_away = || {
        super::overlap::parted(here, main, commit, true)
            .is_none_or(|gone| still_named(here, merged.as_deref(), shared, &gone))
    };
    let conflicts = || merged.is_none();
    let ends: [&dyn Fn() -> bool; 4] = [&builds_none, &full_run, &took_away, &conflicts];
    let said = left_to_the_net(stands, checked, shared, &ends)?;
    let answer = passes(&said);
    if answer == ExitCode::SUCCESS {
        keep(
            &State::from_env().root,
            (commit, main, checked),
            shared,
            now(),
        );
    }
    Some(answer)
}

/// Whether a file of `shared`, those main moved that reach the change,
/// still names one of `gone`, the paths the change took away, in the
/// tree `merged` that git makes of the two: a name left hanging by the
/// merge, read by a check the change's pass never named. A file main
/// moved that names such a path is among `shared` (`ready::shared`),
/// and one the change mended on its own side names it no longer once
/// merged. Where git made no tree, or couldn't show a file, the file
/// is taken as naming one.
fn still_named(repo: &Path, merged: Option<&str>, shared: &[String], gone: &[String]) -> bool {
    if gone.is_empty() {
        return false;
    }
    let Some(tree) = merged else {
        return true;
    };
    let holds_one = |file: &String| match super::text_at(repo, tree, file) {
        Ok(text) => gone.iter().any(|path| super::names(&text, file, path)),
        Err(why) => {
            eprintln!(
                "merge-net: {}; so {} is taken as naming a path the change took away",
                super::plainly(&why),
                super::plainly(file)
            );
            true
        }
    };
    let hangs = shared.iter().any(holds_one);
    if !hangs {
        eprintln!(
            "merge-net: the change took {} away, and of the files origin's main has moved \
             since that reach it, {} in all, none names one in the tree git merges the two \
             into",
            super::plainly(&among(gone)),
            shared.len()
        );
    }
    hangs
}

/// The words [`says`] hands on, or none where the pass doesn't stand:
/// `shared` names one of the flake's own files or a list each change
/// adds to, or one of `ends` says yes, each asked in turn and none
/// after the first that does, nor any where `shared` ended it.
fn left_to_the_net(
    stands: &str,
    checked: &str,
    shared: &[String],
    ends: &[&dyn Fn() -> bool],
) -> Option<String> {
    let weighed = shared
        .iter()
        .any(|file| THE_FLAKES.contains(&file.as_str()) || crate::lists::list(file).is_some());
    (!weighed && !ends.iter().any(|ends| ends())).then(|| {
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
/// said, and the answer stands either way. The line goes in one
/// write, its end with it, so two asks at once keep a line each.
fn keep(root: &Path, (commit, main, checked): (&str, &str, &str), shared: &[String], at: u64) {
    let line = json!({
        "at": at, "head": commit, "main": main, "passed_at": checked, "moved": shared,
    });
    let line = format!("{line}\n");
    let file = root.join("left.jsonl");
    let added = fs::create_dir_all(root)
        .and_then(|()| fs::OpenOptions::new().create(true).append(true).open(&file))
        .and_then(|mut file| file.write_all(line.as_bytes()));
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
        let said = left_to_the_net(STANDS, "cccccccccccccccc", &shared, &[&|| false, &|| false])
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
    fn any_end_leaves_the_head_to_be_weighed_and_none_is_asked_after_it() {
        let shared = owned(&["modules/a/b.rs"]);
        for ending in 0..3 {
            let asked = Cell::new(0);
            let end = |at: usize| {
                asked.set(asked.get() + 1);
                at == ending
            };
            let ends: [&dyn Fn() -> bool; 3] = [&|| end(0), &|| end(1), &|| end(2)];
            let said = left_to_the_net(STANDS, "cccccccccccccccc", &shared, &ends);
            assert_eq!(said, None, "end {ending} said yes and the pass stood");
            assert_eq!(
                asked.get(),
                ending + 1,
                "an end was asked after end {ending} had said yes, or one before it wasn't"
            );
        }
    }

    #[test]
    fn the_flakes_own_files_and_a_list_end_the_say_and_nothing_is_asked() {
        for weighed in [
            "flake.nix",
            "flake.lock",
            "check-descriptions/a-check.nix",
            "tests/rules/a-rule-waiting/an-entry.nix",
        ] {
            let asked = Cell::new(false);
            let end = || {
                asked.set(true);
                false
            };
            let shared = owned(&["modules/a/b.rs", weighed]);
            let said = left_to_the_net(STANDS, "cccccccccccccccc", &shared, &[&end]);
            assert_eq!(
                said, None,
                "a pass stood over main's move of {weighed}: {said:?}"
            );
            assert!(
                !asked.get(),
                "git was asked after over main's move of {weighed}"
            );
        }
        // A file of the same name deeper in the tree is a crate's or a
        // module's own, and ends nothing.
        let shared = owned(&["tools/x/flake.lock"]);
        let said = left_to_the_net(STANDS, "cccccccccccccccc", &shared, &[&|| false]);
        assert!(said.is_some(), "a far flake.lock ended the say");
    }

    // The head takes `gone` away and mends the line of `list` that
    // named it; main moves another line of `list`, which so still
    // names the path at main and no longer once merged.
    #[test]
    fn a_path_taken_away_ends_the_say_only_where_a_file_main_moved_still_names_it() {
        use crate::tests::{git_in, scratch};
        let repo = scratch("once-still-named");
        let list = |second: &str, last: &str| format!("one\n{second}\nthree\nfour\n{last}\n");
        fs::write(repo.join("list"), list("reads gone", "five")).unwrap();
        fs::write(repo.join("gone"), "a\n").unwrap();
        git_in(&repo, &["add", "."]);
        git_in(&repo, &["commit", "-qm", "base"]);
        let base = git_in(&repo, &["rev-parse", "HEAD"]);
        git_in(&repo, &["rm", "-q", "gone"]);
        fs::write(repo.join("list"), list("reads new", "five")).unwrap();
        git_in(&repo, &["commit", "-qam", "the head's"]);
        let head = git_in(&repo, &["rev-parse", "HEAD"]);
        git_in(&repo, &["checkout", "-q", &base]);
        fs::write(repo.join("list"), list("reads gone", "main's")).unwrap();
        git_in(&repo, &["commit", "-qam", "main's"]);
        let mended = git_in(&repo, &["rev-parse", "HEAD"]);
        fs::write(repo.join("fresh"), "reads gone too\n").unwrap();
        git_in(&repo, &["add", "fresh"]);
        git_in(&repo, &["commit", "-qm", "main's next"]);
        let naming = git_in(&repo, &["rev-parse", "HEAD"]);
        let gone = owned(&["gone"]);
        let named = |main: &str, shared: &[&str]| {
            let merged = crate::earlier::merged_tree(&repo, main, &head);
            assert!(merged.is_some(), "git didn't merge the head onto {main}");
            still_named(&repo, merged.as_deref(), &owned(shared), &gone)
        };
        let read = (
            named(&mended, &["list"]),
            named(&naming, &["list", "fresh"]),
            still_named(&repo, None, &owned(&["list"]), &gone),
            still_named(&repo, None, &owned(&["list"]), &[]),
        );
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            read,
            (false, true, true, false),
            "in turn: a file the head mended, which names the path at main and not once \
             merged, ended the say; a file main added that names it didn't; a merge git \
             made no tree of was read as naming nothing; a head that took nothing away \
             was ended"
        );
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
