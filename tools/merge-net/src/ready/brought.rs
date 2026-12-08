//! A head behind main whose earlier pass main's moves left stale, on a
//! machine that doesn't weigh those moves at the merge, was told to
//! take main in, push and ask again, and only that second ask started
//! its run. The taking in is a merge anyone makes the same way, so
//! `ready` makes it itself where the tree is its to move, and starts
//! the run at the head that makes in the same ask.
//!
//! The tree is its to move where it is the writer's own at the head
//! asked of: at that commit, on a branch of its own, asked from its
//! top, with nothing uncommitted, no merge under way and no full run
//! speaking for the head (`rerun::speaks`) or going anywhere in it. A
//! tree at another commit, with edits or half merged is in its
//! writer's hands; one on no branch has nowhere to keep the merge, and
//! one on main would be told to push to main; the merge moves the
//! whole tree, so an ask from below the top is left, and a gate
//! started below it counts as going in it; one a run goes in would
//! have its files moved under that run, and a run of `ready`'s own
//! that didn't pass at the head is its writer's to read first. Each is
//! left as it is and its writer told to take main in, as before, with
//! which of these it was.
//!
//! The merge is weighed before the tree is touched, by `git
//! merge-tree`, which writes objects and moves nothing. One that
//! clashes is made by no one here. Neither is one that would write
//! where a file that isn't committed stands, at a path the merge adds
//! or at a folder on the way to it: git refuses to write over one it
//! doesn't ignore, and writes over one it does without a word. That
//! tree's writer is told the file, and to move or commit it before
//! main is taken in, since a merge by hand loses it the same way.
//!
//! A program's own clone is left too, and nothing is said of why. An
//! asker that says it leaves drafts (`draft::LEAVES`), as lock-follows
//! does, asks on no writer's word and sets its branch afresh each run.
//! A lock-follows installed before it learned to say so asks with no
//! word of its own, so a branch under its prefix (`ITS_OWN`) is left
//! whoever asks: its gate and its marks are for the head it asked of.
//! The prefix is the one core's home module gives unless a machine
//! names another, and such a machine's older install isn't known here.
//!
//! Main is taken in by a merge, never a rebase: the head's commits
//! stay the ones that were read and that GitHub shows, and the push
//! left to its writer is a plain one. The merge is made by the tree's
//! own git under its own config: signed where that signs, by whichever
//! key its signer picks with no terminal to ask at, with its hooks,
//! and under no bound. That it is about to be made is said first, so
//! an ask stopped part-way leaves nothing unannounced. What it made is
//! read back, and a head that isn't the merge of the commit asked of
//! and main starts no run. A merge git can't finish, as where a hook
//! or its signer fails, is taken back where the merge under way is the
//! one this ask began, and the writer told to take main in, with git's
//! words. Two asks in one tree at once can each take the other's merge
//! for its own, which leaves the tree as it was. Where the tree isn't
//! as it was after either, the line says so and what it was, and is the last
//! said (`Brought::Stuck`): taking main in is no step for a tree in
//! an unknown state.
//!
//! Nothing is pushed: the branch GitHub shows is its writer's to move,
//! and the line says the push that is left and the ask that follows
//! it. On a Mac no gate is seen going and no run can be started, so
//! the merge is made and its writer told to run the head it made.

use std::path::Path;

use crate::going::Gate;
use crate::ready::merged::{conflicting, named};
use crate::ready::plainly;
use crate::state::short;

/// Git as this asks it, in the asking tree.
type Git<'a> = dyn Fn(&[&str]) -> Result<String, String> + 'a;

/// What `ready` did for a head behind main whose earlier pass no
/// longer speaks for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Brought {
    /// The tree is left as it is, with why where its writer is told.
    Left(Option<String>),
    /// The tree was moved and isn't as it was, or doesn't hold the
    /// merge that was meant: what its writer is told, and all they
    /// are told.
    Stuck(String),
    /// Main was taken in as `head`: whether this ask sent that head to
    /// run, and what its writer is told.
    Taken {
        head: String,
        sent: bool,
        said: String,
    },
}

