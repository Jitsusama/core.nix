//! Landing a step too heavy for one push ahead of it, a piece a push, and
//! holding those pieces while Joel is at the machine.

use std::collections::BTreeMap;

use super::pace::Paced;
use super::{NewFile, Recovery, Remote, push, push_ref, remote_tip, unpushed_files};
use crate::backup::Outcome;
use crate::error::{Error, Result};
use crate::held::{self, Held};
use crate::presence::{Sign, Waited};
use crate::repository::Repository;

/// Where a step too heavy for one push lands ahead of it: the machine's
/// branch under landing/, where no machine's chain can be, since every
/// chain is under age/, whatever the machine is called.
pub(super) fn landing_branch(remote: &Remote) -> String {
    format!("landing/{}", remote.branch)
}

/// What landing a step ahead of it came to.
pub(super) enum Ahead {
    /// The step goes in one push.
    NotNeeded,
    /// Everything the step carries is on the remote, and the step goes up
    /// standing on it.
    Landed(Stand),
    /// A piece failed, as the push would have.
    Failed(Recovery),
    /// Pieces are left to land, and wait for Joel to be away, by this
    /// sign of him.
    Waits(Sign),
}

/// Land a step heavier than a piece ahead of it, one piece a push, on a
/// branch of its own, carrying on from the pieces the remote already
/// holds.
///
/// A checkpoint is the whole history in one commit, about 600 MB by
/// November 2026, and one push of it over a busy uplink ran past GitHub's
/// patience every time: on 17 November every try failed with HTTP 408
/// after up to 44 minutes and kept nothing, so nothing landed for 16 hours.
/// A piece a push keeps what got through, and the machine's branch, and so
/// the chain a restore opens, moves only once the whole step is there.
///
/// No piece goes up while Joel is at the machine, asked before each, since
/// the pieces of a checkpoint take as much of his home line's uplink as
/// the run's pace allows, three pieces a minute, for as long as they
/// take: the run ends there, and the next carries on from the pieces
/// landed. A step that `heavy_waits_runs` runs in a row have held
/// lands whether he is there or not (held.rs), and says so when he is. A
/// run that finds him away starts that count again, one past its count
/// too, so it is of runs that met him with none between that didn't, and
/// holds for him again once he is back. A run that has sent a piece past
/// its count with him there sends the rest whatever he does, so its line
/// never says both that the bundle goes up with him there and that it
/// waits. A step past its count whose piece drops with him there stays
/// past it, so a piece dropped on the way doesn't start another wait.
///
/// The count is of runs, not of hours: a machine asleep each night and
/// his all day can hold a bundle for days, each run that finds him away
/// landing what pieces it can before he is back. The desktop says the
/// wait once nothing has landed for two hours (notice.sh).
pub(super) fn land_ahead(
    repository: &Repository,
    remote: &Remote,
    step: &str,
    base: Option<&str>,
    outcome: &mut Outcome,
    paced: &mut Paced,
) -> Result<Ahead> {
    let files = unpushed_files(repository, step, base)?;
    let weight: u64 = files.iter().map(|file| file.size).sum();
    if files.len() < 2 || weight <= remote.limits.piece_size {
        return Ok(Ahead::NotNeeded);
    }
    let landings = landing_commits(repository, step, &files)?;
    let last = landings
        .last()
        .ok_or_else(|| Error::Unexpected(format!("{step} had no pieces to land ahead")))?;
    let stand = stand_commit(repository, step, last)?;
    let branch = landing_branch(remote);
    let tip = match remote_tip(repository.tools(), remote, &branch) {
        Ok(tip) => tip,
        Err(Error::Failed(failure)) => {
            return Ok(Ahead::Failed(Recovery::Unreachable(failure.cause())));
        }
        Err(error) => return Err(error),
    };
    // The landings are made the same way every run, so the remote's tip
    // names one of them when an earlier run landed its pieces, or the
    // stand once one pushed the step itself; any other tip is an earlier
    // step's, which is landed over.
    let landed = if tip.as_deref() == Some(stand.as_str()) {
        landings.len()
    } else {
        tip.as_ref()
            .and_then(|tip| landings.iter().position(|landing| landing == tip))
            .map_or(0, |at| at + 1)
    };
    outcome.pieces_ahead = landings.len();
    outcome.pieces_landed_ahead = landed;
    let held = held::runs(repository, step);
    let limit = remote.limits.heavy_waits_runs;
    let mut overdue = held >= limit;
    let mut sent_with_him_there = false;
    let mut expected = tip;
    for (landing, file) in landings.iter().zip(&files).skip(landed) {
        // The piece's turn is waited for before he is asked after, so a
        // piece never goes up on an answer as old as the wait was long.
        let turn = paced.turn(file.size);
        // No limit at all asks nobody: he is at the machine, asking, and
        // needs no telling.
        if limit > 0 {
            match remote.presence.here() {
                Some(sign) if !overdue => {
                    held::another(repository, step)?;
                    outcome.runs_held = Some(Held {
                        runs: held::runs(repository, step),
                        most: limit,
                    });
                    return Ok(Ahead::Waits(sign));
                }
                Some(sign) if !sent_with_him_there => {
                    outcome.sent_after_waiting = Some(Waited { runs: held, sign });
                    sent_with_him_there = true;
                }
                Some(_) => {}
                None => {
                    held::forget(repository)?;
                    overdue = sent_with_him_there;
                }
            }
        }
        outcome.push_bytes += file.size;
        let pushed =
            turn.push(|| push_ref(repository, remote, &branch, landing, expected.as_deref()));
        match pushed {
            Ok(_) => {}
            Err(Error::Failed(dropped)) if dropped.dropped() => {
                return Ok(Ahead::Failed(Recovery::Unreachable(dropped.cause())));
            }
            Err(Error::Failed(refused)) => {
                return Ok(Ahead::Failed(Recovery::Refused(refused.cause())));
            }
            Err(error) => return Err(error),
        }
        outcome.pieces_landed_ahead += 1;
        expected = Some(landing.clone());
    }
    held::forget(repository)?;
    let over =
        expected.ok_or_else(|| Error::Unexpected(format!("{step} had no pieces to land ahead")))?;
    Ok(Ahead::Landed(Stand {
        commit: stand,
        over,
    }))
}

