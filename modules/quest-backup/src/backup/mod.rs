//! A backup run: commit the records, then publish them.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::chain::{CARRIER, Plugins};
use crate::error::{Doing, Result};
use crate::held::Held;
use crate::memory::{dump_of, memory_statements};
use crate::presence::{Waited, Waiting};
use crate::publish::{Remote, carry_on, publish};
use crate::records::{
    AsRead, FACTS, Problem, Record, Selection, Sources, made_for, select_records_since,
};
use crate::repository::Repository;
use crate::run::Tools;
use crate::scanned::{Dump, Found, Laid, Scanned, Versions};
use crate::scratch::Scratch;
use crate::secrets::{Scan, find_secrets, read_cleared, scanner};

/// Losing more than half of a backup this size in one hour isn't editing:
/// it is a quest tree that is missing, unmounted or being wiped, and
/// committing it would push the loss.
const MASS_LOSS_FLOOR: usize = 20;

/// What a backup run did, or why it refused or couldn't publish.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub commit: Option<String>,
    /// The documents the secret scan flagged, and those it isn't proven
    /// to have read: committed like any other, and named.
    pub flagged: Vec<String>,
    pub unscanned: Vec<String>,
    pub held: Vec<(String, Problem)>,
    pub refused: Option<String>,
    /// How much of the stores the run read and scanned; None where it
    /// refused before it had.
    pub work: Option<Work>,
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

/// How much of the stores a run read and scanned, which is what it costs:
/// said by every run, so one that reads or scans everything every hour,
/// as a run did before it kept what it read, is seen in what it says.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Work {
    /// How many hyphae the stores hold, and how many the run read again.
    pub hyphae: usize,
    pub hyphae_read: usize,
    /// How many records the scan was given, the memory dump apart.
    pub records_scanned: usize,
    /// How many statements of the memory dump the scan was given.
    pub facts_scanned: usize,
    /// Whether the dump was scanned whole after that, since the scan of
    /// those statements proved nothing of them (scanned.rs).
    pub dump_scanned_whole: bool,
}

impl Work {
    /// The work of a run that read these records and has scanned nothing
    /// yet.
    fn reading(selection: &Selection) -> Work {
        Work {
            hyphae: selection.hyphae,
            hyphae_read: selection.hyphae_read,
            ..Work::default()
        }
    }

    /// The work in a run's own words.
    fn words(self) -> String {
        let dump = if self.dump_scanned_whole {
            ", then the memory dump whole"
        } else {
            ""
        };
        let counted = |count: usize, one: &str, many: &str| {
            format!("{count} {}", if count == 1 { one } else { many })
        };
        format!(
            "read {} of {}, scanned {} and {} of memory{dump}",
            self.hyphae_read,
            counted(self.hyphae, "hypha", "hyphae"),
            counted(self.records_scanned, "record", "records"),
            counted(self.facts_scanned, "statement", "statements"),
        )
    }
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
    let mut carried_on = false;
    if let Some(remote) = remote
        && repository.rev(CARRIER)?.is_none()
    {
        if let Some(refusal) = carry_on(&repository, remote, plugins)? {
            return Ok(Outcome::refused(refusal));
        }
        carried_on = true;
    }
    let mut outcome = record(&repository, sources)?;
    if let Some(remote) = remote
        && outcome.refused.is_none()
    {
        outcome = publish(&repository, remote, outcome)?;
    }
    repository.maintain(carried_on || outcome.commit.is_some() || outcome.sealed.is_some())?;
    Ok(outcome)
}