impl Brought {
    /// This, with `before` said ahead of what a writer is told where
    /// main was taken in.
    #[must_use]
    pub fn after(self, before: &str) -> Self {
        match self {
            Self::Taken { head, sent, said } => Self::Taken {
                head,
                sent,
                said: format!("{before}; {said}"),
            },
            other @ (Self::Left(_) | Self::Stuck(_)) => other,
        }
    }
}

/// The asking tree, as `ready` reads it before it moves it.
#[derive(Debug)]
pub struct Tree<'a> {
    /// The commit `ready` was asked about.
    pub asked: &'a str,
    /// The tree's head now.
    pub head: &'a str,
    /// The branch it is on, if it is on one.
    pub branch: Option<&'a str>,
    /// What in the tree itself stands in a merge's way, if anything
    /// does (`amiss`).
    pub amiss: Option<&'static str>,
    /// Whether a full run speaks for the head: one going in the tree,
    /// or `ready`'s own at the head that goes on or didn't pass.
    pub going: bool,
    /// Whether the asker moves nothing on a writer's word.
    pub leaves: bool,
}

/// The prefix of the branches lock-follows makes, as core's home
/// module names them.
const ITS_OWN: &str = "lock-follows/";

/// The branch `ready` takes main in on, where `tree` is its to move, or
/// why it is left, if its writer is told.
pub fn held<'a>(tree: &Tree<'a>) -> Result<&'a str, Option<String>> {
    if tree.leaves {
        return Err(None);
    }
    let left = |what: &str| {
        Err(Some(format!(
            "merge-net takes origin's main in itself only in a tree at the head asked of, \
             on a branch of its own, asked from its top, with nothing uncommitted, no \
             merge under way and no run that speaks for the head, and {what}"
        )))
    };
    if tree.head != tree.asked {
        return left(&format!(
            "this tree is at {}, not {}",
            short(tree.head),
            short(tree.asked)
        ));
    }
    let Some(branch) = tree.branch else {
        return left("this tree is on no branch");
    };
    if branch.starts_with(ITS_OWN) {
        return Err(None);
    }
    if branch == "main" {
        return left("this tree is on main, which no change merges from");
    }
    if let Some(amiss) = tree.amiss {
        return left(amiss);
    }
    if tree.going {
        return left(
            "a run goes in this tree, or merge-net's own run at this head goes on or \
             didn't pass",
        );
    }
    Ok(branch)
}

/// What bringing a head up is asked: the change at `commit`, behind
/// origin's main at `main`, in the tree at `folder`, where a full run
/// speaks for the head (`going`) or not, by an asker that `leaves` its
/// tree or not.
pub struct Asked<'a> {
    pub folder: &'a Path,
    pub commit: &'a str,
    pub main: &'a str,
    pub going: bool,
    pub leaves: bool,
}

/// Take main in at the head `asked` names, in its tree, where that tree
/// is `ready`'s to move, and start its run with `run`, which says
/// whether this ask sent the new head to run and what its writer is
/// told of that run.
pub fn bring(asked: &Asked, run: &dyn Fn(&str) -> (bool, Option<String>)) -> Brought {
    let git = |arguments: &[&str]| crate::git_at(asked.folder, arguments);
    let read = git(&["rev-parse", "HEAD"]).and_then(|head| {
        let dirty = git(&["status", "--porcelain", "--untracked-files=no"])?;
        let below = git(&["rev-parse", "--show-prefix"])?;
        Ok((head, dirty, below))
    });
    let (head, dirty, below) = match read {
        Ok(read) => read,
        Err(why) => {
            return Brought::Left(Some(format!(
                "merge-net couldn't read this tree, so it takes origin's main in for no one \
                 here: {}",
                plainly(&why)
            )));
        }
    };
    // A tree on no branch has no name to give, which is no failure.
    // The name is read whole: a short one gains `heads/` where a tag
    // is named the same, and would pass for another branch.
    let whole = git(&["symbolic-ref", "--quiet", "HEAD"]).ok();
    let tree = Tree {
        asked: asked.commit,
        head: &head,
        branch: whole
            .as_deref()
            .and_then(|whole| whole.strip_prefix("refs/heads/")),
        amiss: amiss(&below, under_way(&git).is_some(), &dirty),
        going: asked.going,
        leaves: asked.leaves,
    };
    let branch = match held(&tree) {
        Ok(branch) => branch,
        Err(why) => return Brought::Left(why),
    };
    let merge = match weighed(asked.folder, asked.main) {
        Ok(merge) => merge,
        Err(why) => return Brought::Left(Some(why)),
    };
    if let Err(why) = clear(&git, asked.folder, &merge.writes) {
        return Brought::Left(Some(why));
    }
    if let Some(clash) = merge.clash {
        return Brought::Left(Some(format!(
            "merge-net takes origin's main in itself only where git merges it with no \
             clash, and merging it here clashes{clash}"
        )));
    }
    let merges = || merged(asked.folder, asked.main);
    moved(&git, asked, branch, &merges, run)
}

