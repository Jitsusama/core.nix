//! The work-system findings posted to the mesh's `#v2-symbiosis` group
//! that have no fix running here, by owner. On 20 November Joel asked that
//! the cells of his work system keep removing every pain on it and on the
//! mycelial network, and the orchestrator ruled that each owner's open
//! findings there count against it, fixed only once the fix runs where it
//! hurt, never at its merge. A finding closes as a miss does, on the
//! changes every landing note in its thread names once they run here, and
//! one open past a day is filed with its owner, whatever else leads the
//! hour. Cadence reads only this machine, so a finding that hurt another
//! closes on its fix running here, until the node says what each machine
//! runs; one closed only by a merge whose running cadence can't see is
//! held, said beside the count rather than filed. One that needs no change
//! closes on its owner, or the orchestrator, answering it in its thread
//! with "None:" and why, since a close on the ledger alone was filed again
//! the next hour (2 December). One the mesh no longer holds can't be
//! answered, so a "None:" naming it by its id's short end, as the card
//! does, answers it, sent to the group or to one address alone, since a
//! close should cost one reader and not every cell of the group.
//!
//! The mesh doesn't authenticate senders: every cell writes its folder as
//! the same user. So the count trusts what is posted as the mesh does, and
//! guards against slips rather than a cell meaning harm: a file must be
//! the message it names, sent by whom its id says; a landing note closes
//! nothing until the changes it names run here; a note that doubts
//! itself, or was cut short, lands nothing; and a later note adds to the
//! fix rather than replacing it, unless it says "instead".
//!
//! Long because reading the mesh as it moves underneath, and the rules
//! by which a thread's findings, follow-ups and landing notes count, are
//! one account that reads plainest in one place; its cases are in
//! `symbiosis/tests.rs`.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{ErrorKind, Read as _};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

use super::super::{Class, DAY, Measure, count, first_owner};
use super::running::{LASTING, RUN_HERE};
use super::{Checkouts, HELD, Judged, UNRUN, UNSEEN, named, open_misses, repo_word};
use crate::write_whole;

/// The measure's key, from one hour to the next.
pub const KEY: &str = "symbiosis-findings";

/// The mesh group the work system's findings go to.
const GROUP: &str = "#v2-symbiosis";

/// How far back messages are read: about as long as the mesh keeps them.
const WITHIN: i64 = 7 * DAY;

/// How long a finding and what answers it are kept, well past `WITHIN`, so
/// one left open doesn't leave the count as the mesh lets it go, as if
/// fixed. One whose thread holds no landing note or withdrawal is kept
/// past it too, since nothing could have closed it: a finding closes on
/// its owner's fix, never on how long it was quiet.
const KEPT_FOR: i64 = 28 * DAY;

/// How long a finding may stay open before it drags its owner.
const PAST: i64 = DAY;

/// How far before the latest write the last reading saw the next opens
/// files again, in ms: for one written as the last reading listed, and
/// for those written after a clock stepped back by less than the hour
/// between readings. Opening one again only finds it kept already.
const SLACK_MS: i64 = 3_600_000;

/// The latest the hour after another's reads, in ms: the timer runs it at
/// thirteen past each hour to within a second, with a few minutes' room. One
/// orchestrator handing the role to another held it no later than this past
/// its own last hour, so a keep that failed at the handoff, leaving the hour
/// after to hand it off again, can't stretch what it said that counts.
const NEXT_HOUR_MS: i64 = 3_600_000 + 5 * 60_000;

/// How long after it was written a file that doesn't parse may still be
/// one being written, in ms. Past that it is no message, said and left
/// out, so one broken file can't leave the count unjudged, and each hour
/// opening the week since it, until it ages out.
const TORN_FOR_MS: i64 = 5 * 60_000;

/// How much of a message's text is kept, in bytes: the count reads only
/// its opening, and a reading opening a week holds every message at once.
const OPENING: usize = 512;

/// How much of a first line is kept past `OPENING`, in bytes, so a landing
/// note naming many changes is read whole; one longer is marked cut.
const FIRST_LINE: usize = 4096;

/// How much of a message file is read, in bytes; the mesh's are a few
/// thousand, and one past this is no message.
const FILE_AT_MOST: u64 = 1 << 20;

/// How old a kept reading may be for a look by hand to read the mesh past
/// it: one older says no hour keeps it here, and a look would open a week
/// of the mesh each time.
const KEPT_FRESH: i64 = 2 * 3_600;

/// The shape of what a reading keeps: one of another version keeps its
/// messages and reads the week again.
const VERSION: u32 = 2;

/// What the measure says.
const SAYS: &str = "work-system findings in #v2-symbiosis open past a day, with no fix running \
                    here";

/// The word a landing note opens with.
const LANDED: &[&str] = &["landed"];

/// The words a withdrawal opens with.
const WITHDRAWN: &[&str] = &["withdrawn", "withdrawing", "withdraw", "withdrew"];

/// What an answer saying its finding needs no change opens with, colon and
/// all, so "None of the fixes held" closes nothing.
const NONE: &str = "none:";

/// Words that make a landing note doubt itself, as in "Landed core #6000
/// but it still fails": one holding any lands nothing, which errs toward
/// keeping its finding open.
const DOUBTS: &[&str] = &[
    "still", "but", "though", "although", "however", "yet", "broken", "fails", "failing", "failed",
];

/// What a finding's line says when a landing note names no change cadence
/// reads, so only cadence's blindness holds it.
/// Whom a look by hand says a finding naming no owner counts against
/// where no hour has run under an orchestrator yet: the orchestrator, by
/// role, rather than nobody.
const ANY_ORCHESTRATOR: &str = "the orchestrator";

const UNNAMED: &str = ", though cadence can't read a change its landing notes name";

/// A message as far as the count reads one.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
struct Posted {
    id: String,
    #[serde(default)]
    from: String,
    #[serde(default)]
    to: Vec<String>,
    #[serde(default)]
    intent: String,
    #[serde(default)]
    re: Option<String>,
    #[serde(default)]
    supersedes: Option<String>,
    #[serde(default)]
    text: String,
    /// When its sender stamped it, by the sender's clock: a message relayed
    /// here late was sent before it was written here, and a fix it names
    /// may have merged before that.
    #[serde(default)]
    at: Option<String>,
    /// When this machine wrote its file, in ms, by its own clock, never
    /// past the reading's now: what ages and orders a message, since a
    /// sender's clock may run hours fast or slow.
    #[serde(default)]
    written: i64,
    /// Whether its first line was cut short, so it can't be read whole as
    /// a landing note.
    #[serde(default)]
    cut: bool,
}

/// What a reading keeps for the next: the messages that went to the group
/// or answer one that did, every address seen sending, and, in ms, the
/// latest time this machine wrote a message file read, so the next opens
/// only files written since rather than a week's thousands. The harness
/// writes each message whole and renames it into place at once, and moves
/// it into its day's folder only by a rename, which keeps that time; so a
/// sender's clock, or a message relayed late, hides nothing. Each field
/// defaults, so a reading of an older version still parses and keeps its
/// messages, which only it holds past the mesh's week.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
struct Kept {
    v: u32,
    through_ms: i64,
    posted: Vec<Posted>,
    known: BTreeSet<String>,
    orchestrators: BTreeMap<String, i64>,
    orchestrators_from: BTreeMap<String, i64>,
    orchestrators_away: BTreeMap<String, Vec<(i64, i64)>>,
}

