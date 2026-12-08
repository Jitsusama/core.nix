//! A weighing that passed stands while main moves apart from it.
//!
//! Where a head's pass is stale, `ready` builds the checks that pass
//! named at what the head lands as (`overlap.rs`), and weighed again
//! from nothing each time main moved before its yes (`stands.rs`). On
//! 8 December a change to this crate was weighed three times in one
//! ask, five minutes each for the same 29 checks, and told to ask
//! again; the ask after it was weighed twice more. Main moved every
//! few minutes that night, in modules none of those checks read. A
//! writer's own change stood behind every other writer's merge: a
//! queue by another name.
//!
//! So a weighing that passes is kept: the main it was made at, the
//! pass whose checks it built, and the files of main's that left that
//! pass stale. At a later main, in the same ask or the next, it still
//! speaks where the same files leave the pass stale and main has
//! moved none of them since: by what `ready` already holds a check to
//! read (`earlier/mod.rs`), each would be built from what it was.
//! Then only the checks that judge the whole tree are built, which
//! every merge moves and which take seconds.
//!
//! Whether a VM test's pass carries to the merge is still asked at
//! each main (`carried.rs`): what builds a machine is wider than a
//! crate's reads.

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{Value, json};

use super::overlap::Here;
use crate::state::{State, now, short};

/// How long a weighing is kept, in seconds: a day. One left longer is
/// of a head that merged or was given up.
const KEPT_FOR: u64 = 24 * 60 * 60;

thread_local! {
    /// The weighing this thread's ask makes now: the state folder it
    /// is kept under, the pass whose checks it builds, and the files
    /// that left that pass stale.
    static IN_HAND: RefCell<Option<(PathBuf, String, Vec<String>)>> = const { RefCell::new(None) };
}

/// A weighing that passed: the checks the pass at `checked` named were
/// built at what its head lands on `main` as, the files `shared`
/// having left that pass stale, at `at` seconds since the epoch.
#[derive(Debug, PartialEq)]
struct Weighing {
    checked: String,
    main: String,
    shared: Vec<String>,
    at: u64,
}

/// The head a weighing is of: `commit`, whose change passed at
/// `checked`, a pass main's moves in `shared` left stale.
struct Of<'a> {
    commit: &'a str,
    checked: &'a str,
    shared: &'a [String],
}

/// Where the weighing of `commit` is kept under the state folder
/// `root`: none for a name that is no commit's.
fn file(root: &Path, commit: &str) -> Option<PathBuf> {
    let named = !commit.is_empty() && commit.bytes().all(|byte| byte.is_ascii_hexdigit());
    named.then(|| root.join("weighed").join(commit))
}

/// The weighing of `commit` kept under `root`, if one is.
fn kept(root: &Path, commit: &str) -> Option<Weighing> {
    // A file not there, or one that doesn't read as a weighing, says
    // none was kept: the head's checks are built.
    let text = fs::read_to_string(file(root, commit)?).ok()?;
    let kept: Value = serde_json::from_str(&text).ok()?;
    let shared = kept["shared"].as_array()?.iter();
    let shared = shared.map(|file| file.as_str().map(str::to_owned));
    Some(Weighing {
        checked: kept["checked"].as_str()?.to_owned(),
        main: kept["main"].as_str()?.to_owned(),
        shared: shared.collect::<Option<Vec<String>>>()?,
        at: kept["at"].as_u64()?,
    })
}

/// Keep `weighing` as `commit`'s under `root`, whole, and forget those
/// kept longer than [`KEPT_FOR`].
fn keep(root: &Path, commit: &str, weighing: &Weighing) -> Result<(), String> {
    let Some(file) = file(root, commit) else {
        return Ok(());
    };
    let folder = root.join("weighed");
    fs::create_dir_all(&folder).map_err(|error| format!("making {}: {error}", folder.display()))?;
    let line = json!({
        "checked": weighing.checked, "main": weighing.main, "shared": weighing.shared,
        "at": weighing.at,
    });
    crate::whole::write(&file, &format!("{line}\n"))?;
    forget_old(&folder, weighing.at);
    Ok(())
}

