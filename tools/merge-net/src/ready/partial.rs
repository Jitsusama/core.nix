//! A commit made whole for nix to read, in a clone that keeps only
//! some of its objects.
//!
//! A partial clone, as one cut with `--filter=blob:none`, holds a
//! file's contents only once git has read them: git fetches what it
//! lacks as it goes. Nix reads a flake at a commit through a git
//! library of its own, which fetches nothing. On 8 December `ready`,
//! asked in such a tree, fetched origin's main and handed it to nix,
//! which failed on a file main had changed ("object not found - no
//! match for id"), for main and for the merge alike. Asking again
//! ended the same, until the writer had git compare the head with
//! main, which fetched what main had moved; and it came back each
//! time main moved between that and the ask.
//!
//! So before nix is handed main, or the head, git is asked which of
//! the commit's objects this clone lacks and fetches them from the
//! remote it was cut from. What merges the two is made of both, and
//! of what git writes here. A clone that holds everything is asked
//! the one question and fetches nothing.
//!
//! A clone cut without trees lacks the commit's top folder alone
//! until that is fetched, and then the files under it, so git is
//! asked again after each fetch, a few times at the most.

use std::io::Write;
use std::path::Path;
use std::process::Stdio;

use crate::state::short;
use crate::{git_at, gits};

/// How many times git is asked what a commit still lacks and fetches
/// it. A clone cut without trees takes two: the folders, then the
/// files.
const PASSES: usize = 4;

/// Has git fetch whatever objects of `commit` the repo at `repo`
/// lacks, and says so. Where it can't, that is said and the ask goes
/// on: nix then fails as it would have, naming the object.
pub fn fetched(repo: &Path, commit: &str) {
    let at = short(commit);
    match made_whole(repo, commit) {
        Ok(0) => {}
        Ok(count) => eprintln!(
            "merge-net: this clone lacked {count} objects of {at}, which git has fetched \
             for nix and the search of its crates to read"
        ),
        Err(why) => eprintln!(
            "merge-net: this clone may lack objects of {at}, as {why}, so nix or the search \
             of its crates may not read it"
        ),
    }
}

/// Fetches what the repo at `repo` lacks of `commit` until it lacks
/// nothing, and counts what it fetched, or says why it still may.
fn made_whole(repo: &Path, commit: &str) -> Result<usize, String> {
    let mut fetched = 0;
    for _ in 0..PASSES {
        let lacking = lacking(repo, commit)?;
        if lacking.is_empty() {
            return Ok(fetched);
        }
        fetch(repo, &lacking)?;
        fetched += lacking.len();
    }
    match lacking(repo, commit)?.len() {
        0 => Ok(fetched),
        left => Err(format!("it lacks {left} still after {PASSES} fetches")),
    }
}

/// The objects of `commit`, its tree and every file under it, that
/// the repo at `repo` doesn't hold, as git names them. Git is told to
/// print what is missing rather than fetch it one object at a time.
fn lacking(repo: &Path, commit: &str) -> Result<Vec<String>, String> {
    let asked = [
        "rev-list",
        "--objects",
        "--no-walk",
        "--missing=print",
        "--end-of-options",
        commit,
    ];
    missing(&git_at(repo, &asked)?)
}

/// The objects `listed`, what git printed of a commit's, marks as
/// missing. Anything so marked that is no object's name is why not:
/// each goes to a fetch as what to ask the remote for.
fn missing(listed: &str) -> Result<Vec<String>, String> {
    let named = |object: &str| {
        let hex = object.bytes().all(|byte| byte.is_ascii_hexdigit());
        if hex && matches!(object.len(), 40 | 64) {
            Ok(object.to_owned())
        } else {
            Err(format!("git named {object:?} as an object it lacks"))
        }
    };
    let marked = listed.lines().filter_map(|line| line.strip_prefix('?'));
    marked.map(named).collect()
}