/// Make the merge `asked` names with `merge`, on `branch` in the tree
/// `git` reads, and start the run at the head it made with `run`.
fn moved(
    git: &Git,
    asked: &Asked,
    branch: &str,
    merge: &dyn Fn() -> Result<(), String>,
    run: &dyn Fn(&str) -> (bool, Option<String>),
) -> Brought {
    eprintln!(
        "merge-net: taking origin's main, {}, in on {} here, by a merge",
        short(asked.main),
        plainly(branch)
    );
    if let Err(why) = merge() {
        return undone(git, (asked.commit, asked.main), &why);
    }
    let new = match made(git, asked.commit, asked.main) {
        Ok(new) => new,
        Err(amiss) => {
            return Brought::Stuck(format!(
                "merge-net merged origin's main in here, and {amiss}, so it starts no run: \
                 read git log here before anything else is done in this tree"
            ));
        }
    };
    let (sent, runs) = run(&new);
    let said = taken(asked.main, branch, &new, runs.as_deref());
    Brought::Taken {
        head: new,
        sent,
        said,
    }
}

/// What in a tree stands in a merge's way: an ask made `below` its
/// top, a merge under way, or `dirty` files, as git names each.
fn amiss(below: &str, merging: bool, dirty: &str) -> Option<&'static str> {
    if !below.is_empty() {
        Some("the ask was made below this tree's top")
    } else if merging {
        Some("a merge is under way in this tree, which is its writer's to finish or end")
    } else if !dirty.is_empty() {
        Some("this tree holds changes not committed")
    } else {
        None
    }
}

/// The commit being merged in the tree `git` reads, which git names
/// only while a merge is under way.
fn under_way(git: &Git) -> Option<String> {
    git(&["rev-parse", "--quiet", "--verify", "MERGE_HEAD"]).ok()
}

/// What merging origin's main into a tree's head makes, weighed with
/// nothing in the tree moved.
struct Weighed {
    /// Each path the merge holds that the head doesn't, or holds as
    /// another kind of file: where git writes what wasn't there.
    writes: Vec<String>,
    /// Where the merge clashes, as a refusal names the files, if it
    /// does.
    clash: Option<String>,
}

