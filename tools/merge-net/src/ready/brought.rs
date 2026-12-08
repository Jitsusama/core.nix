//! A head behind main whose earlier pass main's moves left stale, on a
//! machine that doesn't weigh those moves at the merge, was told to
//! take main in, push and ask again, and only that second ask started
//! its run. The taking in is a merge anyone makes the same way, so
//! `ready` makes it itself where the tree is its to move, and starts
//! the run at the head that makes in the same ask.
//!
//! The tree is its to move where it is the writer's own at the head
//! asked of: at that commit, on a branch, with nothing uncommitted and
//! no full run speaking for the head (`rerun::speaks`). A tree at
//! another commit or with edits is in its writer's hands; one on no
//! branch has nowhere to keep the merge; one a run goes in would have
//! its files moved under that run, and a run of `ready`'s own that
//! didn't pass at the head is its writer's to read first. Each
//! is left as it is and its writer told to take main in, as before,
//! with which of these it was. An asker that says it leaves drafts
//! (`draft::LEAVES`), as lock-follows does, asks on no writer's word
//! and sets its branch afresh each run, so its tree is left too, and
//! nothing is said of why.
//!
//! Main is taken in by a merge, never a rebase: the head's commits
//! stay the ones that were read and that GitHub shows, and the push
//! left to its writer is a plain one. The merge is made as the tree's
//! own git makes any, signed where its config signs and with its
//! hooks. A merge git can't make is taken back, and the writer told to
//! take main in, with git's words.
//!
//! Nothing is pushed: the branch GitHub shows is its writer's to move,
//! and the line says the push that is left and the ask that follows
//! it.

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
    /// Whether every tracked file is as committed.
    pub clean: bool,
    /// Whether a full run speaks for the head: one going in the tree,
    /// or `ready`'s own at the head that goes on or didn't pass.
    pub going: bool,
    /// Whether the asker moves nothing on a writer's word.
    pub leaves: bool,
}