/// Fetches `objects` into the repo at `repo` from the remote its
/// partial clone was cut from, in one fetch, as git itself fetches
/// what it lacks: asking for those objects alone, with no tags, no
/// negotiation, no ref moved and nothing asked at a terminal, and
/// with the folders under any folder it names but no file's contents
/// beside the ones named.
fn fetch(repo: &Path, objects: &[String]) -> Result<(), String> {
    let from = cut_from(repo)
        .ok_or_else(|| "it names no remote it was cut from as a partial clone".to_owned())?;
    let mut git = gits::git()
        .arg("-C")
        .arg(repo)
        .args(["-c", "fetch.negotiationAlgorithm=noop", "fetch"])
        .args([
            "--no-tags",
            "--no-write-fetch-head",
            "--recurse-submodules=no",
        ])
        .args(["--filter=blob:none", "--stdin", "--end-of-options", &from])
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("git didn't run: {error}"))?;
    // Dropped once written, so git reads the list's end.
    let named = git.stdin.take().map(|mut names| {
        let list = objects.join("\n") + "\n";
        names.write_all(list.as_bytes())
    });
    let ran = git
        .wait_with_output()
        .map_err(|error| format!("git didn't end: {error}"))?;
    // Git's own reason first: one that ended before it read the list
    // leaves a broken pipe, which says nothing of why.
    if !ran.status.success() {
        let why = String::from_utf8_lossy(&ran.stderr);
        let why: Vec<&str> = why.lines().map(str::trim).collect();
        return Err(format!("git fetch from {from} failed: {}", why.join(" ")));
    }
    match named {
        Some(Err(error)) => Err(format!("git wasn't told which: {error}")),
        _ => Ok(()),
    }
}

/// The remote the partial clone at `repo` was cut from, which
/// promises it the objects it lacks: the first its config marks so,
/// or the one an older git named for the whole clone.
fn cut_from(repo: &Path) -> Option<String> {
    let promised = |line: &str| {
        let (key, value) = line.split_once(' ')?;
        let name = key.strip_prefix("remote.")?.strip_suffix(".promisor")?;
        (value == "true").then(|| name.to_owned())
    };
    // Git ends 1 where no key matches, which is a clone that holds
    // everything, or an older git's.
    let marked = git_at(repo, &["config", "--get-regexp", r"^remote\..*\.promisor$"]);
    let marked = marked.ok().and_then(|said| said.lines().find_map(promised));
    marked.or_else(|| git_at(repo, &["config", "--get", "extensions.partialClone"]).ok())
}