/// Who may close a finding beside its owner: the orchestrator `now`, and
/// each one the hour has run under, by the last time it did, in ms, so a
/// None it said while it held the role still closes what it closed once
/// another holds it, and one it says after closes nothing. `from` holds
/// when one new to the role took it, in ms, so what it said before then
/// closes nothing either; one kept before that was known is taken to have
/// held it throughout. `away` holds, for one back in the role, each time
/// another held it between, from its own last hour to its return, so what
/// it said then closes nothing; read without it, as before it was kept,
/// such a None closes, which reopens nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Orchestrators {
    now: String,
    past: BTreeMap<String, i64>,
    from: BTreeMap<String, i64>,
    away: BTreeMap<String, Vec<(i64, i64)>>,
}

impl Orchestrators {
    /// Those kept, `past`, `from` and `away`, with the hour's
    /// `orchestrator` taking the role at `now_ms`, or the latest kept for a
    /// look by hand.
    fn kept((mut past, mut from, mut away): Held, orchestrator: Option<&str>, now_ms: i64) -> Self {
        let now_one = orchestrator.map(str::to_owned).or_else(|| {
            past.iter()
                .max_by_key(|(_, last)| **last)
                .map(|(address, _)| address.clone())
        });
        if let Some(address) = orchestrator {
            // The one before held the role until the first hour run under
            // another, so what it said since its own last hour still
            // counts. It is held just short of now, so the two never tie
            // and the role moves only once, and no later than the hour
            // after its last, in case that hour's keep failed and this one
            // reads the store from before it; one already the latest takes
            // no handoff.
            let latest = past
                .iter()
                .max_by_key(|(_, last)| **last)
                .map(|(was, last)| (was.clone(), *last));
            if let Some((was, last)) = latest {
                let holds = past.get(address).is_some_and(|&mine| mine >= last);
                // One new to the role took it at some time after the last
                // hour run under another, so what it said since counts, but
                // no earlier than the hour before this one, in case that
                // hour's keep failed and the one before still held it then.
                let began = last.max(now_ms - NEXT_HOUR_MS);
                if !past.contains_key(address) {
                    from.entry(address.to_owned()).or_insert(began);
                }
                if !holds {
                    // One back in the role was away from its own last
                    // hour, and holds it anew from the same hour as one
                    // new to it.
                    if let Some(&mine) = past.get(address) {
                        away.entry(address.to_owned())
                            .or_default()
                            .push((mine, began));
                    }
                    past.insert(was, (now_ms - 1).min(last + NEXT_HOUR_MS));
                }
            }
            past.insert(address.to_owned(), now_ms);
        }
        Self {
            now: now_one.unwrap_or_else(|| ANY_ORCHESTRATOR.to_owned()),
            past,
            from,
            away,
        }
    }

    /// Forgets, at `now_ms`, each one last seen past what is kept, unless a
    /// thread kept whole in `posted` still holds what it said while it held
    /// the role, which only it closes; a time one was away from the role is
    /// kept while it is, and forgotten as it is.
    fn forget(&mut self, posted: &[Posted], now_ms: i64) {
        self.past.retain(|address, last| {
            *last >= now_ms - KEPT_FOR * 1000
                || posted
                    .iter()
                    .any(|one| one.from == *address && one.written <= *last)
        });
        let held = &self.past;
        self.from.retain(|address, _| held.contains_key(address));
        self.away.retain(|address, times| {
            times.retain(|&(left, back)| {
                back >= now_ms - KEPT_FOR * 1000
                    || posted
                        .iter()
                        .any(|one| one.from == *address && left < one.written && one.written < back)
            });
            held.contains_key(address) && !times.is_empty()
        });
    }

    /// Whether `one` was said by the orchestrator now, or by one before
    /// while it was, and neither before it took the role nor while it was
    /// away from it.
    fn said(&self, one: &Posted) -> bool {
        let was_away = self.away.get(&one.from).is_some_and(|times| {
            times
                .iter()
                .any(|&(left, back)| left < one.written && one.written < back)
        });
        let began = self
            .from
            .get(&one.from)
            .is_none_or(|&first| one.written >= first);
        let holds = one.from == self.now
            || self
                .past
                .get(&one.from)
                .is_some_and(|&last| one.written <= last);
        !was_away && began && holds
    }
}

/// The orchestrators kept: each by its last hour, when one new to the role
/// took it, and when one back in it was away.
type Held = (
    BTreeMap<String, i64>,
    BTreeMap<String, i64>,
    BTreeMap<String, Vec<(i64, i64)>>,
);

impl From<&str> for Orchestrators {
    fn from(now: &str) -> Self {
        Self {
            now: now.to_owned(),
            ..Self::default()
        }
    }
}

/// A finding counted, its owner, the first line of each landing note
/// counted as its fix, the earliest a fix those name could have merged, in
/// ms, from when they were written here or sent, the first
/// finding of its thread, and the one it follows up after that one's
/// landing note, if it does.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Finding {
    posted: Posted,
    owner: String,
    landed: Vec<String>,
    landed_at: Option<i64>,
    root: usize,
    follows: Option<usize>,
}

/// The findings read for the hour, before their fixes are judged.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Findings {
    found: Vec<Finding>,
    text: String,
    unread: Option<String>,
    unkept: Option<String>,
    orchestrator: String,
}

/// The findings in `#v2-symbiosis` as of `now`, in seconds, read under the
/// harness's state `root` and kept in `folder`. A finding naming no owner
/// counts against `orchestrator`, which assigns it; a look by hand names
/// none and keeps no reading, so it counts against the one the hour last
/// ran under, as the hour does. `None` where no orchestrator is told and no
/// reading was kept within `KEPT_FRESH`: nobody would be asked, and the
/// reading would open a week of the mesh.
#[must_use]
pub fn findings(
    root: &Path,
    folder: &Path,
    now: i64,
    orchestrator: Option<&str>,
) -> Option<Findings> {
    let kept_at = folder.join("symbiosis.json");
    let keeps = orchestrator.is_some();
    let fresh = || {
        std::fs::metadata(&kept_at)
            .and_then(|meta| meta.modified())
            .ok()
            .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
            .and_then(|at| i64::try_from(at.as_secs()).ok())
            .is_some_and(|at| at >= now - KEPT_FRESH)
    };
    if !keeps && !fresh() {
        return None;
    }
    let messages = root.join("mesh-workflow/messages");
    Some(match read(&messages, now, &kept_at, orchestrator) {
        Ok(read) => {
            let found = open_findings(&read.posted, &read.orchestrators, &read.known);
            Findings {
                text: as_misses(&found),
                found,
                unread: (read.unread > 0)
                    .then(|| format!("{} of the mesh's messages unreadable", read.unread)),
                unkept: read.unkept,
                orchestrator: read.orchestrators.now,
            }
        }
        Err(why) => Findings {
            found: Vec::new(),
            text: String::new(),
            unread: Some(why),
            unkept: None,
            orchestrator: orchestrator.unwrap_or(ANY_ORCHESTRATOR).to_owned(),
        },
    })
}

