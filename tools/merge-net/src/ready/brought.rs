//! A head behind main whose earlier pass main's moves left stale, on a
//! machine that doesn't weigh those moves at the merge, was told to
//! take main in, push and ask again, and only that second ask started
//! its run. The taking in is a merge anyone makes the same way, so
//! `ready` makes it itself where the tree is its to move, and starts
//! the run at the head that makes in the same ask, for an asker that
//! asks it to: any other is told how to, once nothing else would have
//! left its tree as it is (`unasked.rs`).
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
//! which of these it was. A merge by hand writes over a file git
//! ignores as the merge made here would, so what stands in the way of
//! merging main into such a tree's own head is read for it all the
//! same, and said with why it was left, as the last thing said
//! (`left`): its writer moves or commits what is named and asks
//! again, and is told to take main in once nothing stands there.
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
//! has got to. The head and its branch are read again before the
//! move, and a tree that moved meanwhile, to another commit or off
//! its branch, is moved nowhere and said as one that isn't as it was
//! (`Unmade::Elsewhere`); the moment
//! between that reading and the move is git's own to guard, which
//! carries a head forward only to a commit that comes after it.
//!
//! The tree is then moved to it by a fast-forward that is told to
//! write over no file git ignores. Two settings of the asker's would
//! make another merge of it, the branch's merge options and the
//! strategy named for a merge of two heads, as `-s ours` in either
//! does, so both are set for this one move, as the last settings git
//! reads, above any the asker's environment carries, and the branch's
//! by a variable's name: a branch's name may hold what a setting
//! written whole on the command line is cut at. A setting that asks
//! for more than the plain merge is its writer's to have heeded, so
//! such a tree is left to its writer, once nothing stands in the
//! merge's way: one that has git verify what it merges, since the
//! check would land on the merge made here, which the writer's own
//! key signs, and main would go in unverified; one set to take only
//! fast-forwards, where a merge of main by hand is refused, unless
//! its branch's own options say how it goes forward; one that names
//! another strategy first for a merge of two heads; and one whose
//! branch sets merge options other than how a merge is told and
//! whether it may fast-forward (`heeded`); and one set, or marking
//! a file the merge makes of both, to merge another way (`unheeded`
//! in `way.rs`; one no plain merge is made in is weighed by none).
//! A hook the tree runs after a merge runs as after one by hand.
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

mod unasked;
mod way;

use way::{clashing, clear, in_the_way, stands_here, stands_too, unheeded, weighed};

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
/// tree or not, and that asked for main to be taken in (`takes`) or
/// only whether the head merges.
pub struct Asked<'a> {
    pub folder: &'a Path,
    pub commit: &'a str,
    pub main: &'a str,
    pub going: bool,
    pub leaves: bool,
    pub takes: bool,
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
        Err(why) => return left(asked, &head, why),
    };
    let merge = match weighed(asked.folder, asked.commit, asked.main) {
        Ok(merge) => merge,
        // The way went unread with the merge, and is said as that.
        Err(why) => return Brought::Left(Some(format!("{why}; {UNKNOWN}"))),
    };
    let way = match clear(&git, asked.folder, &merge.writes) {
        Ok(way) => way,
        Err(why) => return Brought::Left(Some(why)),
    };
    if !way.is_empty() {
        return Brought::Stuck(in_the_way(&way, merge.clash.as_deref()));
    }
    // After the way is read: a tree left here is told to take main in
    // by hand, which loses what stands in the way.
    if let Some(why) = set_otherwise(&git, branch) {
        return Brought::Left(Some(why));
    }
    if let Some(clash) = merge.clash {
        let said = clashing(&clash, &git, asked.commit, asked.main);
        return Brought::Left(Some(said));
    }
    // After the clash, whose files its writer needs for the merge by hand.
    if let Some(why) = unheeded(&git, asked.commit, asked.main) {
        return Brought::Left(Some(why));
    }
    // Last, so only an asker whose tree would have been moved is told.
    if !asked.takes {
        return Brought::Left(Some(unasked::unasked(branch)));
    }
    let merges = || merged(asked, branch, &merge.tree, &crate::gits::git);
    moved(&git, asked, branch, &merges, run)
}

