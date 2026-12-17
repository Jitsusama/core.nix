//! A backup run: commit the records, then publish them.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use crate::chain::{CARRIER, Plugins};
use crate::error::Result;
use crate::held::Held;
use crate::memory::dump_memory;
use crate::presence::{Waited, Waiting};
use crate::publish::{Remote, carry_on, publish};
use crate::records::{FACTS, Problem, Record, Sources, select_records};
use crate::repository::Repository;
use crate::run::Tools;
use crate::secrets::{find_secrets, read_cleared};

/// Losing more than half of a backup this size in one hour isn't editing:
/// it is a quest tree that is missing, unmounted or being wiped, and
/// committing it would push the loss.
const MASS_LOSS_FLOOR: usize = 20;

/// What a backup run did, or why it refused or couldn't publish.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub commit: Option<String>,
    pub flagged: Vec<String>,
    pub held: Vec<(String, Problem)>,
    pub refused: Option<String>,
    pub sealed: Option<String>,
    /// How many bundles the chain carries, when that is enough to start it
    /// again and it waits for Joel to be away to.
    pub checkpoint_waits: Option<Waiting>,
    /// How many bundles the chain carried, when it started again for being
    /// at its longest, whoever was at the machine.
    pub chain_at_longest: Option<usize>,
    pub pushed: bool,
    /// What the run's pushes started from.
    pub pushes_over: PushesOver,
    /// What a run with nothing to push learned of the remote and could do
    /// nothing about: that it couldn't be asked what it holds, or that
    /// its branch holds a commit this machine didn't push.
    pub remote_note: Option<String>,
    /// How many bundles wait for Joel to be away: one too heavy for one
    /// push, and every bundle after it. Nothing failed, and nothing more
    /// went up.
    pub waiting_for_away: Option<Waiting>,
    /// How many runs in a row have held what waits, this one counted, of
    /// the most that may.
    pub runs_held: Option<Held>,
    /// How many runs in a row a heavy bundle waited for him to be away,
    /// when it went up with him there for having waited its most.
    pub sent_after_waiting: Option<Waited>,
    /// What the bundles a push carried weigh, pushed or not.
    pub push_bytes: u64,
    /// Whether `push_bytes` is only the most a push carried: a try that
    /// dropped, followed by one that found the remote holding it all
    /// already, may have carried it all or nothing.
    pub push_unsure: bool,
    /// How long a push took, pushed or not; None when nothing was pushed.
    pub push_time: Option<Duration>,
    /// How long the run's pushes waited for their pace, so no minute
    /// carried more than it allows: part of `push_time` where a push was
    /// timed.
    pub paced: Duration,
    /// How many pushes a run's bundles took, one each, and how many of them
    /// landed.
    pub pushes: usize,
    pub pushes_landed: usize,
    /// How many pieces a bundle too heavy for one push was cut into to land
    /// ahead of it, one push each, and how many of them the remote holds:
    /// those an earlier run landed too, since a run carries on from them.
    pub pieces_ahead: usize,
    pub pieces_landed_ahead: usize,
    pub publish_error: Option<String>,
    pub unreachable: bool,
}

/// What a run's pushes started from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PushesOver {
    /// What this machine last pushed, as on any other run.
    #[default]
    WhatWasLastPushed,
    /// What the remote held, which was less of the chain than this machine
    /// last pushed: no branch, as a new remote has, or a commit further
    /// back along it.
    WhatTheRemoteHeld,
}

impl Outcome {
    fn refused(reason: String) -> Outcome {
        Outcome {
            refused: Some(reason),
            ..Outcome::default()
        }
    }
}

/// Commit the records and publish them.
///
/// The plugins are for carrying a chain on with a YubiKey, as a machine
/// whose own key is new has to once.
pub fn back_up(
    tools: &Tools,
    sources: &Sources,
    repo: &Path,
    remote: Option<&Remote>,
    plugins: &Plugins,
) -> Result<Outcome> {
    let repository = Repository::new(repo, tools);
    repository.ensure()?;
    if let Some(remote) = remote
        && repository.rev(CARRIER)?.is_none()
        && let Some(refusal) = carry_on(&repository, remote, plugins)?
    {
        return Ok(Outcome::refused(refusal));
    }
    let mut outcome = record(&repository, sources)?;
    if let Some(remote) = remote
        && outcome.refused.is_none()
    {
        outcome = publish(&repository, remote, outcome)?;
    }
    repository.maintain()?;
    Ok(outcome)
}

