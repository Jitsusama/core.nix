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

use std::io::Write;
use std::path::Path;
use std::process::Stdio;

use crate::state::short;
use crate::{git_at, gits};

/// Has git fetch whatever objects of `commit` the repo at `repo`
/// lacks, and says so. Where it can't, that is said and the ask goes
/// on: nix then fails as it would have, naming the object.
pub fn fetched(repo: &Path, commit: &str) {
    let at = short(commit);
    match lacking(repo, commit) {
        Ok(lacking) if lacking.is_empty() => {}
        Ok(lacking) => match fetch(repo, &lacking) {
            Ok(()) => eprintln!(
                "merge-net: this clone lacked {} objects of {at}, which git has fetched for \
                 nix to read",
                lacking.len()
            ),
            Err(why) => eprintln!(
                "merge-net: this clone lacks {} objects of {at}, and git couldn't fetch \
                 them ({why}), so nix may not read it",
                lacking.len()
            ),
        },
        Err(why) => {
            eprintln!("merge-net: whether this clone holds all of {at} couldn't be read ({why})");
        }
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
    let objects = git_at(repo, &asked)?;
    let missing = objects.lines().filter_map(|line| line.strip_prefix('?'));
    Ok(missing.map(str::to_owned).collect())
}

/// Fetches `objects` into the repo at `repo` from the remote its
/// partial clone was cut from, in one fetch, as git itself fetches
/// what it lacks: asking for those objects alone, with no tags, no
/// negotiation, and no file's contents but the ones named.
fn fetch(repo: &Path, objects: &[String]) -> Result<(), String> {
    let from = cut_from(repo)
        .ok_or_else(|| "it names no remote it was cut from as a partial clone".to_owned())?;
    let mut git = gits::git()
        .arg("-C")
        .arg(repo)
        .args(["-c", "fetch.negotiationAlgorithm=noop", "fetch", &from])
        .args([
            "--no-tags",
            "--no-write-fetch-head",
            "--recurse-submodules=no",
        ])
        .args(["--filter=blob:none", "--stdin"])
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
    if let Some(Err(error)) = named {
        return Err(format!("git wasn't told which: {error}"));
    }
    if !ran.status.success() {
        let why = String::from_utf8_lossy(&ran.stderr);
        let last = why.lines().last().unwrap_or("it said nothing");
        return Err(format!("git fetch from {from} failed: {}", last.trim()));
    }
    Ok(())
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
mod tests {
    use std::fs;

    use super::*;
    use crate::tests::{commit, git_in, scratch};

    #[test]
    fn a_partial_clone_is_given_what_a_commit_lacks_and_a_whole_one_fetches_nothing() {
        let from = scratch("whole-from");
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
        let cut = ["clone", "-q", "--filter=blob:none", &url];
        git_in(&from, &[&cut[..], &[clone.to_str().unwrap()]].concat());
        // Main moves two files, and the clone fetches its commits.
        fs::write(from.join("below/more"), "more\n").unwrap();
        git_in(&from, &["add", "-A"]);
        let main = commit(&from, "two\n");
        git_in(&clone, &["fetch", "-q", "origin", "main"]);
        let lacked = lacking(&clone, &main);
        fetched(&clone, &main);
        let lacks = lacking(&clone, &main);
        let whole = lacking(&from, &main);
        let unnamed = fetch(&from, &["0".repeat(40)]);
        // An object the remote doesn't hold is a fetch that fails.
        let refused = fetch(&clone, &["1".repeat(40)]);
        for repo in [&from, &clone] {
            fs::remove_dir_all(repo).unwrap();
        }
        assert_eq!(
            lacked.map(|lacked| lacked.len()),
            Ok(2),
            "a partial clone wasn't told to lack the two files main moved, and those alone"
        );
        assert_eq!(
            lacks,
            Ok(Vec::new()),
            "a partial clone still lacks objects of the commit nix is handed"
        );
        assert_eq!(
            whole,
            Ok(Vec::new()),
            "a whole clone was told to lack objects"
        );
        assert_eq!(
            unnamed,
            Err("it names no remote it was cut from as a partial clone".to_owned()),
            "a clone that is no partial one was fetched into"
        );
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.starts_with("git fetch from origin failed: ")),
            "a fetch git refused was told as done: {refused:?}"
        );
    }
}