/// What is said of a tree whose merge couldn't be weighed, after why.
const UNKNOWN: &str = "so whether a merge by hand writes over a file here isn't known";

/// A tree `ready` doesn't move, for `why`, where its writer is told.
/// They are then told to take main in by hand, and git writes over a
/// file it ignores without a word, by hand as here. So what stands in
/// the way of merging main into the tree's own `head`, which is the
/// merge its writer would make there, is read from the tree's top all
/// the same, and said after why. In a tree at the commit asked of it
/// is the last thing said: they move or commit it and ask again,
/// since a line names only so many files. A tree at another commit
/// may have nothing to do with the head, as a clone an ask is made
/// from, so there it is said, with the same word to ask again before
/// main is taken in there, and how the head takes main in is said
/// still. A way that can't be read is said after why as that, and
/// main is still theirs to take in.
fn left(asked: &Asked, head: &str, why: Option<String>) -> Brought {
    let Some(why) = why else {
        return Brought::Left(None);
    };
    let top = crate::git_at(asked.folder, &["rev-parse", "--show-toplevel"]);
    let stands = top.and_then(|top| {
        let top = Path::new(&top);
        let git = |arguments: &[&str]| crate::git_at(top, arguments);
        let merge = weighed(top, head, asked.main)?;
        clear(&git, top, &merge.writes)
    });
    match stands {
        Ok(way) if way.is_empty() => Brought::Left(Some(why)),
        Ok(way) if head == asked.commit => Brought::Stuck(format!("{why}; {}", stands_too(&way))),
        Ok(way) => Brought::Left(Some(format!("{why}; {}", stands_here(&way, asked.commit)))),
        Err(unread) => Brought::Left(Some(format!("{why}; {}, {UNKNOWN}", plainly(&unread)))),
    }
}

/// The merge options of a branch's own that ask nothing of the merge
/// made here: how it is told, whether it may fast-forward, which a
/// merge of two heads that each hold work never does, and what a
/// merge does unasked. The message is merge-net's own, so an edit of
/// it is among them.
const HEEDED: [&str; 22] = [
    "--ff",
    "--no-ff",
    "--commit",
    "--no-squash",
    "--edit",
    "-e",
    "--no-edit",
    "--log",
    "--no-log",
    "--stat",
    "--no-stat",
    "-n",
    "--summary",
    "--no-summary",
    "--quiet",
    "-q",
    "--verbose",
    "-v",
    "--progress",
    "--no-progress",
    "--no-signoff",
    "--no-verify-signatures",
];

/// Whether `option`, a merge option of a branch's own, asks nothing
/// of the merge made here: one of `HEEDED`, or how many commits a
/// merge's message tells of.
fn heeded(option: &str) -> bool {
    HEEDED.contains(&option)
        || option
            .strip_prefix("--log=")
            .is_some_and(|count| count.parse::<u32>().is_ok())
}

/// The strategies git names for the plain merge of two heads.
const PLAIN: [&str; 2] = ["ort", "recursive"];

/// Every strategy git itself knows by name: a list that names any
/// other, or leaves a name empty, is one git makes no merge by.
const KNOWN: [&str; 6] = ["ort", "recursive", "resolve", "octopus", "ours", "subtree"];

/// The merge options by which a branch says itself whether a merge
/// may fast-forward, which git heeds over the tree's own setting.
const FORWARDS: [&str; 2] = ["--ff", "--no-ff"];