impl Findings {
    /// The findings as lines of the misses' ledger, judged beside them.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The measure, once the findings' fixes are `judged` in `repos`: how
    /// many are open past a day at `now`, against none, each filed with its
    /// own owner. One the mesh couldn't be read for judges none. One held
    /// only because cadence can't see its fix run, couldn't read a main, or
    /// can't read a change a landing note names, is the hour's own
    /// blindness, so it is said beside the count, and kept on the card
    /// past a day, never counted or put to its owner, as a miss held so
    /// is; kept there, its owner's drag stays open while the hour can't
    /// look, rather than closing and being filed again. A follow-up said
    /// after a landing note counts only once the finding it follows has
    /// closed: until that fix runs, it adds to it.
    pub(super) fn measured(&self, repos: &Checkouts, judged: &Judged<'_>, now: i64) -> Measure {
        let mut measure = Measure {
            key: KEY.to_owned(),
            class: Class::Cells,
            says: SAYS.to_owned(),
            now: 0.0,
            target: None,
            owner: self.orchestrator.clone(),
            behind: Vec::new(),
        };
        if let Some(why) = &self.unread {
            let unkept = self
                .unkept
                .as_ref()
                .map_or_else(String::new, |unkept| format!("; {unkept}"));
            measure.says = format!("{SAYS} ({why}, so none judged){unkept}");
            return measure;
        }
        let all = open_misses(&self.text, repos, judged);
        let mut lines: Vec<&str> = all.behind.iter().map(String::as_str).collect();
        let mut owners: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        let mut unseen = 0;
        let mut open = vec![false; self.found.len()];
        for (index, finding) in self.found.iter().enumerate() {
            let name = named_as(&finding.posted);
            // The ledger's open lines name an owner by its first word, as
            // "the orchestrator" by "the".
            let opens = format!("{name} · {}", first_owner(&finding.owner));
            // Each open line is one finding's, taken once, its note after
            // its owner opening with a comma, so neither a finding named
            // alike nor an owner's longer name can take another's.
            let at = lines.iter().position(|line| {
                line.strip_prefix(opens.as_str())
                    .is_some_and(|note| note.is_empty() || note.starts_with(','))
            });
            let line = at.map(|at| &lines.remove(at)[opens.len()..]);
            // One with no landing note has nothing that could close it, so
            // a line not found for it is open as it stands, never fixed.
            let line = line.or_else(|| finding.landed.is_empty().then_some(""));
            // A note naming a change in a repository cadence can't read
            // holds the finding, as the hour's blindness, only once every
            // change it can read has run, or where none is named: a fix
            // still merging stays its owner's.
            let readable = finding
                .landed
                .iter()
                .any(|note| !named(note, repos).is_empty());
            let unnamed = finding
                .landed
                .iter()
                .any(|note| names_unreadable(note, repos))
                && (line.is_none() || !readable);
            let note = if unnamed { Some(UNNAMED) } else { line };
            // A follow-up folds into a finding open; beneath one held for
            // good, by a change cadence can't read, it counts on its own,
            // so a regression still reaches an owner. An hour that can't
            // look keeps it folded, since its fix may still be on its way.
            open[index] = note.is_some_and(|note| !held_for_good(note));
            if finding.follows.is_some_and(|it| open[it]) {
                continue;
            }
            let Some(note) = note else {
                unseen += usize::from(merged_unseen(finding, repos));
                continue;
            };
            let old = finding.posted.written / 1000 <= now - PAST;
            // Each line ends with its owner, whom its drag is filed with.
            let said = format!("{name}{note} · {}", finding.owner);
            if held_unseen(note) {
                unseen += 1;
                if old {
                    measure.behind.push(said);
                }
                continue;
            }
            let counts = owners.entry(finding.owner.as_str()).or_default();
            counts.0 += 1;
            if old {
                counts.1 += 1;
                measure.behind.push(said);
            }
        }
        if unseen > 0 {
            measure.says = format!("{SAYS}; {unseen} more held where cadence can't see it run");
        }
        if !owners.is_empty() {
            let each: Vec<String> = owners
                .iter()
                .map(|(owner, (open, old))| format!("{owner} {open} ({old} past a day)"))
                .collect();
            measure.says = format!("{}; open: {}", measure.says, each.join(", "));
        }
        if let Some(why) = &self.unkept {
            measure.says = format!("{}; {why}", measure.says);
        }
        measure.now = count(
            measure
                .behind
                .iter()
                .filter(|line| !held_unseen(line))
                .count(),
        );
        measure.target = Some(0.0);
        measure
    }
}

/// Whether a finding's line holds it only because the hour couldn't look:
/// a main unread, a change a landing note names unread, or what runs here
/// unseen. Such a line stays on the card, never counted or put to its
/// owner.
/// Each mark opens with a comma, which a finding's own words never carry,
/// so its text can't read as the hour's.
#[must_use]
pub fn held_unseen(line: &str) -> bool {
    line.contains(", though cadence couldn't read")
        || held_for_good(line)
        || line.split_once(HELD).is_some_and(|(_, why)| {
            why.split_once(UNRUN)
                .is_some_and(|(_, unrun)| unrun.starts_with(UNSEEN))
        })
}

/// Whether a finding's line is held for as long as the finding is kept: by
/// a change a landing note names in a repository cadence can't read, or a
/// merged change whose running no fetch or listing will show. A main
/// unread, or what runs here otherwise unseen, is held only until a
/// reading sees; a merge in a repository whose running revision cadence
/// doesn't read closes, counted apart.
#[must_use]
pub fn held_for_good(line: &str) -> bool {
    line.contains(UNNAMED)
        || line.split_once(HELD).is_some_and(|(_, why)| {
            why.split_once(UNRUN)
                .is_some_and(|(_, unrun)| LASTING.iter().any(|lasting| unrun.starts_with(lasting)))
        })
}

/// Whether `finding`, closed, was closed by a change in a repository
/// whose running revision cadence doesn't read, so only by its merge.
fn merged_unseen(finding: &Finding, repos: &Checkouts) -> bool {
    finding
        .landed
        .iter()
        .flat_map(|line| named(line, repos))
        .any(|change| !RUN_HERE.contains(&change.repo.as_str()))
}

/// Whether `note` names a change by a `#N` after a word naming a repository
/// cadence can't read, as `mycelial-node #12`. Only a word shaped like a
/// repository's name, joined by `-`, `.` or `_` once any owner before a
/// `/` is dropped, reads as one, so `Jitsusama/core.nix#6000` is core's: a
/// plain word, as in `Landed #6000` or `fixes #5990`, names none, so a
/// note's readable changes still close its finding and a note naming
/// nothing keeps it its owner's, erring toward open.
fn names_unreadable(note: &str, repos: &Checkouts) -> bool {
    note.match_indices('#').any(|(at, _)| {
        let numbered = note[at + 1..].starts_with(|c: char| c.is_ascii_digit());
        let word = repo_word(&note[..at]);
        numbered
            && word.contains(['-', '.', '_'])
            && word.chars().any(|c| c.is_ascii_alphabetic())
            && named(&format!("{word} #1"), repos).is_empty()
    })
}