/// Remove each weighing in `folder` kept more than [`KEPT_FOR`] before
/// `now`. A file that holds no time is left: another ask may be
/// writing it.
fn forget_old(folder: &Path, now: u64) {
    super::carried::forget(folder, &|kept| {
        let kept = serde_json::from_str::<Value>(kept).ok();
        let at = kept.and_then(|kept| kept["at"].as_u64());
        at.is_some_and(|at| at.saturating_add(KEPT_FOR) < now)
    });
}

/// Whether `main`, in the repository at `repo`, is the main `at` or
/// comes after it having moved none of `shared` since.
fn unmoved(repo: &Path, at: &str, main: &str, shared: &[String]) -> bool {
    if at == main {
        return true;
    }
    // A path is said as it is, whatever marks it holds.
    let mut differs = vec!["--literal-pathspecs", "diff", "--quiet", at, main, "--"];
    differs.extend(shared.iter().map(String::as_str));
    // Git failing, as for a main it doesn't hold, says nothing stood.
    crate::git_at(repo, &["merge-base", "--is-ancestor", at, main]).is_ok()
        && crate::git_at(repo, &differs).is_ok()
}

/// The main the weighing kept of `of`'s head under `root` was made at,
/// where it still speaks: it built the checks of the same
/// pass, the same files leave that pass stale, and `unmoved` says main
/// has moved none of them since.
fn stood_at(root: &Path, of: &Of, unmoved: &dyn Fn(&str) -> bool) -> Option<String> {
    let kept = kept(root, of.commit)?;
    let sorted = |files: &[String]| {
        let mut files = files.to_vec();
        files.sort();
        files
    };
    let same = kept.checked == of.checked && sorted(&kept.shared) == sorted(of.shared);
    (same && unmoved(&kept.main)).then_some(kept.main)
}

/// Whether the head `here` says may merge, `stands` saying where it
/// stands against main: `built.0`, the checks its pass named with
/// `built.1` of them added by main since, are built at what it lands
/// as, unless a weighing kept of it still speaks, and then only the
/// checks that judge the whole tree are.
pub fn merges(
    here: &Here,
    stands: &str,
    files: &[String],
    built: (Vec<String>, usize),
) -> ExitCode {
    let (named, added) = built;
    let passes = [here.commit, here.checked];
    let said = super::overlap::said(stands, here.checked, here.shared, (named.len(), added));
    let of = Of {
        commit: here.commit,
        checked: here.checked,
        shared: here.shared,
    };
    let unmoved = |at: &str| unmoved(Path::new("."), at, here.main, here.shared);
    let weigh = |named: &[String], said: &str| {
        crate::may_merge_with(here.commit, here.main, &passes, files, named, said)
    };
    merges_by(
        &State::from_env().root,
        &of,
        (&named, &said),
        &unmoved,
        &weigh,
    )
}

/// [`merges`], of the head `of` says, its weighing kept under `root`:
/// `weigh` is given the checks to build beside those that judge the
/// whole tree, `built.0` or none, and the line a yes says, `built.1`.
fn merges_by(
    root: &Path,
    of: &Of,
    built: (&[String], &str),
    unmoved: &dyn Fn(&str) -> bool,
    weigh: &dyn Fn(&[String], &str) -> ExitCode,
) -> ExitCode {
    let (named, said) = built;
    if let Some(at) = stood_at(root, of, unmoved) {
        eprintln!(
            "merge-net: the checks that pass named were built at what {} landed on {} as, \
             and origin's main has since moved none of the files that left the pass stale, \
             so they aren't built again",
            short(of.commit),
            short(&at)
        );
        let said = format!(
            "{said}; they were built where it landed on {}, and main has moved none of \
             those files since",
            short(&at)
        );
        return weigh(&[], &said);
    }
    let in_hand = (root.to_owned(), of.checked.to_owned(), of.shared.to_vec());
    IN_HAND.set(Some(in_hand));
    let answer = weigh(named, said);
    IN_HAND.set(None);
    answer
}

/// Keep that the checks the weighing in hand builds passed at what
/// `commit` lands on `main` as: nothing where this thread's ask builds
/// no pass's checks.
pub fn passed(commit: &str, main: &str) {
    passed_at(commit, main, now());
}