/// Why the tree `git` reads, on `branch`, is left for a setting of its
/// own, if it is. One has git verify the signature of what it merges:
/// the move made here would be checked in main's place, and passes
/// wherever the writer's own key signs, so main would go in with the
/// check its writer set never made of it. One takes only
/// fast-forwards: git refuses a merge of main there by hand, and the
/// merge made here would land one all the same, unless the branch's
/// own options say how it goes forward, which git heeds first. The
/// others ask for another merge than the plain one, by the strategy
/// the tree names first for a merge of two heads, which git tries
/// first and keeps where it merges with no clash, as the one made
/// here does, though it makes no merge by a list that names a
/// strategy it doesn't know; or by a merge option of the branch's, or
/// for a check or a stop before it lands: the move heeds none of
/// them, so what its writer set would be passed over without a word.
fn set_otherwise(git: &Git, branch: &str) -> Option<String> {
    let unread = |why: &str| {
        Some(format!(
            "merge-net couldn't read this tree's config, so it takes origin's main in \
             for no one here: {}",
            plainly(why)
        ))
    };
    let verify = [
        "config",
        "--type=bool",
        "--default",
        "false",
        "--get",
        "merge.verifySignatures",
    ];
    match git(&verify) {
        Ok(set) if set == "false" => {}
        Ok(_) => {
            return Some(
                "merge-net takes origin's main in itself only where git isn't set to \
                 verify what it merges, and merge.verifySignatures is set in this tree, \
                 which the merge made here would pass in main's place"
                    .to_owned(),
            );
        }
        Err(why) => return unread(&why),
    }
    // A strategy list set to nothing is one git makes no merge by, so
    // one not set at all is read as the plain one, apart from it.
    let set = |key: &str, unset: &str| git(&["config", "--default", unset, "--get", key]);
    let key = format!("branch.{branch}.mergeoptions");
    let read = (
        set(&key, ""),
        set("merge.ff", ""),
        set("pull.twohead", PLAIN[0]),
    );
    let (options, forward, strategy) = match read {
        (Ok(options), Ok(forward), Ok(strategy)) => (options, forward, strategy),
        (Err(why), _, _) | (_, Err(why), _) | (_, _, Err(why)) => return unread(&why),
    };
    let says = options
        .split_whitespace()
        .any(|option| FORWARDS.contains(&option));
    if forward == "only" && !says {
        return Some(
            "merge-net takes origin's main in itself only by a merge, and merge.ff is \
             set to only in this tree, where git refuses a merge of main, so it is \
             taken in there by a rebase"
                .to_owned(),
        );
    }
    // Git cuts the list at each single space, and dies on a name it
    // doesn't know, an empty one between two spaces among them.
    let names: Vec<&str> = strategy.split(' ').collect();
    let plain = names.first().is_some_and(|first| PLAIN.contains(first))
        && names.iter().all(|name| KNOWN.contains(name));
    if !plain {
        let list = if strategy.is_empty() {
            "nothing".to_owned()
        } else {
            plainly(&strategy)
        };
        return Some(format!(
            "merge-net takes origin's main in itself only by the plain merge, and this \
             tree's strategies for a merge of two heads (pull.twohead is {list}) name \
             another first, or one git doesn't know, which the merge made here wouldn't \
             heed"
        ));
    }
    let other: Vec<&str> = options
        .split_whitespace()
        .filter(|option| !heeded(option))
        .collect();
    if other.is_empty() {
        return None;
    }
    Some(format!(
        "merge-net takes origin's main in itself only by the plain merge, and this \
         branch's own merge options ({}) ask for {}, which the merge made here \
         wouldn't heed",
        plainly(&key),
        plainly(&other.join(" "))
    ))
}

/// Why a merge wasn't made, in git's words.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Unmade {
    /// Nothing in the tree was asked to move: git couldn't commit the
    /// merge, or read the tree again.
    Uncommitted(String),
    /// Nothing in the tree was asked to move: it was no longer at the
    /// commit asked of, on its branch, and so isn't as it was.
    Elsewhere(String),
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

/// The variable the move reads the branch's merge options from, set
/// to nothing.
const UNSTEERED: &str = "MERGE_NET_NO_MERGE_OPTIONS";