/// A reading of the mesh: the messages kept, the addresses seen sending,
/// and how many files written since the last couldn't be read.
struct Read {
    posted: Vec<Posted>,
    known: BTreeSet<String>,
    unread: usize,
    orchestrators: Orchestrators,
    /// Why the reading wasn't kept, where it wasn't: the next then opens
    /// again what this did, and, should the role have moved now or since,
    /// can't tell in which hour since the last kept one it moved. It holds
    /// the one before to the role until `NEXT_HOUR_MS` after the last kept
    /// hour ran, or its own hour if sooner, and starts a new one from
    /// `NEXT_HOUR_MS` before its own hour, or the last kept one if later,
    /// where a returning one's time away ends. A None either said outside
    /// that closes nothing and is asked again, and one said where the two
    /// meet counts for either. A move undone before an hour is kept isn't
    /// seen by the hour that keeps, so the one kept holds the role
    /// throughout and its Nones close.
    unkept: Option<String>,
}

/// A message file listed: where it is, its name, and when this machine
/// wrote it, in ms.
pub(in crate::hour::measures) type Listed = (PathBuf, String, i64);

/// The messages under `messages` of the last `WITHIN` before `now` that
/// went to the group or answer or withdraw one that did, oldest first,
/// opening only the files written since the reading kept at `kept_at`,
/// which it keeps for the next where an `orchestrator` is named, a finding
/// naming no owner counting against it, or, on a look by hand naming none,
/// against the one the hour last ran under. A folder, an entry, a file's time or a
/// kept reading that can't be read or doesn't parse is an error, since
/// reading none would drop each finding only it holds past the mesh's week
/// and read them as fixed; one of another version keeps its messages and
/// reads the week anew.
fn read(
    messages: &Path,
    now: i64,
    kept_at: &Path,
    orchestrator: Option<&str>,
) -> Result<Read, String> {
    let kept: Kept = match std::fs::read(kept_at) {
        Ok(json) => match serde_json::from_slice::<Kept>(&json) {
            Ok(kept) if kept.v == VERSION => kept,
            Ok(kept) => {
                eprintln!(
                    "cadence: {} is of version {}, so its messages are kept and the week is read \
                     anew",
                    kept_at.display(),
                    kept.v
                );
                Kept {
                    through_ms: 0,
                    ..kept
                }
            }
            Err(error) => {
                return Err(format!(
                    "the reading kept in {} doesn't parse ({error}); moved aside, the week \
                     would be read anew, forgetting what only it held",
                    kept_at.display()
                ));
            }
        },
        Err(error) if error.kind() == ErrorKind::NotFound => Kept::default(),
        Err(error) => {
            return Err(format!(
                "the reading kept in {} can't be read: {error}",
                kept_at.display()
            ));
        }
    };
    let now_ms = now * 1000;
    // A mark past now says this machine's clock stepped back since it was
    // kept, and a file written in the step would sit behind it, so the
    // week is read anew.
    let mark = if kept.through_ms > now_ms {
        0
    } else {
        kept.through_ms
    };
    let from_ms = (now_ms - WITHIN * 1000).max(mark - SLACK_MS);
    let (listed, mut known) = listed(messages, from_ms, now_ms - WITHIN * 1000)
        .map_err(|error| format!("the mesh's messages can't be listed: {error}"))?;
    known.extend(kept.known);
    let mut orchestrators = Orchestrators::kept(
        (
            kept.orchestrators,
            kept.orchestrators_from,
            kept.orchestrators_away,
        ),
        orchestrator,
        now_ms,
    );
    let opened = opened(listed, now_ms, mark);
    let posted = kept_beside(kept.posted, opened.posted, now_ms, &known, &orchestrators);
    orchestrators.forget(&posted, now_ms);
    known.extend(posted.iter().map(|one| one.from.clone()));
    let mut unkept = None;
    if orchestrator.is_some() {
        let kept = Kept {
            v: VERSION,
            through_ms: opened.through_ms,
            posted: posted.clone(),
            known: known.clone(),
            orchestrators: orchestrators.past.clone(),
            orchestrators_from: orchestrators.from.clone(),
            orchestrators_away: orchestrators.away.clone(),
        };
        // Said on the card, as a failure to keep costs the next reading
        // its opens again, and one that keeps failing a week of them.
        if let Err(error) = serde_json::to_string(&kept)
            .map_err(std::io::Error::from)
            .and_then(|json| write_whole(kept_at, &json))
        {
            eprintln!(
                "cadence: keeping #v2-symbiosis in {}: {error}",
                kept_at.display()
            );
            unkept = Some(format!(
                "not kept, so until it is the next reading opens this one's messages \
                 again. Should the role have moved, now or since, that reading holds a past \
                 orchestrator to it only until an hour and five minutes after the last kept \
                 hour ran, or its own hour if sooner, and a new one from an hour and five \
                 minutes before its own hour, or the last kept one if later, where a \
                 returning one's time away ends too. A None said outside those closes \
                 nothing and is asked again, and one said where they meet counts for either. \
                 A move undone before an hour is kept isn't seen by the hour that keeps, so \
                 the orchestrator kept holds the role throughout and its Nones close: {error}"
            ));
        }
    }
    Ok(Read {
        posted,
        known,
        unread: opened.unread,
        orchestrators,
        unkept,
    })
}

/// What a reading opened: the genuine messages, oldest first, how many
/// files couldn't be read, and the mark the next reading starts from.
struct Opened {
    posted: Vec<Posted>,
    unread: usize,
    through_ms: i64,
}

/// The bytes of the mesh's file at `path`, as far as `FILE_AT_MOST`, so
/// one file of any size costs no more than that to read.
pub(in crate::hour::measures) fn opened_at_most(path: &Path) -> std::io::Result<Vec<u8>> {
    let mut json = Vec::new();
    std::fs::File::open(path)?
        .take(FILE_AT_MOST)
        .read_to_end(&mut json)?;
    Ok(json)
}