#[cfg(test)]
pub(crate) mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;
    use crate::tests::{commit, git_in, scratch};

    /// A repository that lets a clone leave objects out, holding two
    /// commits, and a clone of it cut with `filter`, which holds none
    /// of the older commit's files.
    pub(crate) fn cut(name: &str, filter: &str) -> (PathBuf, PathBuf) {
        let from = scratch(name);
        git_in(&from, &["config", "uploadpack.allowFilter", "true"]);
        git_in(&from, &["config", "uploadpack.allowAnySHA1InWant", "true"]);
        fs::write(from.join("w"), "zero\n").unwrap();
        fs::create_dir_all(from.join("below")).unwrap();
        fs::write(from.join("below/kept"), "kept\n").unwrap();
        git_in(&from, &["add", "-A"]);
        // An older commit's file, which the clone never holds and no
        // commit asked of has.
        commit(&from, "zero\n");
        commit(&from, "one\n");
        let clone = from.with_extension("clone");
        let _ = fs::remove_dir_all(&clone);
        let url = format!("file://{}", from.display());
        let cut = ["clone", "-q", filter, &url];
        git_in(&from, &[&cut[..], &[clone.to_str().unwrap()]].concat());
        (from, clone)
    }

    /// Main moves two files in `from`, one of them in a folder, and
    /// `clone` fetches its commits: main's commit.
    fn main_moves(from: &Path, clone: &Path) -> String {
        fs::write(from.join("below/more"), "more\n").unwrap();
        git_in(from, &["add", "-A"]);
        let main = commit(from, "two\n");
        git_in(clone, &["fetch", "-q", "origin", "main"]);
        main
    }

    #[test]
    fn a_partial_clone_is_given_what_a_commit_lacks_and_a_whole_one_fetches_nothing() {
        let (from, clone) = cut("whole-from", "--filter=blob:none");
        let main = main_moves(&from, &clone);
        // What a fetch may not move: the clone's refs, its config, and
        // the file a fetch names what it brought in.
        let stands = |repo: &Path| {
            let refs = git_in(repo, &["for-each-ref"]);
            let config = git_in(repo, &["config", "--local", "--list"]);
            let brought = repo.join(".git").join("FETCH_HEAD");
            (refs, config, fs::read_to_string(brought).ok())
        };
        let before = stands(&clone);
        let lacked = lacking(&clone, &main);
        let made = made_whole(&clone, &main);
        let lacks = lacking(&clone, &main);
        let after = stands(&clone);
        let whole = made_whole(&from, &main);
        let unnamed = fetch(&from, &["0".repeat(40)]);
        // An object the remote doesn't hold is a fetch that fails.
        let refused = fetch(&clone, &["1".repeat(40)]);
        for repo in [&from, &clone] {
            fs::remove_dir_all(repo).unwrap();
        }
        assert_eq!(
            (lacked.map(|lacked| lacked.len()), made),
            (Ok(2), Ok(2)),
            "a partial clone wasn't told to lack the two files main moved, and those \
             alone, or they weren't counted as fetched"
        );
        assert_eq!(
            lacks,
            Ok(Vec::new()),
            "a partial clone still lacks objects of the commit nix is handed"
        );
        assert_eq!(
            before, after,
            "the fetch moved a ref of the clone's, its config, or what it last fetched"
        );
        assert_eq!(whole, Ok(0), "a whole clone was told to lack objects");
        assert_eq!(
            unnamed,
            Err("it names no remote it was cut from as a partial clone".to_owned()),
            "a clone that is no partial one was fetched into"
        );
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.starts_with("git fetch from origin failed: ")
                    && why.len() > "git fetch from origin failed: ".len()),
            "a fetch git refused was told as done, or with no reason of git's: {refused:?}"
        );
    }

    // 8 December: in a clone cut without blobs, each weighing of one
    // head asked the remote for 429 commits the rounds and runs kept
    // on that machine named, which other clones had made. Each was a
    // fetch the remote refused, 16 s for one, and an ask that takes
    // 1 min 27 s without them took 25 minutes.
    #[test]
    fn a_commit_a_partial_clone_lacks_is_left_out_and_asked_of_no_remote() {
        let (from, clone) = cut("whole-lacked", "--filter=blob:none");
        // The remote is asked through a program, which leaves a mark.
        let (asker, mark) = (clone.join("asker.sh"), clone.join("asked"));
        fs::write(&asker, format!("touch '{}'\nexit 1\n", mark.display())).unwrap();
        let through = format!("sh '{}'", asker.display());
        git_in(&clone, &["config", "remote.origin.uploadpack", &through]);
        let held = git_in(&clone, &["rev-parse", "HEAD"]);
        let named = ["0123456789abcdef0123456789abcdef01234567".to_owned(), held];
        let said = crate::logged(&clone, &named, &["--format=%H"]);
        let reached = mark.exists();
        for repo in [&from, &clone] {
            fs::remove_dir_all(repo).unwrap();
        }
        assert_eq!(
            said,
            Some(format!("{}\n", named[1])),
            "git didn't say the commit the clone holds, and that one alone"
        );
        assert!(
            !reached,
            "the clone's remote was asked for a commit the clone lacks, which only \
             another clone's round or run names"
        );
    }

    // Its top folder is all such a clone lacks of a commit at first,
    // and the files under it show as lacking only once that is held.
    #[test]
    fn a_clone_cut_without_trees_is_asked_again_until_it_lacks_nothing() {
        let (from, clone) = cut("whole-treeless", "--filter=tree:0");
        let main = main_moves(&from, &clone);
        let lacked = lacking(&clone, &main);
        let made = made_whole(&clone, &main);
        let lacks = lacking(&clone, &main);
        for repo in [&from, &clone] {
            fs::remove_dir_all(repo).unwrap();
        }
        assert_eq!(
            lacked.map(|lacked| lacked.len()),
            Ok(1),
            "a clone cut without trees wasn't told to lack the commit's top folder alone"
        );
        assert!(
            made.as_ref().is_ok_and(|fetched| *fetched > 1) && lacks == Ok(Vec::new()),
            "a clone cut without trees still lacks objects of the commit nix is handed, \
             or one fetch was taken as enough: {made:?} {lacks:?}"
        );
    }

    #[test]
    fn what_git_marks_as_missing_that_is_no_object_is_asked_of_no_remote() {
        let (short, long) = ("a".repeat(40), "0123456789abcdefABCDEF".repeat(3));
        let long = &long[..64];
        let held = format!("{short}\n{short} a path\n");
        assert_eq!(
            missing(&format!("{held}?{short}\n?{long}\n")),
            Ok(vec![short.clone(), long.to_owned()]),
            "the objects git marked as missing weren't those read, each by its name"
        );
        assert_eq!(
            missing(&held),
            Ok(Vec::new()),
            "an object held was read as missing"
        );
        for odd in [
            "refs/heads/main",
            "+refs/heads/*:refs/heads/*",
            &short[1..],
            "",
        ] {
            let read = missing(&format!("?{short}\n?{odd}\n"));
            assert_eq!(
                read,
                Err(format!("git named {odd:?} as an object it lacks")),
                "what is no object's name went on to be asked of a remote"
            );
        }
    }
}
