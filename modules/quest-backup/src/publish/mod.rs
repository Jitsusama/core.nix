//! Publishing the chain: sealing what's new, pushing it onto this machine's
//! own branch, settling a push that was refused, and carrying on a chain a
//! rebuilt machine's repository has lost. A step too heavy for one push
//! lands ahead of itself in pieces (ahead.rs), every push waits for the
//! pace the run keeps (pace.rs), and a push the remote refused is settled
//! by what it holds now (settle.rs).

mod ahead;
mod pace;
mod settle;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crate::backup::{Outcome, PushesOver};
use crate::chain::{CARRIER, FETCH, Limits, OWED, PUSHED, Plugins, REPLACED, open_chain, seal};
use crate::error::{Error, Result};
use crate::presence::{Presence, Sign, Waiting};
use crate::repository::{BRANCH, Repository};
use crate::run::Tools;
use crate::scratch::Scratch;
use ahead::{Ahead, Stand, land_ahead, landing_branch, take_landing_away};
use pace::Paced;
use settle::{Retry, Settling, push_again, recover_push};

/// What git ls-remote --exit-code exits with when the remote has no such
/// ref.
const NO_SUCH_REF: i32 = 2;

/// Where the chain goes: a branch of its own, and what seals and opens it.
///
/// With a branch of its own, machines and anything else on the repository,
/// such as the README on its default branch, never meet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Remote {
    pub url: String,
    pub branch: String,
    pub recipients: Vec<String>,
    /// What opens the chain, for a machine carrying on one its repository
    /// has lost, as a rebuilt one does.
    pub identities: Vec<PathBuf>,
    pub limits: Limits,
    /// The signs of Joel at the machine, while nothing heavy goes up.
    pub presence: Presence,
}

/// What tells git never to ask at the terminal for what its helpers
/// don't give it, and to fail saying so. A git given a time runs in a
/// group of its own (run/), which the terminal stops when it asks, so
/// asked there it would sit out its time and read as out of reach.
const NEVER_ASKS: (&str, &str) = ("GIT_TERMINAL_PROMPT", "0");

/// The commit the remote's branch names, or None when there's no branch.
fn remote_head(tools: &Tools, remote: &Remote) -> Result<Option<String>> {
    remote_tip(tools, remote, &remote.branch)
}

/// The commit a branch of the remote names, or None when there's no such
/// branch. Read from the line that names the branch itself: git lists
/// every ref whose name ends in the one asked for, so on a repository
/// others can push to, a branch named to end in this one would otherwise
/// answer for it.
fn remote_tip(tools: &Tools, remote: &Remote, branch: &str) -> Result<Option<String>> {
    // Every run asks, so an ask a stalled connection holds would hold a
    // run with nothing else to do: git gives up a connection that opens
    // and then moves nothing for a minute, and an ask that hangs with no
    // connection moving is ended at its time (`Limits::ask_ends_by`).
    let finished = tools
        .tool("git")
        .args([
            "-c",
            "http.lowSpeedLimit=1",
            "-c",
            "http.lowSpeedTime=60",
            "ls-remote",
            "--exit-code",
            &remote.url,
            &format!("refs/heads/{branch}"),
        ])
        .env(NEVER_ASKS.0, NEVER_ASKS.1)
        .within(remote.limits.ask_ends_by)
        .finish()?;
    match finished.status.code() {
        Some(0) => {
            let listed = String::from_utf8_lossy(&finished.stdout);
            let reference = format!("refs/heads/{branch}");
            Ok(listed
                .lines()
                .filter_map(|line| line.split_once('\t'))
                .find(|(_, name)| *name == reference)
                .map(|(commit, _)| commit.to_owned()))
        }
        Some(NO_SUCH_REF) => Ok(None),
        _ => Err(Error::Failed(finished.failure("git"))),
    }
}

