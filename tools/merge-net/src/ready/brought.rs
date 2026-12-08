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
//! speaking for the head (`rerun::speaks`). A tree at another commit,
//! with edits or half merged is in its writer's hands; one on no
//! branch has nowhere to keep the merge, and one on main would be told
//! to push to main; a gate is found going by the folder it was started
//! in, and the merge moves the whole tree, so an ask from below the
//! top would miss one; one a run goes in would have its files moved
//! under that run, and a run of `ready`'s own that didn't pass at the
//! head is its writer's to read first. Each is left as it is and its
//! writer told to take main in, as before, with which of these it was.
//!
//! A program's own clone is left too, and nothing is said of why. An
//! asker that says it leaves drafts (`draft::LEAVES`), as lock-follows
//! does, asks on no writer's word and sets its branch afresh each run.
//! A lock-follows installed before it learned to say so asks with no
//! word of its own, so a branch under its prefix (`ITS_OWN`) is left
//! whoever asks: its gate and its marks are for the head it asked of.
//!
//! Main is taken in by a merge, never a rebase: the head's commits
//! stay the ones that were read and that GitHub shows, and the push
//! left to its writer is a plain one. The merge is made as the tree's
//! own git makes any, by a hand or not: signed where its config signs,
//! with its hooks, under no bound, and writing over an ignored file
//! that stands where main adds one. What it made is read back, and a
//! head that isn't the merge of the commit asked of and main starts no
//! run. A merge git can't make is taken back where git began one, and
//! the writer told to take main in, with git's words; where the tree
//! isn't as it was after that, the line says so and what it was.
//!
//! Nothing is pushed: the branch GitHub shows is its writer's to move,
//! and the line says the push that is left and the ask that follows
//! it. On a Mac no gate is seen going and no run can be started, so
//! the merge is made and its writer told to run the head it made.

use std::path::Path;

use crate::state::short;

/// What `ready` did for a head behind main whose earlier pass no
/// longer speaks for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Brought {
    /// The tree is left as it is, with why where its writer is told.
    Left(Option<String>),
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
            left @ Self::Left(_) => left,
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
                crate::ready::plainly(&why)
            )));
        }
    };
    // A tree on no branch has no name to give, which is no failure.
    let branch = git(&["symbolic-ref", "--quiet", "--short", "HEAD"]).ok();
    let tree = Tree {
        asked: asked.commit,
        head: &head,
        branch: branch.as_deref(),
        amiss: amiss(&below, merging(&git), &dirty),
        going: asked.going,
        leaves: asked.leaves,
    };
    let branch = match held(&tree) {
        Ok(branch) => branch,
        Err(why) => return Brought::Left(why),
    };
    if let Err(why) = merged(asked.folder, asked.main) {
        return Brought::Left(Some(undone(&git, asked.commit, &why)));
    }
    // What git made is read back: a hook, or a hand in the tree
    // meanwhile, may have left another head than the merge.
    let made = git(&["log", "-1", "--format=%H %P"]).unwrap_or_default();
    let parents = format!(" {} {}", asked.commit, asked.main);
    let new = made
        .strip_suffix(parents.as_str())
        .filter(|new| !new.is_empty());
    let Some(new) = new else {
        return Brought::Left(Some(format!(
            "merge-net merged origin's main in here, and this tree's head isn't the merge \
             of {} and {} that makes, so it starts no run: read git log here before \
             anything else is done in this tree",
            short(asked.commit),
            short(asked.main)
        )));
    };
    let (sent, runs) = run(new);
    let said = taken(asked.main, branch, new, runs.as_deref());
    Brought::Taken {
        head: new.to_owned(),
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
        Some("a merge is under way in this tree")
    } else if !dirty.is_empty() {
        Some("this tree holds changes not committed")
    } else {
        None
    }
}