/// Commit the record.
///
/// Git history is the audit trail: a version in the last commit has passed,
/// so only new and changed records are scanned, and a held record keeps
/// whatever version last passed.
///
/// A run costs what moved since the last, not what the stores hold: a
/// hypha whose files are as the last run read them is taken as that run
/// took it (records/unmoved.rs), a record a scan flagged or couldn't read
/// is not scanned again while it is the same, and the memory dump has
/// only the facts no scan has read scanned (scanned.rs). What is
/// committed, and what is held back, is what a run that read and scanned
/// everything would.
///
/// A record counts as scanned only where the scan proves it read it
/// (secrets.rs): one it didn't is held back as a flagged one is, or named
/// where it is a document.
fn record(repository: &Repository, sources: &Sources) -> Result<Outcome> {
    let missing = sources.missing();
    if !missing.is_empty() {
        return Ok(Outcome::refused(format!("missing {}", missing.join(", "))));
    }
    let head = repository.head()?;
    let previous = repository.blobs(head.as_deref())?;
    let cleared = read_cleared(sources.cleared.as_deref())?;
    let passed = Passed {
        previous: &previous,
        cleared: &cleared,
    };
    let made_for = made_for(&sources.places);
    let scanned_by = scanner(repository.tools(), made_for.as_deref());
    let kept = Scanned::kept_in(repository, scanned_by.as_deref());
    let mut scanned = kept.clone();
    let before = made_for.as_deref().map_or_else(AsRead::none, |made_for| {
        AsRead::kept_in(repository, made_for)
    });

    // A record taken as an earlier run stored it needs its blob in the
    // repository, which the last commit vouches for, unless it is held
    // back whatever it holds: found flagged or left unread, and cleared by
    // nobody since.
    let stands = |path: &str, blob: &str| {
        let kept_back = scanned.flagged(blob, path) || scanned.unread(blob, path);
        passed.committed(path, blob) || (kept_back && !passed.cleared(path, blob))
    };
    let selection = select_records_since(sources, &before, &stands)?;
    let records: BTreeMap<&str, &Record> = selection
        .documents
        .iter()
        .chain(&selection.audited)
        .map(|(path, record)| (path.as_str(), record))
        .collect();
    let mut blobs = store(repository, &records)?;
    if let Some(made_for) = &made_for {
        let read = AsRead::of(&selection, &blobs);
        if read != before {
            read.keep(repository, made_for)?;
        }
    }

    // The memory dump is hashed and not yet stored: a dump held back is
    // never committed, and its every copy would be left loose.
    let statements = memory_statements(&sources.memory)?;
    let dump = dump_of(&statements);
    let dump_blob = repository.hash_bytes(&dump)?;
    let unvouched = (!passed.vouches_for(FACTS, &dump_blob)).then(|| Unvouched {
        dump: scanned.dump(&statements),
        whole: &dump,
    });
    let mut work = Work::reading(&selection);
    let judged = scan(
        repository,
        &passed,
        &Taken {
            records: &records,
            blobs: &blobs,
            facts: unvouched.as_ref(),
        },
        &mut scanned,
        &mut work,
    )?;

    let mut held_back = selection.held;
    let (flagged, unread) = judged.hold_back(&selection.audited, &blobs, &mut held_back);
    scanned.hold(flagged, unread);
    if scanned != kept {
        scanned.keep(repository, scanned_by.as_deref())?;
    }
    if let Some(problem) = judged.dump {
        held_back.insert(FACTS.to_owned(), problem);
    } else if passed.committed(FACTS, &dump_blob) {
        blobs.insert(FACTS.to_owned(), dump_blob);
    } else {
        blobs.insert(FACTS.to_owned(), repository.store_bytes(&dump)?);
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

    let documents = |paths: BTreeSet<String>| {
        let documents = paths
            .into_iter()
            .filter(|path| selection.documents.contains_key(path));
        documents.collect()
    };
    let outcome = Outcome {
        flagged: documents(judged.flagged),
        unscanned: documents(judged.unread),
        held: held_back.into_iter().collect(),
        work: Some(work),
        ..Outcome::default()
    };
    commit_what_moved(repository, head.as_deref(), &previous, &blobs, outcome)
}

/// What needs no scan: a version the last commit holds, which a scan
/// passed, and one Joel cleared.
struct Passed<'a> {
    previous: &'a BTreeMap<String, String>,
    cleared: &'a HashSet<(String, String)>,
}

impl Passed<'_> {
    /// Whether the last commit holds this blob at this path.
    fn committed(&self, path: &str, blob: &str) -> bool {
        self.previous.get(path).is_some_and(|held| held == blob)
    }

    /// Whether Joel cleared this blob at this path.
    fn cleared(&self, path: &str, blob: &str) -> bool {
        self.cleared.contains(&(blob.to_owned(), path.to_owned()))
    }

    fn vouches_for(&self, path: &str, blob: &str) -> bool {
        self.committed(path, blob) || self.cleared(path, blob)
    }
}

/// The memory dump where nothing vouches for it: as a scan takes it, and
/// whole.
struct Unvouched<'a> {
    dump: Dump,
    whole: &'a [u8],
}

/// What a run took for a scan to look over: the records, each one's blob,
/// and the memory dump where nothing vouches for it.
struct Taken<'a> {
    records: &'a BTreeMap<&'a str, &'a Record>,
    blobs: &'a BTreeMap<String, String>,
    facts: Option<&'a Unvouched<'a>>,
}

