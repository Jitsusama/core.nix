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
//! The merge is weighed before the tree is touched (`brought/way.rs`).
//! One that clashes is made by no one here, and neither is one that
//! would write where a file that isn't committed stands. That tree's
//! writer is told the files, and to move or commit them and ask
//! again, as the last thing said (`Brought::Stuck`): a merge by hand
//! loses them the same way.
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
//! left to its writer is a plain one. The merge made is the tree that
//! was weighed, committed as the merge of the head and main and signed
//! where the tree's config signs commits, by whichever key its signer
//! picks with no terminal to ask at, waited on as long as it takes; no
//! hook of a commit's runs. It is the merge of the commit asked of,
//! weighed from that commit and never from wherever the tree's head
//! has got to, and a head that moved meanwhile is moved nowhere.
//!
//! The tree is then moved to it by a fast-forward that is told to
//! write over no file git ignores. Two settings of the asker's would
//! make another merge of it, the branch's merge options and the
//! strategy named for a merge of two heads, as `-s ours` in either
//! does, so both are set for this one move, through the environment:
//! a branch's name may hold what an option on the command line is cut
//! at. A tree that has git verify what it merges is left to its
//! writer, since the check would land on the merge made here, which
//! the writer's own key signs, and main would go in unverified. A
//! hook the tree runs after a merge runs as after one by hand.
//!
//! Git refuses the move whole or makes it whole: no merge is ever
//! left under way, so none is taken back. A tree whose commit git
//! refused is as it was, and its writer takes main in by hand. One
//! whose move git refused holds what git named, as a file made since
//! the tree was read, and a merge by hand loses that: its line is the
//! last said (`Brought::Stuck`). That the tree is about to be moved
//! is said first, so an ask stopped part-way leaves nothing
//! unannounced. What it made is read back, and a head that isn't that
//! merge starts no run. Where the tree isn't as it was after a
//! refusal, or its head isn't the merge, the line says so and is the
//! last said too: taking main in is no step for a tree in an unknown
//! state.
//!
//! Nothing is pushed: the branch GitHub shows is its writer's to move,
//! and the line says the push that is left and the ask that follows
//! it. On a Mac no gate is seen going and no run can be started, so
//! the merge is made and its writer told to run the head it made.

use std::path::Path;

use crate::going::Gate;
use crate::ready::plainly;
use crate::state::short;

mod way;

use way::{clear, in_the_way, weighed};

/// Git as this asks it, in the asking tree.
type Git<'a> = dyn Fn(&[&str]) -> Result<String, String> + 'a;

/// What `ready` did for a head behind main whose earlier pass no
/// longer speaks for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Brought {
    /// The tree is left as it is, with why where its writer is told.
    Left(Option<String>),
    /// Taking main in by hand is no next step: the tree was moved and
    /// isn't as it was, doesn't hold the merge that was meant, holds
    /// files a merge would write over, or git refused the move. What
    /// its writer is told, and all they are told.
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
    if let Some(why) = verifies(&git) {
        return Brought::Left(Some(why));
    }
    let merge = match weighed(asked.folder, asked.commit, asked.main) {
        Ok(merge) => merge,
        Err(why) => return Brought::Left(Some(why)),
    };
    let way = match clear(&git, asked.folder, &merge.writes) {
        Ok(way) => way,
        Err(why) => return Brought::Left(Some(why)),
    };
    if !way.is_empty() {
        return Brought::Stuck(in_the_way(&way, merge.clash.as_deref()));
    }
    if let Some(clash) = merge.clash {
        return Brought::Left(Some(format!(
            "merge-net takes origin's main in itself only where git merges it with no \
             clash, and merging it here clashes{clash}"
        )));
    }
    let merges = || merged(asked, branch, &merge.tree);
    moved(&git, asked, branch, &merges, run)
}