/// What a step landed ahead of itself goes up standing on: a commit the
/// push moves the landing branch to, and the tip that branch has now.
///
/// A push leaves out what the remote has only through the commits it
/// sends: those whose parents the remote holds. The pieces are a history
/// of their own, which the step's commit doesn't descend from, and a
/// checkpoint doesn't descend from the chain it starts again from either,
/// so a push of the step alone sent every piece again, 600 MB for a
/// checkpoint. The stand's parent is the last piece, so a push carrying it
/// and the step together knows every piece is on the remote already.
///
/// It stands on nothing of the old chain, though doing so would spare the
/// few small files a checkpoint shares with it: a remote that has lost the
/// machine's branch would then be sent the whole old chain, which a
/// checkpoint doesn't need, and as one push, the one this is here to
/// avoid.
pub(super) struct Stand {
    pub(super) commit: String,
    pub(super) over: String,
}

/// The stand on `last`, a step's last piece: the last piece's tree, made as
/// the pieces are, so every run makes the same one.
fn stand_commit(repository: &Repository, step: &str, last: &str) -> Result<String> {
    let tree = repository.git(["rev-parse", &format!("{last}^{{tree}}")])?;
    let who = Who::of(repository, step)?;
    who.commit(
        repository,
        tree.trim(),
        &[last],
        &format!("stand {step} on its pieces"),
    )
}

/// Who made a step and when, which every commit landing it takes, so the
/// same step makes the same commits in every run.
struct Who {
    name: String,
    email: String,
    date: String,
}

impl Who {
    /// Who made `step`, and when.
    fn of(repository: &Repository, step: &str) -> Result<Who> {
        let said = repository.git([
            "show",
            "--no-patch",
            "--format=%an%n%ae%n%ad",
            "--date=raw",
            step,
        ])?;
        let mut lines = said.lines();
        let mut next = || {
            lines
                .next()
                .map(str::to_owned)
                .ok_or_else(|| Error::Unexpected(format!("git show said {said:?} of {step}")))
        };
        Ok(Who {
            name: next()?,
            email: next()?,
            date: next()?,
        })
    }

    /// A commit of `tree` on `parents`, made by them at their time, unsigned.
    fn commit(
        &self,
        repository: &Repository,
        tree: &str,
        parents: &[&str],
        message: &str,
    ) -> Result<String> {
        let mut command = repository.command(["commit-tree", "--no-gpg-sign", tree, "-m", message]);
        for parent in parents {
            command = command.args(["-p", parent]);
        }
        Ok(command
            .env("GIT_AUTHOR_NAME", &self.name)
            .env("GIT_AUTHOR_EMAIL", &self.email)
            .env("GIT_AUTHOR_DATE", &self.date)
            .env("GIT_COMMITTER_NAME", &self.name)
            .env("GIT_COMMITTER_EMAIL", &self.email)
            .env("GIT_COMMITTER_DATE", &self.date)
            .text()?
            .trim()
            .to_owned())
    }
}

/// A step's commits to land ahead of it, each holding one more of its new
/// files than the last.
///
/// Each takes the step's author and date, so the same step makes the same
/// commits in every run, and a run finds the pieces an earlier one landed
/// by the commit the remote names; git then sends none of them again, as it
/// has that commit to tell what the remote holds.
fn landing_commits(repository: &Repository, step: &str, files: &[NewFile]) -> Result<Vec<String>> {
    let who = Who::of(repository, step)?;
    let mut tree = BTreeMap::new();
    let mut parent: Option<String> = None;
    let mut commits = Vec::with_capacity(files.len());
    for (number, file) in files.iter().enumerate() {
        tree.insert(file.path.clone(), file.blob.clone());
        let written = repository.write_tree(&tree)?;
        let message = format!("land {} of {} pieces of {step}", number + 1, files.len());
        let parents: Vec<&str> = parent.as_deref().into_iter().collect();
        let commit = who.commit(repository, &written, &parents, &message)?;
        commits.push(commit.clone());
        parent = Some(commit);
    }
    Ok(commits)
}

/// Take the landing branch away once the step it landed is on the
/// machine's own branch, which holds everything it did, and only while it
/// is still at the tip this run landed.
pub(super) fn take_landing_away(repository: &Repository, remote: &Remote, tip: &str) {
    let reference = format!("refs/heads/{}", landing_branch(remote));
    // A branch left behind costs nothing but a ref: the pieces are the
    // chain's own, and the next step to land ahead lands over it. The
    // push carries nothing, so it is given an ask's time.
    let _ = push(
        repository,
        remote.limits.ask_ends_by,
        &[
            &format!("--force-with-lease={reference}:{tip}"),
            &remote.url,
            &format!(":{reference}"),
        ],
    );
}