/// What a scan said of what nothing vouches for: the records holding a
/// secret, those it isn't proven to have read, and why the memory dump is
/// held back, where it is.
struct Judged {
    flagged: BTreeSet<String>,
    unread: BTreeSet<String>,
    dump: Option<Problem>,
}

impl Judged {
    /// Hold back each audited record the scan flagged or isn't proven to
    /// have read, returning the flagged and the unread, each with its
    /// blob. A document is committed whatever the scan says of it.
    fn hold_back(
        &self,
        audited: &BTreeMap<String, Record>,
        blobs: &BTreeMap<String, String>,
        held_back: &mut BTreeMap<String, Problem>,
    ) -> (Versions, Versions) {
        let mut hold = |paths: &BTreeSet<String>, problem: Problem| -> Versions {
            let audited = paths.iter().filter(|path| audited.contains_key(*path));
            audited
                .map(|path| {
                    held_back.insert(path.clone(), problem);
                    (blobs[path].clone(), path.clone())
                })
                .collect()
        };
        let flagged = hold(&self.flagged, Problem::Secret);
        (flagged, hold(&self.unread, Problem::Unscanned))
    }
}

/// Scan what nothing vouches for.
///
/// A record an earlier scan flagged or couldn't read is said again
/// without a scan, and the dump gives the scan only the facts none has
/// read: the scanner costs by the byte, and both are bytes it has judged.
fn scan(
    repository: &Repository,
    passed: &Passed,
    taken: &Taken,
    scanned: &mut Scanned,
    work: &mut Work,
) -> Result<Judged> {
    let nothing_flagged = BTreeSet::new();
    let laid = taken
        .facts
        .and_then(|facts| facts.dump.laid(&nothing_flagged));
    let laid_facts = laid.as_ref().map(|laid| Record::Bytes(laid.text.clone()));
    let mut flagged = BTreeSet::new();
    let mut unread = BTreeSet::new();
    let mut fresh: BTreeMap<&str, &Record> = BTreeMap::new();
    for (path, record) in taken.records {
        let blob = &taken.blobs[*path];
        if passed.vouches_for(path, blob) {
            continue;
        }
        if scanned.flagged(blob, path) {
            flagged.insert((*path).to_owned());
        } else if scanned.unread(blob, path) {
            unread.insert((*path).to_owned());
        } else {
            fresh.insert(*path, *record);
        }
    }
    work.records_scanned = fresh.len();
    work.facts_scanned = laid.as_ref().map_or(0, Laid::statements);
    if let Some(facts) = &laid_facts {
        fresh.insert(FACTS, facts);
    }
    let tools = repository.tools();
    let said = find_secrets(tools, &fresh)?;
    let secret = |held: bool| held.then_some(Problem::Secret);
    let dump = match (taken.facts, &laid) {
        (None, _) => None,
        // Every statement of it has been scanned: it holds what they did.
        (Some(facts), None) => secret(scanned.judge(&facts.dump, &nothing_flagged)),
        (Some(facts), Some(laid)) => {
            if let Some(flagged) = proven(tools, &facts.dump, laid, &said)? {
                secret(scanned.judge(&facts.dump, &flagged))
            } else {
                // The scan proved nothing of the statements it was given,
                // so none is kept as scanned, and the dump is scanned
                // whole, as every run once scanned it: it opens as a dump
                // does, with no fact's text, and is held for anything
                // found anywhere in it, or for not being read even so.
                work.dump_scanned_whole = true;
                let whole = Record::Bytes(facts.whole.to_vec());
                let whole = find_secrets(tools, &BTreeMap::from([(FACTS, &whole)]))?;
                if whole.unread.is_empty() {
                    secret(!whole.found.is_empty())
                } else {
                    Some(Problem::Unscanned)
                }
            }
        }
    };
    let of_a_record = |path: &String| path != FACTS;
    flagged.extend(
        said.found
            .into_iter()
            .map(|finding| finding.path)
            .filter(of_a_record),
    );
    unread.extend(said.unread.into_iter().filter(of_a_record));
    // A record a scan found something in and didn't read to its end holds
    // a secret, whatever the rest of it holds.
    unread.retain(|path| !flagged.contains(path));
    Ok(Judged {
        flagged,
        unread,
        dump,
    })
}