/// The branch `ready` takes main in on, where `tree` is its to move, or
/// why it is left, if its writer is told.
pub fn held<'a>(tree: &Tree<'a>) -> Result<&'a str, Option<String>> {
    if tree.leaves {
        return Err(None);
    }
    let left = |what: &str| {
        Err(Some(format!(
            "merge-net takes origin's main in itself only in a tree at the head asked of, \
             on a branch, with nothing uncommitted and no run that speaks for the head, \
             and {what}"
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
    if !tree.clean {
        return left("this tree holds changes not committed");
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
        Ok((head, dirty))
    });
    let (head, dirty) = match read {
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
        clean: dirty.is_empty(),
        going: asked.going,
        leaves: asked.leaves,
    };
    // Every tree is left until the step that takes main in lands.
    let branch = match held(&tree) {
        Ok(_) | Err(_) => return Brought::Left(None),
    };
    let subject = format!("chore: take main in at {}", short(asked.main));
    let merged = git(&["merge", "--no-ff", "--no-edit", "-m", &subject, asked.main])
        .and_then(|_| git(&["rev-parse", "HEAD"]))
        .and_then(|new| {
            if new == asked.commit {
                Err("git said it merged and made no commit".to_owned())
            } else {
                Ok(new)
            }
        });
    let new = match merged {
        Ok(new) => new,
        Err(why) => return Brought::Left(Some(undone(&git, asked.commit, &why))),
    };
    let (sent, runs) = run(&new);
    let said = taken(asked.main, branch, &new, runs.as_deref());
    Brought::Taken {
        head: new,
        sent,
        said,
    }
}

/// What a writer is told where git couldn't take main in at `commit`,
/// for `why`, once what it began is taken back.
fn undone(git: &dyn Fn(&[&str]) -> Result<String, String>, commit: &str, why: &str) -> String {
    // Git began no merge where it refused before one, so there is none
    // to take back, and whether the tree is as it was is read next.
    let _ = git(&["merge", "--abort"]);
    let as_it_was = git(&["rev-parse", "HEAD"]).is_ok_and(|head| head == commit)
        && git(&["status", "--porcelain", "--untracked-files=no"])
            .is_ok_and(|dirty| dirty.is_empty());
    let left = if as_it_was {
        "and left this tree as it was"
    } else {
        "and this tree may hold a merge half made, which git merge --abort takes back"
    };
    format!(
        "merge-net couldn't take origin's main in here itself, {left}: {}",
        crate::ready::plainly(why)
    )
}

/// What a writer is told once origin's main, `main`, was taken in on
/// `branch` as `new`, with what `runs` says of the run started there,
/// or nothing where that run is left to them.
fn taken(main: &str, branch: &str, new: &str, runs: Option<&str>) -> String {
    let new = short(new);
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
        "merge-net took origin's main, {}, in here itself, as {new} on {}, a merge that \
         isn't pushed: push it, and ask merge-net ready of {new} once its run has passed, \
         where each VM test merge-net needs names runs at that head too; {runs}",
        short(main),
        crate::ready::plainly(branch)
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
                    "merge-net took origin's main, {}, in here itself, as {} on head, a \
                     merge that isn't pushed: push it, and ask merge-net ready of {} once \
                     its run has passed, where each VM test merge-net needs names runs at \
                     that head too; its run goes",
                    short(&main),
                    short(&new),
                    short(&new)
                ),
                head: new,
                sent: true,
            },
            "a writer whose head had main taken in wasn't told the head it made, that it \
             isn't pushed, what to do next and that its run goes"
        );
    }

    #[test]
    fn a_run_left_to_its_writer_is_said_with_the_head_that_took_main_in() {
        let (main, new) = ("b".repeat(40), "c".repeat(40));
        assert_eq!(
            taken(&main, "change", &new, None),
            "merge-net took origin's main, bbbbbbbbbbbb, in here itself, as cccccccccccc on \
             change, a merge that isn't pushed: push it, and ask merge-net ready of \
             cccccccccccc once its run has passed, where each VM test merge-net needs names \
             runs at that head too; run changed-checks at cccccccccccc, committed so it's \
             sent, which builds only what main moved",
            "a writer left to run the head that took main in wasn't told to, at that head"
        );
    }

    #[test]
    fn a_tree_that_isnt_readys_to_move_is_left_as_it_is_and_no_run_started() {
        let (repo, head, main) = tree("brought-left", "ours", "theirs");
        let only = "merge-net takes origin's main in itself only in a tree at the head asked \
                    of, on a branch, with nothing uncommitted and no run that speaks for \
                    the head, and";
        let elsewhere = "f".repeat(40);
        let mut came = vec![
            brought(&repo, &head, &main, [false, true]),
            brought(&repo, &head, &main, [true, false]),
            brought(&repo, &elsewhere, &main, [false, false]),
        ];
        fs::write(repo.join("first"), "edited\n").unwrap();
        came.push(brought(&repo, &head, &main, [false, false]));
        git_in(&repo, &["checkout", "-q", "--", "first"]);
        git_in(&repo, &["switch", "-q", "--detach"]);
        came.push(brought(&repo, &head, &main, [false, false]));
        let stands = git_in(&repo, &["rev-parse", "HEAD"]);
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
                left("this tree is on no branch"),
            ],
            "a tree whose asker leaves it, one a run goes in, one at another commit, one \
             with edits or one on no branch had main taken in or a run started, or its \
             writer wasn't told which it was"
        );
        assert_eq!(stands, head, "a tree left as it is was moved off its head");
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
        for (did, ran) in came {
            let Brought::Left(Some(said)) = did else {
                panic!("a merge git couldn't make wasn't said as the tree left: {did:?}");
            };
            assert!(
                said.starts_with(
                    "merge-net couldn't take origin's main in here itself, and left this \
                     tree as it was: git merge --no-ff"
                ),
                "a merge git couldn't make wasn't said as taken back, with git's words: {said}"
            );
            assert_eq!(
                ran,
                Vec::<String>::new(),
                "a run was started where main wasn't taken in"
            );
        }
    }
}