/// Commit `tree` as the merge of the head and main `asked` names, and
/// move the tree asked from, on `branch`, to that commit, which is
/// given; or what git said where it made or moved nothing. Git is
/// asked by `git`, the command that runs it.
fn merged(
    asked: &Asked,
    branch: &str,
    tree: &str,
    git: &dyn Fn() -> std::process::Command,
) -> Result<String, Unmade> {
    let asks = || {
        let mut git = git();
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
    // The fast-forward takes any head the merge comes after, on
    // whichever branch the tree is on: one that slipped back or was
    // switched meanwhile is its writer's doing, not undone.
    let head = ran(&["rev-parse", "--verify", "HEAD"])?;
    if !head.status.success() {
        return Err(Unmade::Uncommitted(format!(
            "this tree's head couldn't be read again before it was moved: {}",
            words(&head)
        )));
    }
    let head = String::from_utf8_lossy(&head.stdout).trim().to_owned();
    // A tree on no branch has no name to give, and is one that moved.
    let on = ran(&["symbolic-ref", "--quiet", "HEAD"])?;
    let on = String::from_utf8_lossy(&on.stdout).trim().to_owned();
    let on = on.strip_prefix("refs/heads/");
    if head != asked.commit || on != Some(branch) {
        return Err(Unmade::Elsewhere(format!(
            "this tree moved to {}, on {}, while the merge was weighed",
            short(&head),
            on.map_or_else(|| "no branch".to_owned(), plainly)
        )));
    }
    // Each is the last setting git reads, above any an asker's
    // environment carries. The branch's is named by a variable: its
    // name may hold the sign a setting written whole is cut at.
    let unsteered = format!("--config-env=branch.{branch}.mergeoptions={UNSTEERED}");
    let mut forward = asks();
    forward
        .env(UNSTEERED, "")
        .args([&unsteered, "-c", "pull.twohead=ort"])
        .args(["merge", "--ff-only", "--no-overwrite-ignore", "--quiet"])
        .arg(&new);
    let moved = ended(forward)?;
    if moved.status.success() {
        return Ok(new);
    }
    Err(Unmade::Unmoved(format!(
        "git made the merge of {} as {} and wouldn't move this tree to it ({})",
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
/// tracks, so that much is all a refused move is said to have left;
/// a tree found on another branch, or on none, isn't as it was
/// whatever those read.
/// What to do comes after git's words, which end on git's own advice
/// to remove the files before a merge, and where git names no file
/// of the tree's, as with its index held by another git, asking
/// again is all there is to do.
fn undone(git: &Git, commit: &str, why: &Unmade) -> Brought {
    let as_it_was = !matches!(why, Unmade::Elsewhere(_))
        && under_way(git).is_none()
        && git(&["rev-parse", "HEAD"]).is_ok_and(|head| head == commit)
        && git(&["status", "--porcelain", "--untracked-files=no"])
            .is_ok_and(|dirty| dirty.is_empty());
    let (Unmade::Uncommitted(said) | Unmade::Elsewhere(said) | Unmade::Unmoved(said)) = why;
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
        Unmade::Uncommitted(_) | Unmade::Elsewhere(_) => Brought::Left(Some(format!(
            "merge-net couldn't take origin's main in here itself, and left this tree as \
             it was: {said}"
        ))),
        Unmade::Unmoved(_) => Brought::Stuck(format!(
            "merge-net couldn't take origin's main in here itself, and this tree's head \
             and the files git tracks are as they were: {said}; ask merge-net ready \
             again once any file of this tree's that git names there is moved away or \
             committed, since a merge by hand before that may lose it"
        )),
    }
}

/// What a writer is told once origin's main, `main`, was taken in on
/// `branch` as `new`, with what `runs` says of the run started there,
/// or nothing where that run is left to them. A run seen going is
/// waited for by an ask made from this folder (`turn.rs`), so only one
/// left to the writer is to have passed before they ask (council
/// 000060, F31). What `runs` says may be of no run: a manager that
/// gave no answer was sent no start. So the line promises a wait only
/// for a run that goes (000063, F57).
fn taken(main: &str, branch: &str, new: &str, runs: Option<&str>) -> String {
    let new = short(new);
    let branch = plainly(branch);
    let asks = if runs.is_some() {
        ", which waits for a run of merge-net's own seen going at it from this folder"
    } else {
        " once its run has passed"
    };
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
         that isn't pushed: push {branch}, and ask merge-net ready of {new}{asks}; each \
         VM test merge-net needs names runs at {new} too, in another tree or here once \
         that run has ended; {runs}",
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
        takes: unasked::takes(std::env::var_os(unasked::TAKES).as_ref()),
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