/// Whether a merge is under way in the tree `git` reads: git names the
/// commit being merged only while one is.
fn merging(git: &dyn Fn(&[&str]) -> Result<String, String>) -> bool {
    git(&["rev-parse", "--quiet", "--verify", "MERGE_HEAD"]).is_ok()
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

/// What a writer is told where git couldn't take main in at `commit`,
/// for `why`, once what it began is taken back. No merge was under way
/// before (`held`), so one that is now is this ask's to take back.
fn undone(git: &dyn Fn(&[&str]) -> Result<String, String>, commit: &str, why: &str) -> String {
    let aborted = if merging(git) {
        git(&["merge", "--abort"]).map(|_| ())
    } else {
        Ok(())
    };
    let as_it_was = aborted.is_ok()
        && git(&["rev-parse", "HEAD"]).is_ok_and(|head| head == commit)
        && git(&["status", "--porcelain", "--untracked-files=no"])
            .is_ok_and(|dirty| dirty.is_empty());
    let why = crate::ready::plainly(why);
    if as_it_was {
        return format!(
            "merge-net couldn't take origin's main in here itself, and left this tree as it \
             was: {why}"
        );
    }
    let back = aborted.err().map_or_else(String::new, |back| {
        format!(
            ", as taking the merge back failed ({})",
            crate::ready::plainly(&back)
        )
    });
    format!(
        "merge-net couldn't take origin's main in here itself, and this tree isn't as it \
         was{back}: it was at {} with nothing uncommitted, and git status says how it \
         stands now; merge-net does nothing more here: {why}",
        short(commit)
    )
}

/// What a writer is told once origin's main, `main`, was taken in on
/// `branch` as `new`, with what `runs` says of the run started there,
/// or nothing where that run is left to them.
fn taken(main: &str, branch: &str, new: &str, runs: Option<&str>) -> String {
    let new = short(new);
    let branch = crate::ready::plainly(branch);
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
        going: crate::rerun::speaks(commit),
        leaves: std::env::var_os(super::draft::LEAVES).is_some(),
    };
    bring(&asked, &|head| {
        let offered = crate::rerun::offer(&folder, head, &gates);
        (offered.sent, offered.said)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ready::merged::tests::apart;
    use crate::tests::git_in;
    use std::cell::RefCell;
    use std::fs;
    use std::path::PathBuf;

    /// A tree named for `name` on the branch `head`, whose one commit
    /// adds `ours` on a main that has since added `theirs`, with the
    /// head's commit and main's. Its own config names who commits,
    /// signs nothing and runs no hook, since the merge is made by the
    /// git `ready` runs, which heeds its asker's config.
    fn tree(name: &str, ours: &str, theirs: &str) -> (PathBuf, String, String) {
        let (repo, main, head) = apart(name, (theirs, "theirs\n"), (ours, "ours\n"));
        for [key, value] in [
            ["user.name", "t"],
            ["user.email", "t@t"],
            ["commit.gpgsign", "false"],
            ["core.hooksPath", "/dev/null"],
        ] {
            git_in(&repo, &["config", key, value]);
        }
        (repo, head, main)
    }

    /// What `bring` did in `repo` for `commit` behind `main`, where a
    /// run is `going` or not and the asker `leaves` its tree or not,
    /// with each head it started a run at.
    fn brought(repo: &Path, commit: &str, main: &str, set: [bool; 2]) -> (Brought, Vec<String>) {
        let ran = RefCell::new(Vec::new());
        let asked = Asked {
            folder: repo,
            commit,
            main,
            going: set[0],
            leaves: set[1],
        };
        let did = bring(&asked, &|head| {
            ran.borrow_mut().push(head.to_owned());
            (true, Some("its run goes".to_owned()))
        });
        (did, ran.into_inner())
    }

    #[test]
    fn main_is_taken_in_on_the_branch_of_a_tree_at_the_head_and_its_run_started_there() {
        let (repo, head, main) = tree("brought-taken", "ours", "theirs");
        let (did, ran) = brought(&repo, &head, &main, [false, false]);
        let new = git_in(&repo, &["rev-parse", "HEAD"]);
        let made = [
            git_in(&repo, &["log", "-1", "--format=%P"]),
            git_in(&repo, &["log", "-1", "--format=%s"]),
            git_in(&repo, &["symbolic-ref", "--short", "HEAD"]),
            git_in(&repo, &["status", "--porcelain"]),
            git_in(&repo, &["ls-files"]),
        ];
        let _ = fs::remove_dir_all(&repo);
        assert_eq!(
            made,
            [
                format!("{head} {main}"),
                format!("chore: take main in at {}", short(&main)),
                "head".to_owned(),
                String::new(),
                "first\nours\ntheirs".to_owned(),
            ],
            "main wasn't taken in by a merge of the head and main, on the head's branch, \
             that leaves the tree holding both and nothing uncommitted"
        );
        assert_eq!(
            ran,
            [new.as_str()],
            "the run wasn't started once, at the head that took main in"
        );
        assert_eq!(
            did,
            Brought::Taken {
                said: format!(
                    "merge-net took origin's main, {}, in here itself, as {new} on head, a \
                     merge that isn't pushed: push head, and ask merge-net ready of {new} \
                     once its run has passed; each VM test merge-net needs names runs at \
                     {new} too, in another tree or here once that run has ended; its run \
                     goes",
                    short(&main),
                    new = short(&new)
                ),
                head: new,
                sent: true,
            },
            "a writer whose head had main taken in wasn't told the head it made, that it \
             isn't pushed, what to do next and that its run goes"
        );
    }

    #[test]
    fn a_tree_that_isnt_as_it_was_after_a_failed_merge_is_said_with_what_it_was() {
        let commit = "a".repeat(40);
        // Git as it answers where a merge is under way and taking it
        // back fails, and where none is and the head has moved.
        let held = |arguments: &[&str]| match arguments[0] {
            "merge" => Err("index.lock\nis held".to_owned()),
            _ => Ok("a".repeat(40)),
        };
        let moved = |arguments: &[&str]| match arguments[..] {
            ["rev-parse", "HEAD"] => Ok("d".repeat(40)),
            _ => Err("none".to_owned()),
        };
        let begins = "merge-net couldn't take origin's main in here itself, and this tree \
                      isn't as it was";
        let ends = "it was at aaaaaaaaaaaa with nothing uncommitted, and git status says \
                    how it stands now; merge-net does nothing more here: git said no";
        assert_eq!(
            [
                undone(&held, &commit, "git said no"),
                undone(&moved, &commit, "git said no"),
            ],
            [
                format!("{begins}, as taking the merge back failed (index.lock is held): {ends}"),
                format!("{begins}: {ends}"),
            ],
            "a tree a failed merge left otherwise than it was wasn't said so, with why \
             taking it back failed and what the tree was"
        );
    }

    #[test]
    fn what_is_said_before_a_merge_is_said_only_where_main_was_taken_in() {
        let taken = Brought::Taken {
            head: "new".to_owned(),
            sent: false,
            said: "main was taken in".to_owned(),
        };
        let left = Brought::Left(Some("the tree was left".to_owned()));
        assert_eq!(
            [
                taken.after("it passed before"),
                left.clone().after("it passed before")
            ],
            [
                Brought::Taken {
                    head: "new".to_owned(),
                    sent: false,
                    said: "it passed before; main was taken in".to_owned(),
                },
                left,
            ],
            "what stands before a merge's line wasn't said ahead of it, or was said of a \
             tree that was left"
        );
    }

    #[test]
    fn a_run_left_to_its_writer_is_said_with_the_head_that_took_main_in() {
        let (main, new) = ("b".repeat(40), "c".repeat(40));
        assert_eq!(
            taken(&main, "change", &new, None),
            "merge-net took origin's main, bbbbbbbbbbbb, in here itself, as cccccccccccc on \
             change, a merge that isn't pushed: push change, and ask merge-net ready of \
             cccccccccccc once its run has passed; each VM test merge-net needs names runs \
             at cccccccccccc too, in another tree or here once that run has ended; run \
             changed-checks at cccccccccccc, committed so it's sent, which builds only \
             what main moved",
            "a writer left to run the head that took main in wasn't told to, at that head"
        );
    }

    #[test]
    fn a_tree_that_isnt_readys_to_move_is_left_as_it_is_and_no_run_started() {
        let (repo, head, main) = tree("brought-left", "ours", "theirs");
        let only = "merge-net takes origin's main in itself only in a tree at the head asked \
                    of, on a branch of its own, asked from its top, with nothing \
                    uncommitted, no merge under way and no run that speaks for the head, \
                    and";
        let elsewhere = "f".repeat(40);
        let mut came = vec![
            brought(&repo, &head, &main, [false, true]),
            brought(&repo, &head, &main, [true, false]),
            brought(&repo, &elsewhere, &main, [false, false]),
        ];
        fs::write(repo.join("first"), "edited\n").unwrap();
        came.push(brought(&repo, &head, &main, [false, false]));
        git_in(&repo, &["checkout", "-q", "--", "first"]);
        fs::create_dir(repo.join("below")).unwrap();
        came.push(brought(&repo.join("below"), &head, &main, [false, false]));
        // A merge of the writer's own, begun and not yet committed.
        git_in(&repo, &["merge", "-q", "--no-ff", "--no-commit", &main]);
        came.push(brought(&repo, &head, &main, [false, false]));
        let theirs = repo.join(".git/MERGE_HEAD").exists();
        git_in(&repo, &["merge", "--abort"]);
        git_in(&repo, &["switch", "-qc", "lock-follows/nixpkgs-0a1b2c3d"]);
        came.push(brought(&repo, &head, &main, [false, false]));
        git_in(&repo, &["switch", "-q", "main"]);
        came.push(brought(&repo, &main, &main, [false, false]));
        git_in(&repo, &["switch", "-q", "--detach", &head]);
        came.push(brought(&repo, &head, &main, [false, false]));
        let stands = [
            git_in(&repo, &["rev-parse", "HEAD"]),
            git_in(&repo, &["rev-list", "--all", "--merges", "--count"]),
        ];
        let _ = fs::remove_dir_all(&repo);
        let left = |what: &str| (Brought::Left(Some(format!("{only} {what}"))), Vec::new());
        assert_eq!(
            came,
            [
                (Brought::Left(None), Vec::new()),
                left(
                    "a run goes in this tree, or merge-net's own run at this head goes on \
                     or didn't pass"
                ),
                left(&format!(
                    "this tree is at {}, not ffffffffffff",
                    short(&head)
                )),
                left("this tree holds changes not committed"),
                left("the ask was made below this tree's top"),
                left("a merge is under way in this tree"),
                (Brought::Left(None), Vec::new()),
                left("this tree is on main, which no change merges from"),
                left("this tree is on no branch"),
            ],
            "a tree whose asker leaves it, one a run goes in, one at another commit, one \
             with edits, one asked from below its top, one half merged, one on a branch \
             of lock-follows' or on main, or one on no branch had main taken in or a run \
             started, or its writer wasn't told which it was"
        );
        assert!(
            theirs,
            "the writer's own merge was taken back by an ask that left the tree"
        );
        assert_eq!(
            stands,
            [head, "0".to_owned()],
            "a tree left as it is was moved off its head, or a merge was made in it"
        );
    }

    #[test]
    fn a_merge_git_cant_make_is_taken_back_and_the_tree_left_as_it_was() {
        // Both sides add the same file, which git can't merge; and a
        // file of nobody's stands where main's would land, which git
        // refuses before it begins.
        let (clash, clashed, onto) = tree("brought-clash", "w", "w");
        let (way, stood, main) = tree("brought-way", "ours", "theirs");
        fs::write(way.join("theirs"), "nobody's\n").unwrap();
        let came = [
            brought(&clash, &clashed, &onto, [false, false]),
            brought(&way, &stood, &main, [false, false]),
        ];
        let after = [
            git_in(&clash, &["rev-parse", "HEAD"]),
            git_in(&clash, &["status", "--porcelain"]),
            git_in(&way, &["rev-parse", "HEAD"]),
            fs::read_to_string(way.join("theirs")).unwrap_or_default(),
        ];
        let half = clash.join(".git/MERGE_HEAD").exists();
        let _ = fs::remove_dir_all(&clash);
        let _ = fs::remove_dir_all(&way);
        assert_eq!(
            after,
            [clashed, String::new(), stood, "nobody's\n".to_owned()],
            "a tree git couldn't merge main into wasn't left at its head with nothing \
             changed, or a file of nobody's was written over"
        );
        assert!(!half, "a merge git couldn't make was left half made");
        for ((did, ran), words) in came.into_iter().zip(["CONFLICT", "theirs"]) {
            let Brought::Left(Some(said)) = did else {
                panic!("a merge git couldn't make wasn't said as the tree left: {did:?}");
            };
            let begins = "merge-net couldn't take origin's main in here itself, and left \
                          this tree as it was: git merge of ";
            assert!(
                said.starts_with(begins) && said.contains(words),
                "a merge git couldn't make wasn't said as taken back, with git's own words \
                 of what stood in its way ({words}): {said}"
            );
            assert_eq!(
                ran,
                Vec::<String>::new(),
                "a run was started where main wasn't taken in"
            );
        }
    }
}