/// Commit the record.
///
/// Git history is the audit trail: a version in the last commit has passed,
/// so only new and changed records are scanned, and a held record keeps
/// whatever version last passed.
fn record(repository: &Repository, sources: &Sources) -> Result<Outcome> {
    let missing = sources.missing();
    if !missing.is_empty() {
        return Ok(Outcome::refused(format!("missing {}", missing.join(", "))));
    }
    let head = repository.head()?;
    let previous = repository.blobs(head.as_deref())?;

    let selection = select_records(sources)?;
    let mut audited = selection.audited;
    audited.insert(
        FACTS.to_owned(),
        Record::Bytes(dump_memory(&sources.memory)?),
    );
    let records: BTreeMap<&str, &Record> = selection
        .documents
        .iter()
        .chain(&audited)
        .map(|(path, record)| (path.as_str(), record))
        .collect();
    let mut blobs = store(repository, &records)?;

    let cleared = read_cleared(sources.cleared.as_deref())?;
    let fresh: BTreeMap<&str, &Record> = records
        .iter()
        .filter(|(path, _)| {
            let blob = &blobs[**path];
            previous.get(**path) != Some(blob)
                && !cleared.contains(&((*blob).clone(), (**path).to_owned()))
        })
        .map(|(path, record)| (*path, *record))
        .collect();
    let flagged = find_secrets(repository.tools(), &fresh)?;
    let mut held_back = selection.held;
    for path in flagged.iter().filter(|path| audited.contains_key(*path)) {
        held_back.insert(path.clone(), Problem::Secret);
    }
    for path in held_back.keys() {
        match previous.get(path) {
            Some(blob) => blobs.insert(path.clone(), blob.clone()),
            None => blobs.remove(path),
        };
    }
    if previous.len() >= MASS_LOSS_FLOOR && blobs.len() * 2 < previous.len() {
        return Ok(Outcome::refused(format!(
            "only {} of {} records are still there",
            blobs.len(),
            previous.len()
        )));
    }

    let mut outcome = Outcome {
        flagged: flagged
            .into_iter()
            .filter(|path| selection.documents.contains_key(path))
            .collect(),
        held: held_back.into_iter().collect(),
        ..Outcome::default()
    };
    let tree = repository.write_tree(&blobs)?;
    if let Some(head) = &head
        && tree == repository.tree_of(head)?
    {
        return Ok(outcome);
    }
    outcome.commit =
        Some(repository.commit(&tree, head.as_deref(), &summarize(&previous, &blobs))?);
    Ok(outcome)
}

/// Store the records as blobs, returning each one's blob by backup path.
fn store(
    repository: &Repository,
    records: &BTreeMap<&str, &Record>,
) -> Result<BTreeMap<String, String>> {
    let files: Vec<(&str, &Path)> = records
        .iter()
        .filter_map(|(path, record)| match record {
            Record::File(file) => Some((*path, file.as_path())),
            Record::Bytes(_) => None,
        })
        .collect();
    let stored =
        repository.store_files(&files.iter().map(|(_, file)| *file).collect::<Vec<_>>())?;
    let mut blobs: BTreeMap<String, String> = files
        .iter()
        .map(|(path, _)| (*path).to_owned())
        .zip(stored)
        .collect();
    for (path, record) in records {
        if let Record::Bytes(bytes) = record {
            blobs.insert((*path).to_owned(), repository.store_bytes(bytes)?);
        }
    }
    Ok(blobs)
}

/// How a backup changes the records, as its commit message.
fn summarize(previous: &BTreeMap<String, String>, current: &BTreeMap<String, String>) -> String {
    let added = current
        .keys()
        .filter(|path| !previous.contains_key(*path))
        .count();
    let removed = previous
        .keys()
        .filter(|path| !current.contains_key(*path))
        .count();
    let changed = current
        .iter()
        .filter(|(path, blob)| previous.get(*path).is_some_and(|before| before != *blob))
        .count();
    format!("back up quest records: {added} added, {changed} changed, {removed} removed")
}

/// The bundles that wait for Joel to be away, the sign of him that holds
/// them, how many runs in a row have, and how a person sends them anyway.
fn waits(Waiting { bundles, sign }: Waiting, held: Option<Held>) -> String {
    let held = held.map_or_else(String::new, |Held { runs, most }| {
        format!(", held {runs} of at most {most} runs in a row")
    });
    if bundles == 1 {
        format!(
            "1 bundle waits until Joel is away ({sign}), too heavy to go up while he is at \
             the machine{held}; back-up --now sends it"
        )
    } else {
        format!(
            "{bundles} bundles wait until Joel is away ({sign}), the first too heavy to go up \
             while he is at the machine{held}; back-up --now sends them"
        )
    }
}

/// How long a run's pushes waited for their pace, said from a second up,
/// since it is why a push took longer than its weight and the line would
/// give. Said on its own, as a run that ends waiting for Joel says no
/// time for it to be part of.
fn paced(waited: Duration) -> Option<String> {
    (waited >= Duration::from_secs(1))
        .then(|| format!("its pushes waited {} to keep their pace", span(waited)))
}