/// Pick up the chain this machine already has, before the repository's
/// first seal, returning why it can't, if it can't.
///
/// A rebuilt machine must, since a chain begun again would never push onto
/// the old one and would stop every backup after it.
///
/// The history carries on, but the first seal after starts the chain again
/// with a key this machine makes: the key the remote holds is only as
/// trustworthy as whoever last wrote it, and a machine with a new key of its
/// own has to be among the recipients of what comes next.
pub fn carry_on(
    repository: &Repository,
    remote: &Remote,
    plugins: &Plugins,
) -> Result<Option<String>> {
    let tip = match remote_head(repository.tools(), remote) {
        Ok(tip) => tip,
        Err(Error::Failed(failure)) => {
            return Ok(Some(format!(
                "can't tell whether {} holds a chain: {}",
                remote.branch,
                failure.last_line()
            )));
        }
        Err(error) => return Err(error),
    };
    if tip.is_none() {
        return Ok(None);
    }
    if repository.head()?.is_some() {
        return Ok(Some(format!(
            "{} holds a chain this repository didn't seal; \
             restore it into an empty repository, or give this machine another name in its settings",
            remote.branch
        )));
    }
    // The chain is opened apart and taken in whole, its history and the refs
    // saying how far it's sealed and pushed in one move, so a run that fails
    // or dies partway leaves nothing a later run would take as carried on.
    let identities: Vec<PathBuf> = remote
        .identities
        .iter()
        .filter(|identity| identity.is_file())
        .cloned()
        .collect();
    let scratch = Scratch::within(
        repository
            .git_dir()
            .parent()
            .unwrap_or(repository.git_dir()),
    )?;
    let opened = match open_chain(
        repository.tools(),
        &remote.url,
        &remote.branch,
        &identities,
        &scratch.join("chain.git"),
        plugins,
    ) {
        Ok(opened) => opened,
        Err(Error::Refused(why)) => {
            let hint = if plugins.is_empty() {
                "; if this machine's key is new, run quest-backup back-up --yubikey once"
            } else {
                ""
            };
            return Ok(Some(format!(
                "can't carry on {}: {why}{hint}",
                remote.branch
            )));
        }
        Err(error) => return Err(error),
    };
    let missing = |what: &str| Error::Unexpected(format!("the chain opened has no {what}"));
    let head = opened.head()?.ok_or_else(|| missing("head"))?;
    let carrier = opened.rev(CARRIER)?.ok_or_else(|| missing("carrier"))?;
    repository
        .command(FETCH)
        .arg(opened.git_dir())
        .args([&head, &carrier])
        .output()?;
    drop(scratch);
    repository.update_refs(&[
        (BRANCH, &head, None),
        (CARRIER, &carrier, None),
        (PUSHED, &carrier, None),
    ])?;
    Ok(None)
}

/// Seal whatever no bundle carries yet, then push whenever the remote is
/// behind. The push also catches up bundles earlier runs couldn't push, one
/// push each, oldest first, recording each as it lands: on 15 November every
/// try pushed all four bundles its run had sealed by then over an uplink
/// that dropped them, so each try was heavier than the last and none kept
/// what got through.
///
/// A bundle too heavy for one push waits while Joel is at the machine, and
/// the bundles after it wait behind it, since each stands on the last.
///
/// The pushes go over what the remote holds, asked before the first and
/// whether or not this run sealed anything: a remote holding less of the
/// chain than this machine last pushed, as a new one does when the
/// backup's repository moves, is sent what it lacks the same way, a step
/// a push. One push of a chain weighs all of it, a gigabyte on the laptop
/// this was written for, whose remote takes 32 MiB at most. A run that can't ask pushes nothing,
/// and counts as out of reach when it had something to send.
///
/// Every push waits for the machine's pace (`Limits::pace`, pace.rs), so
/// a chain sent whole, or a checkpoint's pieces, never takes more of the
/// line in any minute than the pace allows, this run's pushes and the
/// last's together.
pub fn publish(repository: &Repository, remote: &Remote, mut outcome: Outcome) -> Result<Outcome> {
    match seal(repository, remote) {
        Ok(sealed) => {
            outcome.checkpoint_waits = sealed.as_ref().and_then(|sealed| sealed.waits);
            outcome.chain_at_longest = sealed.as_ref().and_then(|sealed| sealed.at_longest);
            outcome.sealed = sealed.and_then(|sealed| sealed.name);
        }
        Err(Error::Failed(failure)) => {
            outcome.publish_error = Some(format!("sealing: {}", failure.last_line()));
            return Ok(outcome);
        }
        Err(error @ Error::TooManyPieces(_)) => {
            outcome.publish_error = Some(format!("sealing: {error}"));
            return Ok(outcome);
        }
        Err(error) => return Err(error),
    }
    let carrier = repository.rev(CARRIER)?;
    let pushed = repository.rev(PUSHED)?;
    let Some(carrier) = carrier else {
        return Ok(outcome);
    };
    let Start::Over(mut base) =
        where_pushes_start(repository, remote, &carrier, pushed, &mut outcome)?
    else {
        return Ok(outcome);
    };
    let steps = unpushed_steps(repository, &carrier, base.as_deref())?;
    outcome.pushes = steps.len();
    let started = Instant::now();
    let mut paced = Paced::of(repository, remote.limits.pace);
    for step in &steps {
        let (recovery, landing) = push_step(
            repository,
            remote,
            step,
            &carrier,
            base.as_deref(),
            &mut outcome,
            &mut paced,
        )?;
        outcome.push_time = Some(started.elapsed());
        outcome.paced = paced.waited();
        let reason = match recovery {
            Recovery::Pushed(_) => {
                repository.git(["update-ref", PUSHED, step])?;
                outcome.pushes_landed += 1;
                base = Some(step.clone());
                forget_replaced(repository);
                if *step == carrier {
                    nothing_is_owed(repository);
                }
                // Only once the step is recorded, so nothing done after it
                // can make a landed step count as failed.
                if let Some(landing) = landing {
                    take_landing_away(repository, remote, &landing);
                }
                continue;
            }
            Recovery::Unreachable(reason) => {
                outcome.unreachable = true;
                reason
            }
            Recovery::Refused(reason) => reason,
            Recovery::HoldsLess => format!(
                "{} holds less on the remote than this run's push went over, so the next run \
                 sends what it lacks",
                remote.branch
            ),
            Recovery::Waits(sign) => {
                outcome.waiting_for_away = Some(Waiting {
                    bundles: outcome.pushes - outcome.pushes_landed,
                    sign,
                });
                return Ok(outcome);
            }
        };
        outcome.publish_error = Some(format!("pushing: {reason}"));
        return Ok(outcome);
    }
    outcome.pushed = true;
    Ok(outcome)
}