/// Why the tree `git` reads is left for a setting of its own, if it
/// is: one that has git verify the signature of what it merges. The
/// move made here would be checked in main's place, and passes
/// wherever the writer's own key signs, so main would go in with the
/// check its writer set never made of it.
fn verifies(git: &Git) -> Option<String> {
    let set = git(&[
        "config",
        "--type=bool",
        "--default",
        "false",
        "--get",
        "merge.verifySignatures",
    ]);
    match set {
        Ok(set) if set == "false" => None,
        Ok(_) => Some(
            "merge-net takes origin's main in itself only where git isn't set to verify \
             what it merges, and merge.verifySignatures is set in this tree, which the \
             merge made here would pass in main's place"
                .to_owned(),
        ),
        Err(why) => Some(format!(
            "merge-net couldn't read this tree's config, so it takes origin's main in \
             for no one here: {}",
            plainly(&why)
        )),
    }
}

/// Why a merge wasn't made, in git's words.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Unmade {
    /// Nothing in the tree was asked to move: git couldn't commit the
    /// merge, or the tree's head was no longer the commit asked of.
    Uncommitted(String),
    /// Git committed the merge and refused to move the tree to it.
    Unmoved(String),
}

/// Make the merge `asked` names with `merge`, which gives the commit
/// it moved the tree to, on `branch` in the tree `git` reads, and
/// start the run at that head with `run`.
fn moved(
    git: &Git,
    asked: &Asked,
    branch: &str,
    merge: &dyn Fn() -> Result<String, Unmade>,
    run: &dyn Fn(&str) -> (bool, Option<String>),
) -> Brought {
    eprintln!(
        "merge-net: taking origin's main, {}, in on {} here, by a merge",
        short(asked.main),
        plainly(branch)
    );
    let new = match merge() {
        Ok(new) => new,
        Err(why) => return undone(git, asked.commit, &why),
    };
    if let Err(amiss) = made(git, &new) {
        return Brought::Stuck(format!(
            "merge-net merged origin's main in here as {}, and {amiss}, so it starts no \
             run: read git log here before anything else is done in this tree",
            short(&new)
        ));
    }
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

/// Commit `tree` as the merge of the head and main `asked` names, and
/// move the tree asked from, on `branch`, to that commit, which is
/// given; or what git said where it made or moved nothing.
fn merged(asked: &Asked, branch: &str, tree: &str) -> Result<String, Unmade> {
    let asks = || {
        let mut git = crate::gits::git();
        git.arg("-C").arg(asked.folder);
        git
    };
    let ended = |mut git: std::process::Command| {
        git.output()
            .map_err(|error| Unmade::Uncommitted(format!("running git: {error}")))
    };
    let ran = |arguments: &[&str]| {
        let mut git = asks();
        git.args(arguments);
        ended(git)
    };
    let words = |ran: &std::process::Output| {
        let said: Vec<String> = [&ran.stdout, &ran.stderr]
            .into_iter()
            .map(|words| String::from_utf8_lossy(words).trim().to_owned())
            .filter(|words| !words.is_empty())
            .collect();
        said.join("; ")
    };
    // A merge is signed where commits are, which plumbing isn't told
    // by config. A setting git can't read is no leave to sign nothing.
    let signs = ran(&[
        "config",
        "--type=bool",
        "--default",
        "false",
        "--get",
        "commit.gpgsign",
    ])?;
    if !signs.status.success() {
        return Err(Unmade::Uncommitted(format!(
            "git couldn't say whether commits are signed here: {}",
            words(&signs)
        )));
    }
    let signs = String::from_utf8_lossy(&signs.stdout).trim() == "true";
    let subject = format!("chore: take main in at {}", short(asked.main));
    let mut commit = vec!["commit-tree"];
    if signs {
        commit.push("-S");
    }
    commit.extend(["-p", asked.commit, "-p", asked.main, "-m", &subject, tree]);
    let made = ran(&commit)?;
    let new = String::from_utf8_lossy(&made.stdout).trim().to_owned();
    if !made.status.success() || new.is_empty() {
        return Err(Unmade::Uncommitted(format!(
            "git couldn't commit the merge of {}: {}",
            short(asked.main),
            words(&made)
        )));
    }
    // The fast-forward takes any head the merge comes after, and one
    // that slipped back meanwhile is its writer's doing, not undone.
    let head = ran(&["rev-parse", "HEAD"])?;
    let head = String::from_utf8_lossy(&head.stdout).trim().to_owned();
    if head != asked.commit {
        return Err(Unmade::Uncommitted(format!(
            "this tree's head moved to {} while the merge was weighed",
            short(&head)
        )));
    }
    let mut forward = asks();
    forward.args(["merge", "--ff-only", "--no-overwrite-ignore", "--quiet"]);
    forward.arg(&new);
    // An asker's own settings by the environment keep their places.
    let set = std::env::var("GIT_CONFIG_COUNT")
        .ok()
        .and_then(|count| count.parse::<usize>().ok())
        .unwrap_or(0);
    let unsteered = [
        (format!("branch.{branch}.mergeoptions"), ""),
        ("pull.twohead".to_owned(), "ort"),
    ];
    forward.env("GIT_CONFIG_COUNT", (set + unsteered.len()).to_string());
    for (place, (key, value)) in unsteered.iter().enumerate() {
        forward
            .env(format!("GIT_CONFIG_KEY_{}", set + place), key)
            .env(format!("GIT_CONFIG_VALUE_{}", set + place), value);
    }
    let moved = ended(forward)?;
    if moved.status.success() {
        return Ok(new);
    }
    Err(Unmade::Unmoved(format!(
        "git made the merge of {} as {} and wouldn't move this tree to it; where git \
         names a file, move it away or commit it, then ask merge-net ready again, since \
         a merge by hand before that may lose it: {}",
        short(asked.main),
        short(&new),
        words(&moved)
    )))
}

/// That the head of the tree `git` reads is `new`, the merge this ask
/// made, or what is amiss: a hook, or a hand in the tree meanwhile,
/// may have left another.
fn made(git: &Git, new: &str) -> Result<(), String> {
    let head = git(&["rev-parse", "HEAD"]).map_err(|why| {
        format!(
            "this tree's head couldn't be read after it ({})",
            plainly(&why)
        )
    })?;
    if head == new {
        return Ok(());
    }
    Err(format!(
        "this tree's head is {}, not that merge",
        short(&head)
    ))
}

/// What became of a tree at `commit` where git couldn't take main in,
/// for `why`. Git makes the move whole or not at all, so the tree is
/// read to be as it was, and said as that only where it is. A move
/// git refused is said last and alone: what git named stands in a
/// merge by hand's way too. What is read is the head and what git
/// tracks, so that much is all a refused move is said to have left.
fn undone(git: &Git, commit: &str, why: &Unmade) -> Brought {
    let as_it_was = under_way(git).is_none()
        && git(&["rev-parse", "HEAD"]).is_ok_and(|head| head == commit)
        && git(&["status", "--porcelain", "--untracked-files=no"])
            .is_ok_and(|dirty| dirty.is_empty());
    let (Unmade::Uncommitted(said) | Unmade::Unmoved(said)) = why;
    let said = plainly(said);
    if !as_it_was {
        return Brought::Stuck(format!(
            "merge-net couldn't take origin's main in here itself, and this tree isn't \
             as it was: it was at {} with nothing uncommitted, and git status says how \
             it stands now; merge-net does nothing more here: {said}",
            short(commit)
        ));
    }
    match why {
        Unmade::Uncommitted(_) => Brought::Left(Some(format!(
            "merge-net couldn't take origin's main in here itself, and left this tree as \
             it was: {said}"
        ))),
        Unmade::Unmoved(_) => Brought::Stuck(format!(
            "merge-net couldn't take origin's main in here itself, and this tree's head \
             and the files git tracks are as they were: {said}"
        )),
    }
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