/// [`passed`], as of `at`.
fn passed_at(commit: &str, main: &str, at: u64) {
    let Some((root, checked, shared)) = IN_HAND.with_borrow(Clone::clone) else {
        return;
    };
    let weighing = Weighing {
        checked,
        main: main.to_owned(),
        shared,
        at,
    };
    if let Err(why) = keep(&root, commit, &weighing) {
        eprintln!(
            "merge-net: this weighing couldn't be kept, so the next builds its checks again: \
             {why}"
        );
    }
}

/// The main the weighing of `commit` kept under `root` was made at,
/// once `build` ran as the build of a weighing of the pass `checked`
/// under way: how a case of `ready/merged.rs` sees what its build
/// kept.
#[cfg(test)]
pub(super) fn kept_by(
    root: &Path,
    commit: &str,
    checked: &str,
    build: &dyn Fn(),
) -> Option<String> {
    IN_HAND.set(Some((root.to_owned(), checked.to_owned(), Vec::new())));
    build();
    IN_HAND.set(None);
    kept(root, commit).map(|kept| kept.main)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ready::merged::tests::{add, apart};
    use crate::tests::git_in;

    /// A state folder of this case's own, not there yet.
    fn root(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("merge-net-weighed-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        root
    }

    fn files(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn main_is_unmoved_while_it_goes_on_from_a_weighing_and_leaves_its_files_be() {
        let (repo, at, _) = apart("weighed-stood", ("m", "main's\n"), ("h", "the head's\n"));
        git_in(&repo, &["checkout", "-q", "main"]);
        let apart_from = add(&repo, "other", "nothing the head reads\n");
        let moved = add(&repo, "m", "main's again\n");
        // A main that holds the same words and never held the weighing's.
        git_in(&repo, &["checkout", "-q", "-b", "elsewhere", "head"]);
        let elsewhere = add(&repo, "m", "main's\n");
        let shared = files(&["m"]);
        let came = [
            unmoved(&repo, &at, &at, &shared),
            unmoved(&repo, &at, &apart_from, &shared),
            unmoved(&repo, &at, &moved, &shared),
            unmoved(&repo, &at, &elsewhere, &shared),
            unmoved(&repo, &at, &apart_from, &files(&["m", "other"])),
            unmoved(&repo, "none", &apart_from, &shared),
            unmoved(&repo, &at, &apart_from, &files(&[":(top)other", "m"])),
        ];
        fs::remove_dir_all(&repo).unwrap();
        assert_eq!(
            came,
            [true, true, false, false, false, false, true],
            "a main wasn't unmoved at the weighing's own or past it with its files as \
             they were, or was where it moved one, never held the weighing's main, git \
             didn't say, or a path was read as more than its name"
        );
    }

    /// What `stood_at` says of `commit`, asked of the pass `checked`
    /// left stale by `shared`, and the main `unmoved` was asked of.
    fn stood(
        root: &Path,
        commit: &str,
        checked: &str,
        shared: &[&str],
        unmoved: bool,
    ) -> (Option<String>, Option<String>) {
        let (shared, asked) = (files(shared), RefCell::new(None));
        let of = Of {
            commit,
            checked,
            shared: &shared,
        };
        let stood = stood_at(root, &of, &|at| {
            asked.replace(Some(at.to_owned()));
            unmoved
        });
        (stood, asked.into_inner())
    }

    #[test]
    fn a_kept_weighing_speaks_for_the_same_pass_and_the_same_files_only() {
        let root = root("kept");
        let weighing = Weighing {
            checked: "c1".into(),
            main: "a1".into(),
            shared: files(&["m", "n"]),
            at: 1000,
        };
        keep(&root, "0123abcd", &weighing).unwrap();
        keep(&root, "../0123abcd", &weighing).unwrap();
        fs::write(root.join("weighed").join("89ab"), "{\"checked\": \"c1\"").unwrap();
        let (a1, none) = (Some("a1".to_owned()), None);
        let came = [
            stood(&root, "0123abcd", "c1", &["n", "m"], true),
            stood(&root, "0123abcd", "c1", &["m", "n"], false),
            stood(&root, "0123abcd", "c2", &["m", "n"], true),
            stood(&root, "0123abcd", "c1", &["m"], true),
            stood(&root, "0123abcd", "c1", &["m", "n", "o"], true),
            stood(&root, "4567", "c1", &["m", "n"], true),
            stood(&root, "../0123abcd", "c1", &["m", "n"], true),
            stood(&root, "89ab", "c1", &["m", "n"], true),
        ];
        let read = kept(&root, "0123abcd");
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            came,
            [
                (a1.clone(), a1.clone()),
                (None, a1),
                (None, none.clone()),
                (None, none.clone()),
                (None, none.clone()),
                (None, none.clone()),
                (None, none.clone()),
                (None, none),
            ],
            "a kept weighing didn't speak for its pass and its files whatever their \
             order, or spoke where main moved them, for another pass, for other files, \
             for another head, for a name that is no commit's or from a file cut short"
        );
        assert_eq!(
            read,
            Some(weighing),
            "a weighing kept isn't read as it was kept"
        );
    }

    #[test]
    fn a_weighing_kept_over_a_day_goes_as_the_next_is_kept() {
        let root = root("old");
        let weighing = |at: u64| Weighing {
            checked: "c1".into(),
            main: "a1".into(),
            shared: files(&["m"]),
            at,
        };
        keep(&root, "0123", &weighing(1000)).unwrap();
        // What holds no time stays: another ask may be writing it.
        fs::write(root.join("weighed").join("ffff.1-0.partial"), "").unwrap();
        fs::create_dir_all(root.join("weighed").join("a-folder")).unwrap();
        // Nor is a link followed to a weighing kept elsewhere.
        fs::write(root.join("elsewhere"), "{\"at\": 1}\n").unwrap();
        std::os::unix::fs::symlink(root.join("elsewhere"), root.join("weighed").join("a-link"))
            .unwrap();
        keep(&root, "4567", &weighing(1000 + KEPT_FOR)).unwrap();
        let stays = kept(&root, "0123").is_some();
        keep(&root, "89ab", &weighing(1001 + KEPT_FOR)).unwrap();
        let mut left: Vec<String> = fs::read_dir(root.join("weighed"))
            .unwrap()
            .map(|file| file.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            (stays, left),
            (
                true,
                files(&["4567", "89ab", "a-folder", "a-link", "ffff.1-0.partial"])
            ),
            "a weighing kept a day went, one kept a second longer stayed, or what holds \
             no weighing went, a link among it"
        );
    }

    /// What `weigh` was given for each of `asks` of one head, in their
    /// order: whether the build passes and whether main is unmoved.
    /// A build that passes says so as `ready/merged.rs` does.
    fn weighed(root: &Path, asks: &[(bool, bool)]) -> Vec<(Vec<String>, String)> {
        let (shared, named) = (files(&["m"]), files(&["one", "two"]));
        let of = Of {
            commit: "0123abcd",
            checked: "c1",
            shared: &shared,
        };
        let given = RefCell::new(Vec::new());
        for (passes, unmoved) in asks {
            let weigh = |named: &[String], said: &str| {
                given.borrow_mut().push((named.to_vec(), said.to_owned()));
                if *passes {
                    passed_at("0123abcd", "a1", 1000);
                    return ExitCode::SUCCESS;
                }
                ExitCode::FAILURE
            };
            let _ = merges_by(root, &of, (&named, "yes"), &|_| *unmoved, &weigh);
        }
        given.into_inner()
    }

    #[test]
    fn a_head_is_weighed_whole_until_a_build_passes_and_by_the_whole_tree_while_that_stands() {
        let root = root("merges");
        // A build that fails keeps nothing, so the next is whole too;
        // one that passes is kept, and stands at a main that left its
        // files be, but not at one that moved them.
        let given = weighed(
            &root,
            &[(false, true), (true, true), (true, true), (true, false)],
        );
        // Outside a weighing, a build that passes keeps nothing.
        passed_at("4567", "a1", 1000);
        let outside = kept(&root, "4567");
        fs::remove_dir_all(&root).unwrap();
        let whole = (files(&["one", "two"]), "yes".to_owned());
        let stood = (
            Vec::new(),
            "yes; they were built where it landed on a1, and main has moved none of those \
             files since"
                .to_owned(),
        );
        assert_eq!(
            (given, outside),
            (vec![whole.clone(), whole.clone(), stood, whole], None),
            "a head's named checks weren't built until a build of them passed, were built \
             again while that weighing stood, or weren't once main moved its files; or a \
             build outside a weighing was kept as one"
        );
    }
}