/// Where a run's pushes start.
enum Start {
    /// Over this commit of the chain, which the remote holds, or over no
    /// branch at all.
    Over(Option<String>),
    /// Nowhere: the remote holds the carrier already, or the outcome says
    /// why nothing goes up.
    Nowhere,
}

/// Where the run's pushes start, by what the remote says it holds, saying
/// in the outcome what it learned that changes them.
///
/// A remote that can't be asked is pushed nothing: a push over this
/// machine's record could land a heavy step's pieces on a remote that
/// must take the chain before it first. A run with something to send then
/// counts as out of reach, so it is tried again and asks then; one with
/// nothing to send only says so, since a machine off the network with
/// nothing new has failed at nothing. A branch holding a commit that is
/// none of this chain's is left to the push, which says another machine
/// is writing it; a run with nothing to push says so itself.
///
/// A remote found holding less is owed the chain until it is made up,
/// which OWED keeps for the runs after: until the first step lands, what
/// was last pushed still names the carrier, and a run that couldn't ask
/// would read that as nothing to send and end as a success. So would one
/// that found the branch holding another's commit, which while the chain
/// is owed is refused instead.
fn where_pushes_start(
    repository: &Repository,
    remote: &Remote,
    carrier: &str,
    pushed: Option<String>,
    outcome: &mut Outcome,
) -> Result<Start> {
    let nothing_new = pushed.as_deref() == Some(carrier);
    let owed = repository.rev(OWED)?.is_some();
    let base = match held_by_the_remote(repository, remote, pushed.as_deref())? {
        Answer::Less(held) => {
            outcome.pushes_over = PushesOver::WhatTheRemoteHeld;
            repository.git(["update-ref", OWED, carrier])?;
            held
        }
        Answer::Unasked(cause) => {
            let said = format!("couldn't ask the remote what it holds: {cause}");
            if nothing_new && !owed {
                outcome.remote_note = Some(said);
            } else {
                outcome.unreachable = true;
                outcome.publish_error = Some(if nothing_new {
                    format!("pushing: {said}; it was last found holding less of the chain")
                } else {
                    format!("pushing: {said}")
                });
            }
            return Ok(Start::Nowhere);
        }
        Answer::SomethingElse if nothing_new => {
            let said = format!(
                "{} on the remote holds a commit this machine didn't push",
                remote.branch
            );
            if owed {
                outcome.publish_error = Some(format!(
                    "pushing: {said}, and it was last found holding less of the chain"
                ));
            } else {
                outcome.remote_note = Some(said);
            }
            return Ok(Start::Nowhere);
        }
        Answer::AsPushed if nothing_new => {
            nothing_is_owed(repository);
            return Ok(Start::Nowhere);
        }
        Answer::NothingPushed | Answer::AsPushed | Answer::SomethingElse => pushed,
    };
    Ok(Start::Over(base))
}