/// The messages the files `listed` hold as of `now_ms`, after a reading
/// that got as far as `mark`. A file that can't be read, or doesn't parse
/// while it may still be being written, is counted and holds the next
/// reading back to it; one moved since it was listed holds it back
/// uncounted, since the next lists it in its day's folder, unless it is
/// near the week's end, which the harness expires; one that doesn't parse
/// long after it was written is no message, said and left out. A file is
/// read only as far as `FILE_AT_MOST`.
fn opened(listed: Vec<Listed>, now_ms: i64, mark: i64) -> Opened {
    let mut through_ms = mark;
    let mut held: Option<i64> = None;
    let mut unread = 0;
    let mut posted = Vec::new();
    for (path, name, written) in listed {
        let at = written.min(now_ms);
        through_ms = through_ms.max(at);
        let read = opened_at_most(&path);
        let parsed = match read {
            Ok(json) => serde_json::from_slice::<Posted>(&json)
                .map_err(|error| (error.to_string(), now_ms - written >= TORN_FOR_MS)),
            Err(error) if error.kind() == ErrorKind::NotFound => {
                // Held back to one at the week's end, a full reading racing
                // the harness's expiry would leave the next to read it all.
                if at >= now_ms - (WITHIN - DAY) * 1000 {
                    held = Some(held.map_or(at, |held| held.min(at)));
                }
                continue;
            }
            Err(error) => Err((error.to_string(), false)),
        };
        match parsed {
            Ok(mut one) if genuine(&one, &name) => {
                one.written = at;
                one.cut = cut_to_opening(&mut one.text);
                posted.push(one);
            }
            Ok(_) => eprintln!("cadence: {name} isn't the message it names, so it's left out"),
            Err((why, true)) => {
                eprintln!(
                    "cadence: {} is no message ({why}), so it's left out",
                    path.display()
                );
            }
            Err((why, false)) => {
                eprintln!("cadence: can't read {} yet: {why}", path.display());
                unread += 1;
                held = Some(held.map_or(at, |held| held.min(at)));
            }
        }
    }
    if let Some(at) = held {
        through_ms = through_ms.min(at);
    }
    posted.sort_by(by_written);
    Opened {
        posted,
        unread,
        through_ms,
    }
}

/// Cuts `text` to its opening, `OPENING` bytes or its whole first line if
/// longer, up to `FIRST_LINE`. Whether that cut its first line short.
fn cut_to_opening(text: &mut String) -> bool {
    let first = text.find('\n').unwrap_or(text.len());
    let keep = first.clamp(OPENING, FIRST_LINE);
    if text.len() <= keep {
        return false;
    }
    let end = (0..=keep)
        .rev()
        .find(|&at| text.is_char_boundary(at))
        .unwrap_or_default();
    text.truncate(end);
    end < first
}

/// Messages in the order this machine wrote them, then by id.
fn by_written(one: &Posted, other: &Posted) -> Ordering {
    one.written
        .cmp(&other.written)
        .then_with(|| one.id.cmp(&other.id))
}

/// Each message file under `messages` written at `from_ms` or later, by
/// this machine's clock, in the folder itself and in each folder for a
/// day the harness files messages into, from the day before `since_ms`
/// on, since one relayed late may be filed under the day it was sent;
/// and the address of every sender a file listed is named for. Files
/// being written, named from a dot, are left for the next, and only plain
/// files are listed, never a link or a pipe. A day's folder or a file the
/// harness took away as it was listed is passed over: it moves only what
/// is old, read already, or expired, and into a day's folder, which is
/// gathered only once the folder itself is listed, so one moved meanwhile
/// is listed there.
pub(in crate::hour::measures) fn listed(
    messages: &Path,
    from_ms: i64,
    since_ms: i64,
) -> std::io::Result<(Vec<Listed>, BTreeSet<String>)> {
    let earliest = jiff::Timestamp::from_millisecond(since_ms - DAY * 1000)
        .map(|at| at.strftime("%Y-%m-%d").to_string())
        .unwrap_or_default();
    let dated = |name: &str| name.len() == 10 && name.as_bytes()[4] == b'-';
    let mut listed = Vec::new();
    let mut known = BTreeSet::new();
    list_in(messages, messages, from_ms, &mut listed, &mut known)?;
    let mut folders = Vec::new();
    for entry in std::fs::read_dir(messages)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if dated(&name) && name >= earliest && entry.file_type()?.is_dir() {
            folders.push(entry.path());
        }
    }
    for folder in folders {
        list_in(messages, &folder, from_ms, &mut listed, &mut known)?;
    }
    Ok((listed, known))
}

/// Adds to `listed` each message file in `folder`, under `messages`,
/// written at `from_ms` or later, and to `known` each sender one is named
/// for, as `listed` says.
fn list_in(
    messages: &Path,
    folder: &Path,
    from_ms: i64,
    listed: &mut Vec<Listed>,
    known: &mut BTreeSet<String>,
) -> std::io::Result<()> {
    let entries = match std::fs::read_dir(folder) {
        Err(error) if error.kind() == ErrorKind::NotFound && folder != messages => return Ok(()),
        entries => entries.map_err(|error| in_folder(folder, &error))?,
    };
    for entry in entries {
        let entry = entry.map_err(|error| in_folder(folder, &error))?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let json = Path::new(&name)
            .extension()
            .is_some_and(|ext| ext == "json");
        if name.starts_with('.') || !json {
            continue;
        }
        match entry.file_type() {
            Ok(kind) if kind.is_file() => {}
            Ok(_) => continue,
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(in_folder(folder, &error)),
        }
        if let Some(from) = name.split('-').nth(1).filter(|from| is_address(from)) {
            known.insert(from.to_owned());
        }
        let written = match entry.metadata().and_then(|meta| meta.modified()) {
            Ok(at) => at
                .duration_since(UNIX_EPOCH)
                .ok()
                .and_then(|at| i64::try_from(at.as_millis()).ok())
                .unwrap_or_default(),
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(in_folder(folder, &error)),
        };
        if written >= from_ms {
            listed.push((entry.path(), name, written));
        }
    }
    Ok(())
}

/// `error`, saying the `folder` it came from.
fn in_folder(folder: &Path, error: &std::io::Error) -> std::io::Error {
    std::io::Error::new(error.kind(), format!("{}: {error}", folder.display()))
}

/// Whether `one` is the message its file `name` names, sent by whom its id
/// says, so no file can stand in for another message or another sender.
fn genuine(one: &Posted, name: &str) -> bool {
    name.strip_suffix(".json") == Some(one.id.as_str())
        && one.id.split('-').nth(1) == Some(one.from.as_str())
}