/// What a scan said of the memory dump's text, as scanned.rs reads it:
/// what it found there, or None where it isn't proven to have read it.
fn of_the_dump(scan: &Scan) -> Option<Vec<Found<'_>>> {
    if scan.unread.contains(FACTS) {
        return None;
    }
    let found = scan
        .found
        .iter()
        .filter(|finding| finding.path == FACTS)
        .map(|finding| (finding.rule.as_str(), finding.first_line, finding.last_line))
        .collect();
    Some(found)
}

/// The statements of a dump a scan flagged, by hash, where the scan is
/// proven to have read every statement it was given and the rest to hold
/// nothing; None where it isn't (scanned.rs).
///
/// Where the scan flagged a statement, the rest are scanned once more
/// without the flagged, and must come back with nothing found: a finding
/// laid to the wrong statement would otherwise pass the one that holds
/// it, for good.
fn proven(
    tools: &Tools,
    dump: &Dump,
    laid: &Laid,
    scan: &Scan,
) -> Result<Option<BTreeSet<String>>> {
    let Some(flagged) = of_the_dump(scan).and_then(|found| laid.said(&found)) else {
        return Ok(None);
    };
    if flagged.is_empty() {
        return Ok(Some(flagged));
    }
    let Some(rest) = dump.laid(&flagged) else {
        return Ok(Some(flagged));
    };
    let again = Record::Bytes(rest.text.clone());
    let second = find_secrets(tools, &BTreeMap::from([(FACTS, &again)]))?;
    let clean = of_the_dump(&second).is_some_and(|found| found.is_empty());
    Ok(clean.then_some(flagged))
}

/// Commit the blobs where they differ from the last commit's.
fn commit_what_moved(
    repository: &Repository,
    head: Option<&str>,
    previous: &BTreeMap<String, String>,
    blobs: &BTreeMap<String, String>,
    mut outcome: Outcome,
) -> Result<Outcome> {
    // The same blobs at the same paths are the same tree, which git
    // needn't be asked to write to say.
    if head.is_some() && blobs == previous {
        return Ok(outcome);
    }
    let tree = repository.write_tree(blobs)?;
    if let Some(head) = head
        && tree == repository.tree_of(head)?
    {
        return Ok(outcome);
    }
    outcome.commit = Some(repository.commit(&tree, head, &summarize(previous, blobs))?);
    Ok(outcome)
}

/// Store the records as blobs, returning each one's blob by backup path.
///
/// Every record read goes to one git, a file by its path and bytes by the
/// path of a scratch file they are written to: a git for each document
/// whose frontmatter names a path, as it once was, is a git for nearly
/// every README. A record taken as an earlier run stored it has its blob
/// already.
fn store(
    repository: &Repository,
    records: &BTreeMap<&str, &Record>,
) -> Result<BTreeMap<String, String>> {
    let mut blobs = BTreeMap::new();
    let mut files: Vec<(&str, PathBuf)> = Vec::new();
    let mut scratch = None;
    for (path, record) in records {
        match record {
            Record::File(file) => files.push((path, file.clone())),
            Record::Bytes(bytes) => {
                let scratch = match &scratch {
                    Some(scratch) => scratch,
                    None => scratch.insert(Scratch::new()?),
                };
                let file = scratch.join(files.len().to_string());
                fs::write(&file, bytes).doing(|| format!("writing {}", file.display()))?;
                files.push((path, file));
            }
            Record::Stored(blob) => {
                blobs.insert((*path).to_owned(), blob.clone());
            }
        }
    }
    let stored = repository.store_files(
        &files
            .iter()
            .map(|(_, file)| file.as_path())
            .collect::<Vec<_>>(),
    )?;
    blobs.extend(files.iter().map(|(path, _)| (*path).to_owned()).zip(stored));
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
    parts.extend(outcome.work.map(Work::words));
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
    parts.extend(named(outcome));
    parts.join("; ")
}

/// The records a run names: the documents the scan flagged, those it
/// isn't proven to have read, and every record held back, with why.
fn named(outcome: &Outcome) -> Vec<String> {
    let mut parts = Vec::new();
    if !outcome.flagged.is_empty() {
        parts.push(format!(
            "flagged in documents: {}",
            outcome.flagged.join(", ")
        ));
    }
    if !outcome.unscanned.is_empty() {
        parts.push(format!(
            "unscanned in documents: {}",
            outcome.unscanned.join(", ")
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
    parts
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
mod moved_tests;
#[cfg(test)]
mod proven_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod unread_tests;