/// Forget that the remote was owed the chain: it holds the carrier, by
/// its own answer or by the last step landing. A mark left standing by a
/// git that failed costs only a failed run off the network, until the
/// next run that can ask, so it fails no run.
fn nothing_is_owed(repository: &Repository) {
    let _ = repository.git(["update-ref", "-d", OWED]);
}

/// What the remote said it holds of this machine's chain, beside what
/// this machine last pushed.
enum Answer {
    /// This machine has pushed nothing to ask after.
    NothingPushed,
    /// Nothing: it couldn't be asked, and why.
    Unasked(String),
    /// Less: this commit of the chain, or no branch at all.
    Less(Option<String>),
    /// What was last pushed.
    AsPushed,
    /// A commit that is neither: another machine's, or this chain's from
    /// before it last started again.
    SomethingElse,
}

/// Ask the remote what it holds of this machine's chain.
///
/// Asked before anything is pushed, so a step's pieces land ahead only for
/// a step the remote can take next: found by a refused push, a remote
/// without the branch had by then been landed the pieces of a step that
/// must wait for the whole chain before it.
fn held_by_the_remote(
    repository: &Repository,
    remote: &Remote,
    pushed: Option<&str>,
) -> Result<Answer> {
    let Some(pushed) = pushed else {
        return Ok(Answer::NothingPushed);
    };
    let tip = match remote_head(repository.tools(), remote) {
        Ok(tip) => tip,
        Err(Error::Failed(failure)) => return Ok(Answer::Unasked(failure.cause())),
        Err(error) => return Err(error),
    };
    if holds_less(repository, tip.as_deref(), pushed)? {
        Ok(Answer::Less(tip))
    } else if tip.as_deref() == Some(pushed) {
        Ok(Answer::AsPushed)
    } else {
        Ok(Answer::SomethingElse)
    }
}

/// Whether a remote whose branch is at `tip` holds less of this machine's
/// chain than the commit it last pushed: no branch at all, or a commit
/// that one stands on.
fn holds_less(repository: &Repository, tip: Option<&str>, pushed: &str) -> Result<bool> {
    match tip {
        None => Ok(true),
        Some(tip) => Ok(tip != pushed && repository.is_ancestor(tip, pushed)?),
    }
}