/// What was `kept`, with what was `opened` since, in the order this
/// machine wrote them, that went to the group or answers or withdraws a
/// message kept, or may land or withdraw one; each once, aged from when
/// it was first written here, none written past `KEPT_FOR` before
/// `now_ms` but the thread of a finding still counted open with no
/// landing note, and only a finding or what follows or withdraws it past
/// `WITHIN`, so a finding left open keeps counting and one withdrawn
/// stays withdrawn. One sent
/// off the group that may land or withdraw is kept whether or not what it
/// answers is yet, so one written here before the finding it answers
/// still counts once that comes. A thread is kept whole while any of it is,
/// so a finding a None or a landing note closed never leaves what was said
/// beneath it to count on its own. A None that answers nothing is kept
/// once it names a finding kept here, whomever it was sent to and
/// whichever of the two was opened first. Who closes a finding is read as the
/// count reads it: its owner among the `known` addresses, else the
/// `orchestrators`.
fn kept_beside(
    kept: Vec<Posted>,
    opened: Vec<Posted>,
    now_ms: i64,
    known: &BTreeSet<String>,
    orchestrators: &Orchestrators,
) -> Vec<Posted> {
    let mut posted: BTreeMap<String, Posted> =
        kept.into_iter().map(|one| (one.id.clone(), one)).collect();
    let mut aside = Vec::new();
    for one in opened {
        let answers = |id: &Option<String>| id.as_ref().is_some_and(|id| posted.contains_key(id));
        let settles = one.supersedes.is_some()
            || (one.re.is_some()
                && (opens_with(&one, LANDED) || opens_with(&one, WITHDRAWN) || says_none(&one)));
        if one.to.iter().any(|to| to == GROUP)
            || answers(&one.re)
            || answers(&one.supersedes)
            || settles
        {
            // A file dated ahead is opened again each hour as written then,
            // so it keeps the time it was first written here.
            let written = posted
                .get(&one.id)
                .map_or(one.written, |was| was.written.min(one.written));
            posted.insert(one.id.clone(), Posted { written, ..one });
        } else if one.re.is_none() && says_none(&one) {
            aside.push(one);
        }
    }
    // A None sent to one address, not the group, is kept once every
    // finding opened this hour is, if it names one; one kept before stays
    // as it was kept, answering what it named.
    for one in aside {
        if named_by_none(&one, &posted).is_some() {
            posted.entry(one.id.clone()).or_insert(one);
        }
    }
    // A None naming a finding by name, as one the mesh has let go must be,
    // answers it.
    let named: Vec<(String, String)> = posted
        .values()
        .filter(|one| one.re.is_none())
        .filter_map(|one| Some((one.id.clone(), named_by_none(one, &posted)?)))
        .collect();
    for (id, finding) in named {
        if let Some(one) = posted.get_mut(&id) {
            one.re = Some(finding);
        }
    }
    let threaded: BTreeSet<String> = posted
        .values()
        .filter(|one| lineage(&posted, one).any(|id| posted.get(id).is_some_and(is_finding)))
        .map(|one| one.id.clone())
        .collect();
    let mut known = known.clone();
    known.extend(posted.values().map(|one| one.from.clone()));
    let held = unlanded(&posted, &known, orchestrators);
    let stays = |one: &Posted| {
        (one.written >= now_ms - KEPT_FOR * 1000 || held.contains(&one.id))
            && (one.written >= now_ms - WITHIN * 1000 || threaded.contains(&one.id))
    };
    let staying: BTreeSet<String> = posted
        .values()
        .filter(|one| stays(one))
        .map(|one| root_of(&posted, one))
        .collect();
    let mut posted: Vec<Posted> = posted
        .values()
        .filter(|one| stays(one) || staying.contains(&root_of(&posted, one)))
        .cloned()
        .collect();
    posted.sort_by(by_written);
    posted
}

/// The messages of `posted` in the whole thread of a finding counted open
/// with no landing note, as the hour counts them, so its follow-ups and
/// any landing note on one before it stay beside it. Nothing could have
/// closed one, so it is kept however old, since a finding closes on its
/// owner's fix, never on how long it was quiet. Its owners are read from
/// `known` and the `orchestrators`, as the count reads them.
fn unlanded(
    posted: &BTreeMap<String, Posted>,
    known: &BTreeSet<String>,
    orchestrators: &Orchestrators,
) -> BTreeSet<String> {
    let all: Vec<Posted> = posted.values().cloned().collect();
    let roots: BTreeSet<String> = open_findings(&all, orchestrators, known)
        .iter()
        .filter(|finding| finding.landed.is_empty())
        .map(|finding| root_of(posted, &finding.posted))
        .collect();
    posted
        .values()
        .filter(|one| roots.contains(&root_of(posted, one)))
        .map(|one| one.id.clone())
        .collect()
}

/// The first message of `one`'s thread that `posted` holds.
fn root_of(posted: &BTreeMap<String, Posted>, one: &Posted) -> String {
    ancestors(posted, one)
        .last()
        .unwrap_or(one.id.as_str())
        .to_owned()
}

/// `one`'s own id, the messages it answers, and the one it supersedes with
/// those that one answers, as far as `posted` holds them.
fn lineage<'a>(
    posted: &'a BTreeMap<String, Posted>,
    one: &'a Posted,
) -> impl Iterator<Item = &'a str> + 'a {
    let superseded = one.supersedes.as_deref().and_then(|id| posted.get(id));
    std::iter::once(one.id.as_str())
        .chain(ancestors(posted, one))
        .chain(
            superseded
                .into_iter()
                .flat_map(move |it| std::iter::once(it.id.as_str()).chain(ancestors(posted, it))),
        )
}

/// The messages `one` answers, nearest first, as far as `posted` holds
/// them, never looping.
fn ancestors<'a>(
    posted: &'a BTreeMap<String, Posted>,
    one: &'a Posted,
) -> impl Iterator<Item = &'a str> + 'a {
    let mut seen = BTreeSet::new();
    std::iter::successors(one.re.as_deref(), move |id| {
        posted.get(*id).and_then(|parent| parent.re.as_deref())
    })
    .take_while(move |id| seen.insert(*id))
}

/// Whether `one` is a finding sent to the group.
fn is_finding(one: &Posted) -> bool {
    one.intent == "finding" && one.to.iter().any(|to| to == GROUP)
}