/// What a backup run did, in one line. What it sealed and pushed comes
/// before the lists of flagged and held records, which run long and would
/// bury it.
pub fn describe(outcome: &Outcome) -> String {
    let mut parts = vec![match (&outcome.refused, &outcome.commit) {
        (Some(refused), _) => format!("refused: {refused}"),
        (None, Some(commit)) => format!("committed {}", &commit[..commit.len().min(12)]),
        (None, None) => "nothing changed".to_owned(),
    }];
    if let Some(sealed) = &outcome.sealed {
        parts.push(format!("sealed {sealed}"));
    }
    if let Some(Waiting { bundles, sign }) = outcome.checkpoint_waits {
        parts.push(format!(
            "the chain is {bundles} bundles long and starts again once Joel is away ({sign})"
        ));
    }
    // A fail-safe that fires says so, since it means no run found him away:
    // not in an hour of the machine awake, for the chain, nor at any of
    // the runs in a row that held the bundle.
    if let Some(bundles) = outcome.chain_at_longest {
        parts.push(format!(
            "the chain reached its longest, {bundles} bundles, and starts again whoever is \
             at the machine"
        ));
    }
    if let Some(Waited { runs, sign }) = outcome.sent_after_waiting {
        parts.push(format!(
            "a heavy bundle waited {runs} runs in a row for Joel to be away and goes up with \
             him at the machine ({sign})"
        ));
    }
    // Said whether the pushes land or wait, since it is why a run that
    // sends a bundle an hour suddenly counts the whole chain.
    if outcome.pushes_over == PushesOver::WhatTheRemoteHeld {
        parts.push(
            "the remote held less of the chain than this machine last pushed, so it goes up \
             from what the remote holds"
                .to_owned(),
        );
    }
    let weight = if outcome.push_unsure {
        format!("up to {}", weight(outcome.push_bytes))
    } else {
        weight(outcome.push_bytes)
    };
    // A catch-up of several bundles pushes each on its own, so it says how
    // many it carried, and how many landed before one failed.
    let several = outcome.pushes > 1;
    match (&outcome.publish_error, outcome.push_time) {
        // Before a push's time is read, which the bundles pushed ahead of
        // the heavy one set: nothing failed, and not everything went up.
        (_, _) if outcome.waiting_for_away.is_some() => {
            if outcome.pushes_landed > 0 {
                parts.push(format!(
                    "pushed {} of {} bundles, {weight}",
                    outcome.pushes_landed, outcome.pushes
                ));
            }
            parts.extend(
                outcome
                    .waiting_for_away
                    .map(|waiting| waits(waiting, outcome.runs_held)),
            );
        }
        (None, Some(time)) if several => parts.push(format!(
            "pushed {} bundles, {weight} in {}",
            outcome.pushes,
            span(time)
        )),
        (None, Some(time)) => parts.push(format!("pushed {weight} in {}", span(time))),
        (Some(error), Some(time)) if several => parts.push(format!(
            "push of {weight} failed after {} with {} of {} bundles landed: {error}",
            span(time),
            outcome.pushes_landed,
            outcome.pushes
        )),
        (Some(error), Some(time)) => parts.push(format!(
            "push of {weight} failed after {}: {error}",
            span(time)
        )),
        (Some(error), None) => parts.push(format!("publish failed: {error}")),
        (None, None) if outcome.pushed => parts.push("pushed".to_owned()),
        (None, None) if outcome.refused.is_none() => parts.push("nothing to push".to_owned()),
        (None, None) => {}
    }
    parts.extend(paced(outcome.paced));
    parts.extend(outcome.remote_note.clone());
    // A failure says how far the pieces got, since the next run carries on
    // from there rather than from nothing.
    if outcome.pieces_ahead > 0 && !outcome.pushed {
        parts.push(format!(
            "{} of {} pieces landed ahead",
            outcome.pieces_landed_ahead, outcome.pieces_ahead
        ));
    }
    if !outcome.flagged.is_empty() {
        parts.push(format!(
            "flagged in documents: {}",
            outcome.flagged.join(", ")
        ));
    }
    if !outcome.held.is_empty() {
        let held: Vec<String> = outcome
            .held
            .iter()
            .map(|(path, problem)| format!("{path} ({problem})"))
            .collect();
        parts.push(format!("held: {}", held.join(", ")));
    }
    parts.join("; ")
}

/// A weight in bytes as a person reads it, in powers of 1000 as transfer
/// rates are given: 747 B, 416.6 KB, 10.0 MB.
fn weight(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    // Tenths of the unit, in whole numbers, so no float rounds a weight.
    let mut tenths = bytes / 100;
    let mut unit = 0;
    while tenths >= 10_000 && unit + 1 < UNITS.len() {
        tenths /= 1000;
        unit += 1;
    }
    format!("{}.{} {}", tenths / 10, tenths % 10, UNITS[unit])
}

/// A span of time to the second: 23 s, or 11 min 53 s from a minute up.
fn span(time: Duration) -> String {
    let seconds = time.as_secs();
    if seconds < 60 {
        format!("{seconds} s")
    } else {
        format!("{} min {} s", seconds / 60, seconds % 60)
    }
}

#[cfg(test)]
mod tests;