/// Whether a commit is of a chain this machine's carrier took the place of
/// while a push of it may have landed unrecorded (`REPLACED`).
fn of_a_replaced_chain(repository: &Repository, commit: &str) -> Result<bool> {
    let listed = repository.git(["for-each-ref", "--format=%(objectname)", REPLACED])?;
    for old in listed.lines() {
        if repository.is_ancestor(commit, old)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Stop keeping the carriers this one took the place of, now the remote
/// holds a commit of this one. One left kept by a git that failed costs
/// only its room until the next push lands, so it fails no run.
fn forget_replaced(repository: &Repository) {
    let listed = repository
        .git(["for-each-ref", "--format=%(refname)", REPLACED])
        .unwrap_or_default();
    for name in listed.lines() {
        let _ = repository.git(["update-ref", "-d", name]);
    }
}

/// The carrier's commits the remote lacks, oldest first, each adding a
/// bundle to the one before or starting the chain again: every commit since
/// the last pushed, or the carrier's whole history since a chain began
/// again apart from it.
fn unpushed_steps(
    repository: &Repository,
    carrier: &str,
    pushed: Option<&str>,
) -> Result<Vec<String>> {
    let mut listing = vec!["rev-list", "--reverse", carrier];
    if let Some(pushed) = pushed {
        listing.extend(["--not", pushed]);
    }
    Ok(repository
        .git(listing)?
        .lines()
        .map(str::to_owned)
        .collect())
}

/// Push one of the carrier's commits over `base`, what the remote holds of
/// the chain before it, adding what it carried, or tried to carry, to the
/// outcome's weight; with the landing branch's tip when the step landed
/// ahead of itself there.
fn push_step(
    repository: &Repository,
    remote: &Remote,
    step: &str,
    carrier: &str,
    base: Option<&str>,
    outcome: &mut Outcome,
    paced: &mut Paced,
) -> Result<(Recovery, Option<String>)> {
    // What landed ahead is on the remote already, so the push after it
    // carries only the step's own small tree and commit.
    let landing = match land_ahead(repository, remote, step, base, outcome, paced)? {
        Ahead::NotNeeded => None,
        Ahead::Landed(stand) => Some(stand),
        Ahead::Failed(recovery) => return Ok((recovery, None)),
        Ahead::Waits(sign) => return Ok((Recovery::Waits(sign), None)),
    };
    let stand = landing.as_ref();
    let ahead = stand.is_some();
    let first_weight = if ahead {
        0
    } else {
        unpushed_weight(repository, step, base)?
    };
    // A step weighs what its last push carried, or tried to carry: nothing
    // when the remote held the step already, as after a run that pushed it
    // and died before saying so.
    let first = paced.push(first_weight, || {
        push_carrier(repository, remote, step, base, stand)
    });
    let (recovery, push_bytes) = match first {
        Ok(Landed::Updated) => (Recovery::Pushed(Landed::Updated), first_weight),
        Ok(Landed::AlreadyThere) => (Recovery::Pushed(Landed::AlreadyThere), 0),
        // The retry found the step there: a first push that dropped
        // may have carried it before its answer was lost, or dropped
        // before it began, so the line says at most what it carried. One
        // turned down carried nothing.
        Err(Error::Failed(refused)) => {
            let settled = match recover_push(repository, remote, step, carrier, base, &refused)? {
                Settling::Done(settled) => settled,
                Settling::PushAgainOver(tip) => {
                    push_again(repository, remote, step, &tip, stand, paced)?
                }
            };
            let found_there = matches!(settled.recovery, Recovery::Pushed(Landed::AlreadyThere));
            let weight = match settled.retry {
                Retry::None => first_weight,
                Retry::Over(_) if found_there && refused.dropped() => {
                    outcome.push_unsure = true;
                    first_weight
                }
                Retry::Over(_) if found_there => 0,
                Retry::Over(weight) => weight,
            };
            (settled.recovery, weight)
        }
        Err(error) => return Err(error),
    };
    outcome.push_bytes += if ahead { 0 } else { push_bytes };
    Ok((recovery, landing.map(|stand| stand.commit)))
}

/// What the bundle files the carrier holds and a base doesn't weigh, in
/// bytes: what a push over that base carries, since everything else is on
/// the remote already. A file is new when its blob is: a chain that starts
/// again reuses its bundles' names.
fn unpushed_weight(repository: &Repository, carrier: &str, pushed: Option<&str>) -> Result<u64> {
    Ok(unpushed_files(repository, carrier, pushed)?
        .iter()
        .map(|file| file.size)
        .sum())
}

/// A bundle file a commit holds and a base doesn't.
struct NewFile {
    path: String,
    blob: String,
    size: u64,
}

/// The bundle files a commit holds and a base doesn't, in the order of
/// their names, so a bundle's pieces come in order.
fn unpushed_files(
    repository: &Repository,
    carrier: &str,
    pushed: Option<&str>,
) -> Result<Vec<NewFile>> {
    let before = match pushed {
        Some(pushed) => repository.blobs(Some(pushed))?,
        None => BTreeMap::new(),
    };
    let mut files = Vec::new();
    for (path, blob) in repository.blobs(Some(carrier))? {
        if path.starts_with("bundles/") && before.get(&path) != Some(&blob) {
            let size = repository.git(["cat-file", "-s", &blob])?;
            let size = size.trim().parse::<u64>().map_err(|_| {
                Error::Unexpected(format!("git cat-file -s said {size:?} of {path}"))
            })?;
            files.push(NewFile { path, blob, size });
        }
    }
    Ok(files)
}

/// Push one of the carrier's commits over the remote branch as this machine
/// last pushed it, and only that, so a checkpoint replaces this machine's
/// own chain and never another's.
fn push_carrier(
    repository: &Repository,
    remote: &Remote,
    step: &str,
    expected: Option<&str>,
    stand: Option<&Stand>,
) -> Result<Landed> {
    let Some(stand) = stand else {
        return push_ref(repository, remote, &remote.branch, step, expected);
    };
    let reference = format!("refs/heads/{}", remote.branch);
    let landing = format!("refs/heads/{}", landing_branch(remote));
    // Atomic, so a landing branch at the stand means the step is up too.
    let said = push(
        repository,
        remote.limits.push_ends_by,
        &[
            "--atomic",
            &format!("--force-with-lease={reference}:{}", expected.unwrap_or("")),
            &format!("--force-with-lease={landing}:{}", stand.over),
            &remote.url,
            &format!("{step}:{reference}"),
            &format!("{}:{landing}", stand.commit),
        ],
    )?;
    Ok(landed_as(&said, &reference))
}

/// Push to a remote, and return what git printed of each ref.
///
/// git gives up a connection that moves nothing for ten minutes, which a
/// run then counts as dropped and tries again (run/). Nothing else ends
/// a push that stalls: the Mac's job has no limit of its own, so one
/// stalled push there would hold every later run behind it, and a Linux
/// machine's unit ends a run only at its two hours (home.nix). Ten minutes is for
/// the remote to take in a piece once it's sent, when nothing moves
/// either; a slow push that still moves is left alone. Whether a remote
/// stays silent that long over a piece hasn't been seen: one that does
/// fails every try the same way, saying "Operation too slow".
///
/// That patience times a transfer, and a push can hang with none running:
/// on 8 December 2026 the remote's push service was killed partway through two
/// answers, and each time git, sent the banner and nothing after it, sat
/// with its remote helper and send-pack waiting on one another's pipes
/// for good. So a push still running at `ends_by` is ended with what it
/// started, and counts as dropped the same way: the time a push that
/// carries a piece is given (`Limits::push_ends_by`), or an ask's for one
/// that carries nothing. The fetch that opens a chain, for a restore or a
/// rebuilt machine's first run, is given no such end, since a restore is
/// watched and is the last place to give up early.
fn push(repository: &Repository, ends_by: Duration, what: &[&str]) -> Result<String> {
    let patience = [
        "-c",
        "http.lowSpeedLimit=1",
        "-c",
        "http.lowSpeedTime=600",
        "push",
        "--porcelain",
    ];
    repository
        .command(patience.iter().chain(what))
        .env(NEVER_ASKS.0, NEVER_ASKS.1)
        .within(ends_by)
        .text()
}

/// What a porcelain push did to `reference`: porcelain marks a ref the
/// remote already held with "=".
fn landed_as(said: &str, reference: &str) -> Landed {
    let held = said
        .lines()
        .any(|line| line.starts_with("=\t") && line.contains(&format!(":{reference}\t")));
    if held {
        Landed::AlreadyThere
    } else {
        Landed::Updated
    }
}

/// Push a commit over a branch of the remote as it was last found, and
/// only that.
fn push_ref(
    repository: &Repository,
    remote: &Remote,
    branch: &str,
    commit: &str,
    expected: Option<&str>,
) -> Result<Landed> {
    let reference = format!("refs/heads/{branch}");
    let said = push(
        repository,
        remote.limits.push_ends_by,
        &[
            &format!("--force-with-lease={reference}:{}", expected.unwrap_or("")),
            &remote.url,
            &format!("{commit}:{reference}"),
        ],
    )?;
    Ok(landed_as(&said, &reference))
}

/// What a push that went through did to the remote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Landed {
    /// Moved the branch to the carrier, carrying what it lacked.
    Updated,
    /// Found the branch at the carrier already, and carried nothing.
    AlreadyThere,
}

/// How a refused push was settled.
#[derive(Debug)]
enum Recovery {
    /// Pushed after all.
    Pushed(Landed),
    /// Refused, and why.
    Refused(String),
    /// Turned down since the remote holds less of the chain than the push
    /// went over: one push would carry every step it lacks.
    HoldsLess,
    /// The remote couldn't be reached at all, as when a machine has only
    /// just woken and its network isn't back, or the connection dropped
    /// partway, as Wi-Fi drops one; a later try gets past either.
    Unreachable(String),
    /// Not tried: the step is too heavy for one push, pieces of it are
    /// left to land, and they wait for Joel to be away, by this sign of
    /// him.
    Waits(Sign),
}

#[cfg(test)]
mod tests;