/// The findings `posted` holds that are neither withdrawn nor added to
/// another, oldest first, each with the landing notes in its thread, read
/// in the order written but never before what each answers. A finding
/// answering another adds to the latest counted in its thread while that
/// one has no landing note yet, and counts on its own otherwise, owned as
/// the thread's first unless it names its owner, following that latest
/// one, so one saying a fixed finding is back counts again once that fix
/// runs. A landing note, sent as whatever, counts for the finding it
/// answers and every one counted in its thread since, so a note on the
/// first closes a regression said beneath it too. A finding is withdrawn
/// by its sender superseding it, or answering it with a withdrawal, and
/// closed by the owner it counts against, or one of the `orchestrators`,
/// answering it with "None:" and why; that closes each finding said
/// beneath it before the None too, as a landing note does, and one said
/// after counts anew, as the latest of the thread, so a landing note on
/// the closed one reaches it.
fn open_findings(
    posted: &[Posted],
    orchestrators: &Orchestrators,
    known: &BTreeSet<String>,
) -> Vec<Finding> {
    let by_id: BTreeMap<String, Posted> = posted
        .iter()
        .map(|one| (one.id.clone(), one.clone()))
        .collect();
    // A withdrawal, or a note saying none is needed, is no finding,
    // whatever it was sent as, and a None stays none once what it
    // answers ages out.
    let takes_back = |one: &Posted| {
        let answered = one.re.as_ref().and_then(|re| by_id.get(re));
        (answered.is_some_and(|it| it.from == one.from) && opens_with(one, WITHDRAWN))
            || opens_none(one)
    };
    // A message written here before what it answers, as one relayed late
    // may be, is read just after it.
    let mut ordered: Vec<&Posted> = posted.iter().collect();
    ordered.sort_by_cached_key(|one| {
        let above: Vec<i64> = ancestors(&by_id, one)
            .filter_map(|id| by_id.get(id))
            .map(|it| it.written)
            .collect();
        let after = above.iter().copied().fold(one.written, i64::max);
        (after, above.len(), one.written, one.id.clone())
    });
    let mut found: Vec<Finding> = Vec::new();
    let mut counted_as: BTreeMap<&str, usize> = BTreeMap::new();
    // Each finding closed by a None, with when and whose it was, and
    // whether it was counted against the orchestrator for naming no owner.
    let mut closed: BTreeMap<&str, (i64, String, bool)> = BTreeMap::new();
    // The threads, by their first, counted against the orchestrator for
    // naming no owner.
    let mut by_role_only: BTreeSet<usize> = BTreeSet::new();
    for one in ordered {
        let (thread, under) = nearest(&by_id, one, &counted_as, &closed);
        // A landing note beneath a finding a None closed lands nothing, but
        // is no finding either.
        let lands = (thread.is_some() || under.is_some()) && opens_with(one, LANDED) && whole(one);
        if is_finding(one) && !lands && !takes_back(one) {
            if let Some(was) = under.as_ref().filter(|(at, ..)| one.written <= *at) {
                closed.insert(&one.id, was.clone());
                continue;
            }
            // Counted against the owner it names, else its thread's first's,
            // else the orchestrator, who alone of the rest may close it, and
            // only as the orchestrator, from when it took the role.
            let named = owner(one, known);
            let by_role = named.is_none()
                && match (thread, &under) {
                    (Some(at), _) => by_role_only.contains(&found[at].root),
                    (None, Some((.., by_role))) => *by_role,
                    (None, None) => true,
                };
            let counted = named.unwrap_or_else(|| match (thread, &under) {
                (Some(at), _) => found[found[at].root].owner.clone(),
                (None, Some((_, owner, _))) => owner.clone(),
                (None, None) => orchestrators.now.clone(),
            });
            if withdrawn(posted, one) {
                continue;
            }
            let follows = if let Some(at) = thread {
                let root = found[at].root;
                let latest = (root..found.len())
                    .rev()
                    .find(|&index| found[index].root == root)
                    .unwrap_or(root);
                if found[latest].landed.is_empty() {
                    counted_as.insert(&one.id, latest);
                    continue;
                }
                Some(latest)
            } else {
                None
            };
            // Only one counting on its own is closed by a None; one added to
            // another closes with it.
            let owning = (!by_role).then_some(counted.as_str());
            if let Some(at) = said_none(posted, one, owning, orchestrators) {
                closed.insert(&one.id, (at, counted, by_role));
                continue;
            }
            let root = follows.map_or(found.len(), |latest| found[latest].root);
            // One counted anew beneath a closed finding is that thread's
            // latest, so what answers the closed one reaches it.
            if thread.is_none() && under.is_some() {
                for id in ancestors(&by_id, one) {
                    if closed.contains_key(id) {
                        counted_as.entry(id).or_insert(found.len());
                    }
                }
            }
            if by_role && root == found.len() {
                by_role_only.insert(root);
            }
            counted_as.insert(&one.id, found.len());
            found.push(Finding {
                posted: one.clone(),
                owner: counted,
                landed: Vec::new(),
                landed_at: None,
                root,
                follows,
            });
        } else if let Some(at) = thread.filter(|_| lands) {
            let line = one.text.lines().next().unwrap_or_default();
            let root = found[at].root;
            let from = could_merge_from(one);
            for it in found.iter_mut().skip(at).filter(|it| it.root == root) {
                land(it, line, from);
            }
        }
    }
    found
}

/// The earliest a change `one` names could have merged, in ms: when it was
/// sent, where its sender stamped it before it was written here, as a note
/// relayed late was, but never further back than it is kept for.
fn could_merge_from(one: &Posted) -> i64 {
    let sent = one
        .at
        .as_deref()
        .and_then(|at| at.parse::<jiff::Timestamp>().ok())
        .map(jiff::Timestamp::as_millisecond);
    sent.map_or(one.written, |sent| {
        sent.clamp(one.written - KEPT_FOR * 1000, one.written)
    })
}

/// Whether `one`'s first line can be read whole as a landing note: not
/// cut short, and not doubting itself in any of `DOUBTS`.
fn whole(one: &Posted) -> bool {
    let line = one.text.lines().next().unwrap_or_default();
    !one.cut
        && !line
            .split(|c: char| !c.is_ascii_alphabetic())
            .any(|word| DOUBTS.iter().any(|doubt| word.eq_ignore_ascii_case(doubt)))
}

/// Counts the landing note opening with `line`, written at `at`, as part
/// of `finding`'s fix. One saying it lands "instead" replaces those before
/// it, unless it says "not" or "rather" too, as in "not instead of
/// #6020"; any other adds to them, so a fix landed in parts closes only
/// once every part runs.
fn land(finding: &mut Finding, line: &str, at: i64) {
    let words: Vec<&str> = line.split(|c: char| !c.is_ascii_alphabetic()).collect();
    let says = |word: &str| words.iter().any(|it| it.eq_ignore_ascii_case(word));
    let instead = says("instead") && !says("not") && !says("rather");
    if instead {
        finding.landed.clear();
        finding.landed_at = None;
    }
    finding.landed.push(line.to_owned());
    // The earliest any counted note could have merged from, since a note
    // written here later may have been sent sooner.
    finding.landed_at = Some(finding.landed_at.map_or(at, |was| was.min(at)));
}

/// Whether `one`'s opening, after its sender's address, is one of `words`,
/// in any case, as a whole word in a first sentence that asks nothing:
/// "IKQ63G: withdrawn", "Landed core #6000.", never "Landed? No" or
/// "Landed core #6000? It still fails".
fn opens_with(one: &Posted, words: &[&str]) -> bool {
    let opening = opening(one);
    if asks(opening) {
        return false;
    }
    words.iter().any(|word| {
        opening
            .get(..word.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(word))
            && !opening[word.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '?')
    })
}

/// Whether `finding`'s sender took it back in `posted`, by superseding it
/// or answering it with a withdrawal.
fn withdrawn(posted: &[Posted], finding: &Posted) -> bool {
    posted.iter().any(|one| {
        one.from == finding.from
            && (one.supersedes.as_deref() == Some(finding.id.as_str())
                || (one.re.as_deref() == Some(finding.id.as_str()) && opens_with(one, WITHDRAWN)))
    })
}

/// When `owner`, or one of the `orchestrators` while it was, first
/// answered `finding` that it needs none, if either did. A finding counted
/// against the orchestrator only for naming no owner has no `owner`, so
/// the orchestrator closes it as such, from when it took the role.
fn said_none(
    posted: &[Posted],
    finding: &Posted,
    owner: Option<&str>,
    orchestrators: &Orchestrators,
) -> Option<i64> {
    posted
        .iter()
        .filter(|one| {
            one.re.as_deref() == Some(finding.id.as_str())
                && !one.from.is_empty()
                && (owner.is_some_and(|owner| one.from == owner) || orchestrators.said(one))
                && says_none(one)
        })
        .map(|one| one.written)
        .min()
}