/// What merging `main` into the head of the tree at `folder` makes, or
/// what its writer is told where git can't say. A merge that clashes
/// writes too, its markers and what either side left, so its paths are
/// read all the same.
fn weighed(folder: &Path, main: &str) -> Result<Weighed, String> {
    let unweighed = |why: &str| {
        format!(
            "merge-net couldn't weigh the merge of origin's main here, so it takes main \
             in for no one here: {}",
            plainly(why.trim())
        )
    };
    let ran = |arguments: &[&str]| {
        crate::gits::git()
            .arg("-C")
            .arg(folder)
            .args(arguments)
            .output()
            .map_err(|error| unweighed(&format!("running git: {error}")))
    };
    let merged = ran(&[
        "merge-tree",
        "--write-tree",
        "--name-only",
        "-z",
        "HEAD",
        main,
    ])?;
    let said = String::from_utf8_lossy(&merged.stdout);
    let tree = said.split('\0').next().unwrap_or_default();
    let clash = match merged.status.code() {
        Some(0) if !tree.is_empty() => None,
        // A clash exits 1 and writes a tree with its markers in.
        Some(1) if !tree.is_empty() => Some(conflicting(&said)),
        _ => return Err(unweighed(&String::from_utf8_lossy(&merged.stderr))),
    };
    let adds = ["--name-only", "-z", "--no-renames", "--diff-filter=AT"];
    let differs = ran(&[&["diff"], &adds[..], &["HEAD", tree]].concat())?;
    if !differs.status.success() {
        return Err(unweighed(&String::from_utf8_lossy(&differs.stderr)));
    }
    // Each name as git gave it: one that isn't text can't be asked
    // after, so nothing is made of the rest either.
    let writes = differs
        .stdout
        .split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
        .map(|name| String::from_utf8(name.to_vec()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| unweighed("a file the merge writes has a name that isn't text"))?;
    Ok(Weighed { writes, clash })
}

/// That no file that isn't committed stands, in the tree at `folder`,
/// where the merge `writes`, or what its writer is told. Git writes
/// over such a file where it ignores it, and a file is its writer's
/// whether git heeds it or not; one git doesn't ignore it would refuse
/// the merge for, which is said here first, the same way. A file
/// stands in the way at the path itself or at a folder on the way to
/// it, which git clears to make the folder; a folder where a file is
/// written does where anything in it isn't committed. What stands
/// there is asked of git, which knows a file committed under a name
/// the filesystem holds as another.
fn clear(git: &Git, folder: &Path, writes: &[String]) -> Result<(), String> {
    let unread = |why: String| {
        format!(
            "merge-net couldn't read what stands where the merge of origin's main writes, \
             so it takes main in for no one here: {}",
            plainly(&why)
        )
    };
    for file in writes {
        let above = file.match_indices('/').map(|(cut, _)| &file[..cut]);
        for at in above.chain([file.as_str()]) {
            match folder.join(at).symlink_metadata() {
                // Nothing stands here, nor below.
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
                Err(error) => return Err(unread(format!("{at}: {error}"))),
                Ok(found) if found.is_dir() && at.len() < file.len() => continue,
                Ok(_) => {}
            }
            let others = [
                "--literal-pathspecs",
                "ls-files",
                "-z",
                "--others",
                "--",
                at,
            ];
            let stands = git(&others).map_err(unread)?;
            if let Some(other) = stands.split('\0').find(|other| !other.is_empty()) {
                return Err(format!(
                    "merge-net takes origin's main in itself only where the merge writes \
                     over no file that isn't committed, and it would over {} in this tree: \
                     move it away or commit it before main is taken in, since git writes \
                     over a file it ignores without a word",
                    named(other)
                ));
            }
            // What stands here is committed, and git's to move.
            break;
        }
    }
    Ok(())
}

/// Merge `main` into the branch checked out in `folder`, or what git
/// said on either stream: a clash is told on the first.
fn merged(folder: &Path, main: &str) -> Result<(), String> {
    let subject = format!("chore: take main in at {}", short(main));
    let ran = crate::gits::git()
        .arg("-C")
        .arg(folder)
        .args(["merge", "--no-ff", "--no-edit", "-m", &subject, main])
        .output()
        .map_err(|error| format!("running git: {error}"))?;
    if ran.status.success() {
        return Ok(());
    }
    let said: Vec<String> = [&ran.stdout, &ran.stderr]
        .into_iter()
        .map(|words| String::from_utf8_lossy(words).trim().to_owned())
        .filter(|words| !words.is_empty())
        .collect();
    Err(format!(
        "git merge of {} failed: {}",
        short(main),
        said.join("; ")
    ))
}

/// The head the merge of `commit` and `main` left in the tree `git`
/// reads, or what is amiss where its head isn't that merge: a hook, or
/// a hand in the tree meanwhile, may have left another. It is asked
/// with each of its parents, so one with a third isn't taken for it.
fn made(git: &Git, commit: &str, main: &str) -> Result<String, String> {
    let read = git(&["rev-list", "--parents", "--max-count=1", "HEAD"]).map_err(|why| {
        format!(
            "this tree's head couldn't be read after it ({})",
            plainly(&why)
        )
    })?;
    let mut names = read.split_whitespace();
    let new = names.next().unwrap_or_default();
    if !new.is_empty() && names.eq([commit, main]) {
        return Ok(new.to_owned());
    }
    Err(format!(
        "this tree's head isn't the merge of {} and {} that makes",
        short(commit),
        short(main)
    ))
}

/// What became of a tree where git couldn't take `main` in at `commit`,
/// for `why`, once what this ask began is taken back. No merge was
/// under way before (`held`), so one of `main` that is now is this
/// ask's; one of another commit is a hand's, or another ask's, begun
/// since, and is left.
fn undone(git: &Git, (commit, main): (&str, &str), why: &str) -> Brought {
    let aborted = if under_way(git).as_deref() == Some(main) {
        git(&["merge", "--abort"]).map(|_| ())
    } else {
        Ok(())
    };
    let as_it_was = aborted.is_ok()
        && under_way(git).is_none()
        && git(&["rev-parse", "HEAD"]).is_ok_and(|head| head == commit)
        && git(&["status", "--porcelain", "--untracked-files=no"])
            .is_ok_and(|dirty| dirty.is_empty());
    let why = plainly(why);
    if as_it_was {
        return Brought::Left(Some(format!(
            "merge-net couldn't take origin's main in here itself, and left this tree as it \
             was: {why}"
        )));
    }
    let back = aborted.err().map_or_else(String::new, |back| {
        format!(", as taking the merge back failed ({})", plainly(&back))
    });
    Brought::Stuck(format!(
        "merge-net couldn't take origin's main in here itself, and this tree isn't as it \
         was{back}: it was at {} with nothing uncommitted, and git status says how it \
         stands now; merge-net does nothing more here: {why}",
        short(commit)
    ))
}

/// What a writer is told once origin's main, `main`, was taken in on
/// `branch` as `new`, with what `runs` says of the run started there,
/// or nothing where that run is left to them.
fn taken(main: &str, branch: &str, new: &str, runs: Option<&str>) -> String {
    let new = short(new);
    let branch = plainly(branch);
    let runs = runs.map_or_else(
        || {
            format!(
                "run changed-checks at {new}, committed so it's sent, which builds only \
                 what main moved"
            )
        },
        str::to_owned,
    );
    format!(
        "merge-net took origin's main, {}, in here itself, as {new} on {branch}, a merge \
         that isn't pushed: push {branch}, and ask merge-net ready of {new} once its run \
         has passed; each VM test merge-net needs names runs at {new} too, in another \
         tree or here once that run has ended; {runs}",
        short(main)
    )
}

/// Bring the head at `commit` up to origin's main at `main` in the
/// tree asked from, as `bring` does, starting its run as `ready`
/// starts any (`rerun::offer`).
pub fn here(commit: &str, main: &str) -> Brought {
    let gates = crate::going::folder()
        .map(|folder| crate::going::gates(&folder))
        .unwrap_or_default();
    // An asker in a folder that can't be named has no tree to move.
    let Ok(folder) = std::env::current_dir() else {
        return Brought::Left(None);
    };
    let asked = Asked {
        folder: &folder,
        commit,
        main,
        going: crate::rerun::speaks(commit) || within(&gates, &folder, &crate::going::alive),
        leaves: std::env::var_os(super::draft::LEAVES).is_some(),
    };
    bring(&asked, &|head| {
        let offered = crate::rerun::offer(&folder, head, &gates);
        (offered.sent, offered.said)
    })
}

/// Whether one of `gates` that is `alive` goes anywhere in the tree at
/// `folder`: one started below its top builds the tree a merge moves.
fn within(gates: &[Gate], folder: &Path, alive: &dyn Fn(&Gate) -> bool) -> bool {
    gates
        .iter()
        .any(|gate| gate.folder.starts_with(folder) && alive(gate))
}

#[cfg(test)]
mod tests;