/// The nearest of `one`'s ancestors that is counted, as its index in what
/// is found, or closed by a None, with when and whose that None was, and
/// whether the role alone could close it.
fn nearest(
    by_id: &BTreeMap<String, Posted>,
    one: &Posted,
    counted_as: &BTreeMap<&str, usize>,
    closed: &BTreeMap<&str, (i64, String, bool)>,
) -> (Option<usize>, Option<(i64, String, bool)>) {
    for id in ancestors(by_id, one) {
        if let Some(&at) = counted_as.get(id) {
            return (Some(at), None);
        }
        if let Some(was) = closed.get(id) {
            return (None, Some(was.clone()));
        }
    }
    (None, None)
}

/// Whether `one` says the finding it answers needs no change: its opening,
/// after its sender's address, is `NONE` in any case, in a first sentence
/// that asks nothing, then why, as in "WCJQSG: None: superseded by its own
/// line".
fn says_none(one: &Posted) -> bool {
    opens_none(one) && reasoned(&opening(one)[NONE.len()..])
}

/// Whether `one` opens as a None, said why or not: no finding either way.
fn opens_none(one: &Posted) -> bool {
    let opening = opening(one);
    !asks(opening)
        && opening
            .get(..NONE.len())
            .is_some_and(|start| start.eq_ignore_ascii_case(NONE))
}

/// Whether `words` say why, in a word of prose: letters alone, with no
/// digit as an id holds, a small one as no address has, and not the eight
/// hex digits an id's end can be all in letters.
fn reasoned(words: &str) -> bool {
    words.split_whitespace().any(|word| {
        let word = word.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        word.chars()
            .all(|c| c.is_ascii_alphabetic() || c == '-' || c == '\'')
            && word.chars().any(|c| c.is_ascii_lowercase())
            && !(word.len() >= 8 && word.chars().all(|c| c.is_ascii_hexdigit()))
    })
}

/// The finding in `posted` that `one`, a None, names first after its
/// colon, by its id or its id's short end, if just one is so named.
fn named_by_none(one: &Posted, posted: &BTreeMap<String, Posted>) -> Option<String> {
    if !says_none(one) {
        return None;
    }
    // No name reads as a reason, so why is said after it; and a finding is
    // named only once said.
    let name = opening(one)[NONE.len()..]
        .split_whitespace()
        .next()?
        .trim_matches(|c: char| !c.is_ascii_alphanumeric());
    let mut named = posted.values().filter(|it| {
        is_finding(it)
            && it.written <= one.written
            && (it.id.eq_ignore_ascii_case(name) || short_of(&it.id).eq_ignore_ascii_case(name))
    });
    let found = named.next()?;
    named.next().is_none().then(|| found.id.clone())
}

/// `one`'s text past its sender's address and what follows it.
fn opening(one: &Posted) -> &str {
    let opening = one.text.trim_start();
    let opening = opening.strip_prefix(one.from.as_str()).unwrap_or(opening);
    opening.trim_start_matches([':', ',', ' '])
}

/// Whether `text`'s first sentence, ended by a stop, a bang or a question
/// mark before a space or the end, or by its first line's end, is a
/// question; a stop inside a name, as in `core.nix#6000`, ends nothing.
fn asks(text: &str) -> bool {
    let line = text.lines().next().unwrap_or_default();
    let mut marks = line.char_indices().peekable();
    while let Some((_, mark)) = marks.next() {
        let ends = marks.peek().is_none_or(|(_, next)| next.is_whitespace());
        if ends && matches!(mark, '.' | '!' | '?') {
            return mark == '?';
        }
    }
    false
}

/// Who a finding counts against: an address seen on the mesh after "for"
/// in its opening, before a colon, as in "IKQ63G finding for A2VLJN and
/// WCJQSG:"; else the first address it went to beside the group but its
/// sender's; else none it names.
fn owner(finding: &Posted, known: &BTreeSet<String>) -> Option<String> {
    let opening = finding.text.lines().next().unwrap_or_default();
    let named = opening.split_once(':').and_then(|(head, _)| {
        let mut words = head.split_whitespace();
        words.find(|word| word.eq_ignore_ascii_case("for"))?;
        // The address ends where a word does: "OSPHT4's", "A2VLJN/WCJQSG".
        let word = words
            .next()?
            .split(|c: char| !c.is_ascii_alphanumeric())
            .next()?;
        Some(word.to_owned())
    });
    named
        .filter(|word| owns(word) && known.contains(word))
        .or_else(|| {
            finding
                .to
                .iter()
                .filter_map(|to| to.strip_prefix('@'))
                .find(|to| *to != finding.from && owns(to))
                .map(str::to_owned)
        })
}

/// Whether `word` may own a finding: an address, but never cadence's own,
/// which only takes answers, so a finding about cadence goes to the
/// orchestrator.
fn owns(word: &str) -> bool {
    is_address(word) && word != crate::FROM
}

/// Whether `word` is shaped as a mesh address: six to eight capitals and
/// digits, with a capital among them.
fn is_address(word: &str) -> bool {
    (6..=8).contains(&word.len())
        && word
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        && word.bytes().any(|b| b.is_ascii_uppercase())
}

/// `found` as lines of the misses' ledger, so their landing notes are
/// judged as a miss's check is: what each says, its owner, its landing
/// notes together as its check, and the earliest a fix they name could
/// have merged, or when it was written where none has, so each main is
/// read back from no further than that. A note naming a change that never
/// merges has its main walked that far each hour, at most `KEPT_FOR`, some
/// fifteen seconds: a walk starting later would miss a merge no earlier
/// hour walked for, as the first hours after this did, or any after the
/// hour stopped or a main went unread for days, and ask its owner to fix
/// what is fixed.
fn as_misses(found: &[Finding]) -> String {
    found
        .iter()
        .map(|finding| {
            let at = finding.landed_at.unwrap_or(finding.posted.written);
            let at = jiff::Timestamp::from_millisecond(at)
                .map(|at| at.to_string())
                .ok();
            serde_json::json!({
                "what": named_as(&finding.posted),
                "owner": finding.owner,
                "check": (!finding.landed.is_empty()).then(|| finding.landed.join("; ")),
                "at": at,
            })
            .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// How a finding is named on the card, on one line and in words of its
/// own: its id's short end, its sender and its opening words, with nothing
/// a message carries able to break the line or stand for its owner.
fn named_as(posted: &Posted) -> String {
    let short = short_of(&posted.id);
    let from = if is_address(&posted.from) {
        posted.from.as_str()
    } else {
        "?"
    };
    // A comma would let its words read as a mark the hour adds, such as
    // ", though cadence couldn't read", and keep it from being counted.
    let words: Vec<&str> = posted.text.split_whitespace().take(14).collect();
    let words = words
        .join(" ")
        .replace('"', "'")
        .replace('·', "-")
        .replace(',', ";");
    format!("{short} from {from}: {words}")
}

/// A message's `id` by its short end, as the mesh and the card show it.
fn short_of(id: &str) -> String {
    id.rsplit('-')
        .next()
        .unwrap_or_default()
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(8)
        .collect()
}

#[cfg(test)]
mod tests;
