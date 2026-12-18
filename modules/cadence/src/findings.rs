//! The loop's ledger of findings, kept as `findings.jsonl` in cadence's
//! folder, a line each in the shape the loop's other readings keep theirs
//! in, so one reader reads them all: each finding a day names stays open,
//! with its owner and the date its answer is due, until its owner has said
//! what fixed it and its figure has been back for two days. A figure back
//! alone closes nothing, since a number gone quiet isn't a fix shown: of
//! 1,282 findings closed by 23 November, 1,088 closed that way.
//! Each owner is told once a day of what's new for it, in one message,
//! and a finding still open whose owner isn't on it goes back to its
//! subject's hub (hubs.rs), or to the orchestrator where no hub takes it,
//! once each time its owner leaves it, so nothing a day found is lost. A
//! must a
//! quest owes, filed with `cadence owe` (owe.rs), is kept here too, and
//! stays open until its owner says it's done. An owner says what fixed a
//! finding with a reply to the line that told it (replied.rs) or with
//! `cadence owe --done`, and one that was no finding is withdrawn
//! (withdrawn.rs).
//!
//! Long because over half of it is its cases, each a way the ledger is
//! read, kept, filed, closed, reopened or told, beside the rules they hold.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::day::{self, Day};
use crate::judge::Finding;
use crate::mesh::Message;
use crate::{DAY, holders, write_whole};

pub mod gone;
pub mod hubs;
pub mod one_off;
pub mod order;
pub mod replied;
pub mod seats;
pub mod shown;
pub mod standing;
pub mod withdrawn;

/// The ledger's file in cadence's folder. Named here alone, so each
/// reader takes its name from the module that keeps it.
pub const KEPT: &str = "findings.jsonl";

/// One finding as the ledger keeps it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// The finding's key: a measure's, or `crashes:biome`.
    pub key: String,
    /// The mesh address it was given to, or none when no owner matched.
    pub owner: Option<String>,
    /// The date it first appeared, and the last one it was found on. A
    /// drag reopened takes the day it reopened as its first, so "open
    /// since" reads from then and the queue's once-a-day ask holds, and
    /// `reopened` counts the times before; a finding of cadence's own
    /// keeps its first day through a reopening.
    pub first: String,
    pub last: String,
    /// When the last day it was found on ended, in seconds since the epoch.
    pub last_to: i64,
    /// When its answer is due: the run a day after it first appeared.
    pub due: i64,
    /// What the latest day said of it.
    pub words: String,
    /// Which of the loop's axes it's on, where it's read from, and the
    /// rule that says it's fixed.
    pub axis: String,
    pub evidence: String,
    pub fell_when: String,
    pub open: bool,
    /// The date its owner was told of it, so a run again that day tells
    /// nobody twice.
    pub told: Option<String>,
    /// Whether the orchestrator has been told its owner isn't on it.
    pub late: bool,
    /// What a must its owner filed is, such as `hole` for a known exposure
    /// not yet closed; none for a finding of cadence's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// How often a day found it again after it closed, so a fix that
    /// didn't hold counts against it rather than opening a second line.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub reopened: u32,
    /// The subject whose hub it was put to once it went late, so its
    /// holder keeps it over the owner lines until it closes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hub: Option<String>,
    /// Each it was given to once late, its owner then first, so it goes
    /// to each holder once and then to the orchestrator, never round them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub put_to: Vec<String>,
    /// The date a finding of cadence's own was first back two days
    /// running, or a line the hour holds to a fix shown first back in,
    /// waiting on its owner's word of what fixed it, so it goes late to
    /// nobody.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back: Option<String>,
    /// What its owner said fixed it, or why it's expected, with
    /// `cadence owe --done`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixed: Option<String>,
    /// The ids of the questions its owner was asked it in, the latest
    /// last, each kept for `ASKED_FOR`, so each question of the two days
    /// the mesh is read over is known as the hour's, and a reply to one
    /// read as its owner's word of the fix (`shown`). An ask told again
    /// as it grows keeps each whatever its age (`put::mark_asked`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub asked: Vec<String>,
    /// What the hour's line named as its owner's, each cell, file, miss
    /// or date by the name that stays while it's red, with when each was
    /// last asked, so none is asked again within a day of its own ask.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub names: BTreeMap<String, i64>,
    /// Whether the hour filed it as a red line, which nothing but its
    /// being past its target asks: those go late as one count, and which
    /// keep a late line of their own is listed once, at `owing::red`. Its
    /// kind on disk stays `drag`, so a cadence from before red lines
    /// closes, holds and reopens it as a drag rather than keeping it open.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub red: bool,
    /// When its owner closed a drag with `cadence owe --done`, in
    /// seconds, so one its measure counts over a week isn't filed again
    /// the next hour from the cases the fix came after.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closed: Option<i64>,
    /// When the hour last filed it open and asked no one, in seconds, as
    /// a stop of the open work's sweep past its day's asks is: no
    /// question holds it, so one that went to its owner that hour for
    /// another line isn't marked as its ask (`put::mark_asked`), and it
    /// is filed again each hour until it is asked, when this goes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unasked: Option<i64>,
    /// When the hour last moved an open line to the new owner its measure
    /// named, in seconds, so an owner read that flaps moves it, and asks
    /// again, at most once a day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved: Option<i64>,
    /// The outside time the orchestrator was last told this must had
    /// passed, so each time it's given is said once, whether or not it was
    /// said late before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub said_past: Option<i64>,
    /// What a line the hour holds to a fix shown has heard of its fix,
    /// and how the hour closed it.
    #[serde(default, skip_serializing_if = "shown::Shown::is_empty")]
    pub shown: shown::Shown,
    /// The most its measure read in an hour its owner was told of, for an
    /// ask the hour tells again once an hour reads worse; none for any
    /// other ask, and for one filed before the hour kept it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub most_told: Option<f64>,
    /// Why and when cadence's keeper withdrew it as no finding, with
    /// `cadence owe --withdraw`; none for any other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub withdrawn: Option<withdrawn::Withdrawn>,
}

impl Entry {
    /// Whether `from` may say what fixed it in a reply to `ask`, a
    /// message of cadence's that asked it: its owner, each it was put
    /// to, and each the ask went to.
    #[must_use]
    pub fn answered_by(&self, from: &str, ask: &Message) -> bool {
        self.owner.as_deref() == Some(from)
            || self.put_to.iter().any(|to| to == from)
            || ask.went_to().any(|to| to == from)
    }

    /// Whether it closed with nothing said to have fixed it: withdrawn
    /// as no finding, or filed for a run the day now leaves out. Found
    /// again, it is no fix that came back.
    #[must_use]
    pub fn closed_unfixed(&self) -> bool {
        self.withdrawn.is_some() || self.fixed.as_deref() == Some(one_off::LEFT)
    }
}

/// Whether a count is nought, so a line never reopened stays as it was.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if passes a reference"
)]
fn is_zero(count: &u32) -> bool {
    *count == 0
}

/// How long a line keeps the id of a question it was asked in, by the
/// moment the id is stamped with: the two days the mesh is read over, so
/// a line asked again for each new cell or file of its owner's keeps
/// every one of them. By count, the younger ones fell out within a day.
pub const ASKED_FOR: i64 = 2 * DAY;

/// How many ids a line keeps at most, one an hour over those two days,
/// so an id with no stamp can't grow it without end.
pub const ASKED_AT_MOST: usize = 48;

/// The ids of the questions the hour asked its lines in, from the ledger
/// as `text`, a line an entry; a line that isn't one names none. Only
/// cadence writes them, so they tell its hourly questions from its others
/// and from a peer's claiming to be its.
#[must_use]
pub fn asked_in(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|line| serde_json::from_str::<Entry>(line).ok())
        .flat_map(|e| e.asked)
        .collect()
}

/// The ledger kept at `path`, a line each, or none when no ledger is
/// there yet. A line that isn't an entry, torn by a write or kept in a
/// shape this cadence can't read, as one lacking a field it needs, is set
/// aside as it stood, appended to
/// `findings.unread.jsonl` beside the ledger, and said on stderr, before
/// the ledger is returned: each caller keeps the ledger whole after, so a
/// line only left out would be lost at that keep. A line that isn't text,
/// as one stray byte makes it, is set aside the same way, so it stops no
/// run, and a line already set aside, by a run that read and didn't
/// keep, isn't set aside again. A line with fields this cadence doesn't
/// know, written by a newer one, is read without them, and kept so.
///
/// # Errors
///
/// When the ledger is there but can't be read, so its caller stops rather
/// than reading it as empty and keeping that over every finding, or when
/// a line that isn't an entry can't be set aside, each naming the file.
pub fn read(path: &Path) -> io::Result<Vec<Entry>> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(naming(path, &err)),
    };
    let mut ledger = Vec::new();
    let mut unread = Vec::new();
    // A ledger kept empty is one blank line, which is nothing to set aside.
    for line in lines(&bytes).filter(|line| !line.trim_ascii().is_empty()) {
        if let Ok(entry) = serde_json::from_slice::<Entry>(line) {
            ledger.push(entry);
        } else {
            unread.push(line);
        }
    }
    if !unread.is_empty() {
        let aside = unread_at(path);
        set_aside(&aside, &unread).map_err(|err| naming(&aside, &err))?;
    }
    Ok(ledger)
}

/// The ledger's entries as it stands, read without its lock and setting
/// nothing aside, for a caller choosing what to do before it takes the
/// lock: a line that isn't an entry is left out, and a ledger not yet kept
/// holds none. Only a `read` under the lock may be kept, so what a peek
/// decides is applied to that read, by keys a peek can't make stale.
///
/// # Errors
///
/// Where the ledger is kept but can't be read, which each caller says in
/// its own words, since only it knows what goes undone.
pub fn peek(path: &Path) -> io::Result<Vec<Entry>> {
    match fs::read(path) {
        Ok(bytes) => Ok(lines(&bytes)
            .filter_map(|line| serde_json::from_slice(line).ok())
            .collect()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(err) => Err(naming(path, &err)),
    }
}

/// `err`, saying it was at `path`, so the journal names the file to fix.
fn naming(path: &Path, err: &io::Error) -> io::Error {
    io::Error::new(err.kind(), format!("{}: {err}", path.display()))
}

/// The lines of `bytes`, text or not.
fn lines(bytes: &[u8]) -> impl Iterator<Item = &[u8]> {
    bytes.split(|&byte| byte == b'\n')
}

/// Appends to `aside` each of `unread` not set aside there already, and
/// says on stderr how many it set aside.
fn set_aside(aside: &Path, unread: &[&[u8]]) -> io::Result<()> {
    // Unread, nothing is set aside there yet, so every line is new to it.
    let before = fs::read(aside).unwrap_or_default();
    let already: BTreeSet<&[u8]> = lines(&before).collect();
    let new: Vec<&[u8]> = unread
        .iter()
        .copied()
        .filter(|line| !already.contains(line))
        .collect();
    if new.is_empty() {
        return Ok(());
    }
    let mut text = new.join(&b'\n');
    text.push(b'\n');
    let mut file = fs::File::options().create(true).append(true).open(aside)?;
    io::Write::write_all(&mut file, &text)?;
    let lines = if new.len() == 1 { "line" } else { "lines" };
    eprintln!(
        "cadence: findings: {} {lines} unread, set aside in {}",
        new.len(),
        aside.display()
    );
    Ok(())
}

/// Where the lines of the ledger at `path` that aren't entries are set
/// aside: `findings.unread.jsonl` beside `findings.jsonl`.
fn unread_at(path: &Path) -> PathBuf {
    path.with_extension("unread.jsonl")
}

/// Holds the ledger at `path` for one writer until what it returns is
/// dropped: the day, the hour and `cadence owe` each read it, change it
/// and keep it whole, so one waits for another rather than losing its
/// change, as an owner's word of a fix would be.
///
/// # Errors
///
/// When the lock beside the ledger can't be opened or taken.
pub fn lock(path: &Path) -> io::Result<fs::File> {
    let held = fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("jsonl.lock"))?;
    held.lock()?;
    Ok(held)
}

/// Keeps `ledger` at `path` whole, so a reader never sees half of it.
pub fn keep(path: &Path, ledger: &[Entry]) -> io::Result<()> {
    let lines: Vec<String> = ledger
        .iter()
        .map(serde_json::to_string)
        .collect::<Result<_, _>>()?;
    write_whole(path, &(lines.join("\n") + "\n"))
}

/// The rule every finding of cadence's closes by.
const FELL_WHEN: &str =
    "its owner's word of the fix, with `cadence owe --done`, and two days' reads not finding it";

/// The owner of `key`: the address of the longest prefix of it in
/// `owners`, so `crashes:chrome` can have its own owner beside `crashes`.
/// A longest line naming no address is no owner line for the key, and
/// still keeps it out of a shorter one, as the hour reads such a line:
/// dropped before it got here, it handed its keys to the wider line it
/// was written to keep them from.
#[must_use]
pub fn owner_of(key: &str, owners: &BTreeMap<String, String>) -> Option<String> {
    line_for(key, owners)
        .filter(|address| !address.trim().is_empty())
        .cloned()
}

/// What the longest line of `owners` for `key` names, an address or
/// nothing, and none where no line is for it.
fn line_for<'a>(key: &str, owners: &'a BTreeMap<String, String>) -> Option<&'a String> {
    owners
        .iter()
        .filter(|(prefix, _)| key.starts_with(prefix.as_str()))
        .max_by_key(|(prefix, _)| prefix.len())
        .map(|(_, address)| address)
}

/// Whether any line of `owners` is for `key`, name an address or not.
pub(crate) fn has_a_line(key: &str, owners: &BTreeMap<String, String>) -> bool {
    line_for(key, owners).is_some()
}

/// Whether the lines of `owners` keep `key` from every owner: the line
/// that speaks for it, its own longest or, where none is for it, the
/// one for the unit it is of, names no address, as [`lined`] reads
/// them. A key no line speaks for is kept from none. Asked of the key's
/// own lines alone, a blank `unit:` line left a unit's open finding with
/// the wider `unstamped:` line's owner, while one newly opened had none.
fn kept_out(key: &str, owners: &BTreeMap<String, String>) -> bool {
    let spoken = has_a_line(key, owners)
        || unit_of(key).is_some_and(|unit| holders::spoken_for(unit, owners));
    spoken && lined(key, owners).is_none()
}

/// Whether `entry` is with the session its unit's name carries, as
/// [`holder`] gives a unit no line names an owner for.
fn held_by_name(entry: &Entry) -> bool {
    let carried = |had: &String| {
        let unit = unit_of(&entry.key)?;
        holders::address(unit, &BTreeSet::from([had.clone()]))
    };
    entry
        .owner
        .as_ref()
        .is_some_and(|had| carried(had).is_some())
}

/// Who holds `key`: its owner line, or, for a unit that failed or
/// restarted with no ready line, whoever holds the unit as the unit
/// watch asks (holders.rs), so one unit has one holder wherever it's
/// found.
pub(crate) fn holder(
    key: &str,
    owners: &BTreeMap<String, String>,
    known: &BTreeSet<String>,
) -> Option<String> {
    lined(key, owners).or_else(|| unit_of(key).and_then(|unit| holders::address(unit, known)))
}

/// The unit a finding filed as `key` is of, where it's of one that failed
/// or restarted with no ready line.
fn unit_of(key: &str) -> Option<&str> {
    key.strip_prefix("failed:")
        .or_else(|| key.strip_prefix("unstamped:"))
}

/// Whose `key` is by Joel's own word: the owner one of his owner lines
/// names for it, or for the unit it's of, as [`holder`] reads them, and
/// none where only the unit's name carries a session. His order ranks a
/// finding under an owner by this alone, never by who the ledger has it
/// with, so no session moves a rank by what it files, names or holds.
/// A line for the key that names no address speaks for it all the same:
/// the lines for its unit are not then asked.
#[must_use]
pub fn lined(key: &str, owners: &BTreeMap<String, String>) -> Option<String> {
    if has_a_line(key, owners) {
        return owner_of(key, owners);
    }
    unit_of(key).and_then(|unit| holders::lined(unit, owners))
}

/// Brings `ledger` up to `day`, whose worse findings are `worse`: one
/// found again is kept open with the day's words, a new one is opened
/// with its owner and due a day on, and an open one not found for two
/// days closes if its owner said what fixed it since it was last found,
/// and otherwise is marked back and told again, once, to ask for that
/// word; one found again forgets a fix said before. One withdrawn stays
/// closed while each day goes on finding it, and opens again, uncounted,
/// once a day finds it after a day that didn't (withdrawn.rs). `known`
/// are the sessions the mesh knows, whose addresses a unit's name may
/// carry.
pub fn update(
    ledger: &mut Vec<Entry>,
    day: &Day,
    worse: &[Finding],
    owners: &BTreeMap<String, String>,
    known: &BTreeSet<String>,
) {
    for finding in worse {
        // A fix of cadence's own that comes back reopens its line, counted,
        // so the loop reads how many fixes didn't hold. A must under the
        // key, open or closed, is its session's and takes nothing of the
        // day's: read as the key's newest line, an open one took each
        // sighting's words and the day's own line went back unsaid and
        // unranked (#8213's second round, F47).
        let newest = ledger
            .iter_mut()
            .rev()
            .find(|e| e.key == finding.key && e.kind.is_none());
        if let Some(entry) = newest {
            if withdrawn::holds(entry, day.to) {
                entry.last.clone_from(&day.date);
                entry.last_to = day.to;
                entry.words.clone_from(&finding.words);
                continue;
            }
            if !entry.open {
                entry.open = true;
                // Only a fix that didn't hold is counted: one withdrawn,
                // or closed for a run the day left out, claimed none.
                entry.reopened += u32::from(!entry.closed_unfixed());
                entry.due = day.to + DAY;
                entry.told = None;
                entry.late = false;
                entry.hub = None;
                entry.put_to.clear();
            }
            // A fix said for a figure found worse again didn't hold, so
            // its owner is asked again, and only a word the figure then
            // bears out closes it.
            if entry.fixed.take().is_some() {
                entry.told = None;
            }
            entry.withdrawn = None;
            entry.back = None;
            entry.last.clone_from(&day.date);
            entry.last_to = day.to;
            entry.words.clone_from(&finding.words);
        } else {
            let (axis, evidence) = day::about(&finding.key).unwrap_or_default();
            ledger.push(Entry {
                key: finding.key.clone(),
                axis: axis.to_owned(),
                evidence: evidence.to_owned(),
                fell_when: FELL_WHEN.to_owned(),
                owner: holder(&finding.key, owners, known),
                first: day.date.clone(),
                last: day.date.clone(),
                last_to: day.to,
                due: day.to + DAY,
                words: finding.words.clone(),
                open: true,
                told: None,
                late: false,
                kind: None,
                reopened: 0,
                hub: None,
                put_to: Vec::new(),
                back: None,
                fixed: None,
                asked: Vec::new(),
                names: BTreeMap::new(),
                red: false,
                closed: None,
                unasked: None,
                moved: None,
                said_past: None,
                shown: shown::Shown::default(),
                most_told: None,
                withdrawn: None,
            });
        }
    }
    // The owners are Joel's config as it reads today, so an owner named
    // after a finding opened takes it, with a day of its own to answer,
    // rather than the watcher keeping it for as long as it stays open. A
    // must keeps the quest that filed it, and one put to a hub its holder.
    // One with no holder keeps whom it had, since a line taken away, or
    // a unit's session ended, names nobody to take it; but a line that
    // now keeps it from every owner takes it from the one it had, or
    // the wider line's owner went on being asked of what the line was
    // written to keep from it, for as long as the finding stayed open.
    // Such a line takes nothing from the session a unit's name carries,
    // which holds the unit under it: where that session holds it no
    // longer it has left the mesh, or the mesh read empty once, and the
    // finding keeps whom it had as one under no line does.
    for entry in ledger
        .iter_mut()
        .filter(|e| e.open && e.kind.is_none() && e.hub.is_none())
    {
        let owner = holder(&entry.key, owners, known);
        let barred = kept_out(&entry.key, owners) && !held_by_name(entry);
        if owner == entry.owner || (owner.is_none() && !barred) {
            continue;
        }
        // A new owner has a day of its own to answer. One that goes to
        // nobody keeps its dates, so one already late isn't given a
        // fresh day before it is put to a hub's holder.
        if owner.is_some() {
            entry.due = day.to + DAY;
            entry.late = false;
        }
        entry.owner = owner;
        entry.told = None;
    }
    // Two runs a day apart without it, with a little slack for a timer
    // that fired late; a run again the same evening closes nothing. A
    // must its owner filed no day's read finds, so only its owner closes it.
    for entry in ledger.iter_mut().filter(|e| e.open && e.kind.is_none()) {
        if day.to - entry.last_to < 2 * DAY - DAY / 2 {
            continue;
        }
        if entry.fixed.is_some() {
            entry.open = false;
        } else if entry.back.is_none() {
            entry.back = Some(day.date.clone());
            entry.told = None;
        }
    }
}

/// Says the open finding of cadence's own filed as `key` was fixed by
/// `says`, the change or why it's expected: it closes at once if its
/// figure is back, and otherwise once it has been back two days. None when
/// no such finding is open; whether it closed otherwise.
pub fn fixed(ledger: &mut [Entry], key: &str, says: &str) -> Option<bool> {
    let entry = ledger
        .iter_mut()
        .rev()
        .find(|e| e.open && e.kind.is_none() && e.key == key)?;
    entry.fixed = Some(says.to_owned());
    entry.open = entry.back.is_none();
    Some(!entry.open)
}

/// What each owner is told today: one message for each, of its open
/// findings it hasn't been told of, each marked told, so one a typed run
/// opened is told with the next run that tells. A finding
/// with no owner goes to `watcher`, when one is given. Its last sentence
/// says the reply that closes one before the command, since an owner on
/// another machine can send the one and can't run the other
/// (replied.rs).
pub fn tell(ledger: &mut [Entry], date: &str, watcher: Option<&str>) -> Vec<(String, String)> {
    let answer = watcher.map_or_else(|| "Please say".to_owned(), |w| format!("Please tell {w}"));
    let mut by_owner: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for entry in ledger.iter_mut().filter(|e| e.open && e.told.is_none()) {
        let Some(to) = entry.owner.clone().or_else(|| watcher.map(str::to_owned)) else {
            continue;
        };
        entry.told = Some(date.to_owned());
        let back = match &entry.back {
            Some(back) => format!(", its figure back since {back} but no fix said"),
            None => String::new(),
        };
        let words = match &entry.hub {
            Some(subject) => format!(
                "{}: {}, open since {} and its owner not on it{back}, put to you as a holder \
                 of {subject}",
                entry.key, entry.words, entry.first
            ),
            // One last found by an earlier day's read, told only now, says
            // that day's, so its owner doesn't look for it in today's.
            None if entry.last != date => format!(
                "{}: {}, found by the {} read{back}",
                entry.key, entry.words, entry.last
            ),
            None => format!("{}: {}{back}", entry.key, entry.words),
        };
        by_owner.entry(to).or_default().push(words);
    }
    by_owner
        .into_iter()
        .map(|(to, words)| {
            let found = words
                .iter()
                .map(|w| format!("- {w}."))
                .collect::<Vec<_>>()
                .join("\n");
            let text = format!(
                "cadence day, {date}: the day's read found {} for you, against the days \
                 before.\n{found}\n{answer} the cause and the fix, or that it's expected and \
                 why, taking it in his order of importance, never by a date. Each stays with \
                 its owner while their session takes turns; half a day with none, or no owner, \
                 hands it to its subject's hub. Each closes only once you've said what fixed \
                 it and its figure is back two days: answer this line on the mesh, re set to \
                 its id, with the change or why it's expected, naming each key before its \
                 answer where this line holds more than one; or run `cadence owe --done <its \
                 key> <the change, or why it's expected>` on the machine that found it.",
                if words.len() == 1 {
                    "one thing".to_owned()
                } else {
                    format!("{} things", words.len())
                }
            );
            (to, text)
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The lines late findings give with no hub standing, as every late
    /// finding was told before hubs, no owner answering.
    pub(crate) fn late(ledger: &mut [Entry], now: i64) -> Vec<String> {
        let (_, lines) = hubs::put_late(ledger, &[], |_| true, |_| true, |_| false, now);
        lines.into_iter().map(|l| l.text).collect()
    }

    pub(crate) fn found(key: &str) -> Finding {
        Finding {
            key: key.to_owned(),
            bar: None,
            before: None,
            now: 1.0,
            words: format!("{key} got worse"),
        }
    }

    /// A day that ended at `to`, for the ledger's tests and owe's.
    pub(crate) fn day(date: &str, to: i64) -> Day {
        Day {
            date: date.to_owned(),
            to,
            ..Day::default()
        }
    }

    /// The ledger brought up to `day`, the mesh knowing the sessions
    /// holders.rs's tests do.
    fn update(
        ledger: &mut Vec<Entry>,
        day: &Day,
        worse: &[Finding],
        owners: &BTreeMap<String, String>,
    ) {
        super::update(ledger, day, worse, owners, &holders::tests::known());
    }

    fn owners() -> BTreeMap<String, String> {
        [("crashes", "A"), ("crashes:chrome", "B"), ("switch", "C")]
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .into()
    }

    /// Where a test keeps its ledger, in a folder of its own.
    fn ledger_in(folder: &tempfile::TempDir) -> PathBuf {
        folder.path().join("findings.jsonl")
    }

    #[test]
    fn a_ledger_that_isnt_text_is_set_aside_before_its_keep() {
        let folder = tempfile::tempdir().expect("a scratch folder");
        let path = ledger_in(&folder);
        fs::write(&path, [0xff, 0xfe]).expect("a ledger that isn't text");
        let read_back = read(&path).expect("a ledger that isn't text reads");
        keep(&path, &read_back).expect("the ledger kept");
        assert_eq!(
            fs::read(unread_at(&path)).expect("what it held set aside"),
            vec![0xff, 0xfe, b'\n'],
            "a ledger that isn't text wasn't set aside, so the keep after its read wrote \
             over all it held"
        );
    }

    #[test]
    fn a_missing_or_empty_ledger_reads_as_none_set_aside() {
        let folder = tempfile::tempdir().expect("a scratch folder");
        let path = ledger_in(&folder);
        assert!(
            read(&path).expect("a missing ledger reads").is_empty(),
            "a ledger not yet kept held findings"
        );
        keep(&path, &[]).expect("an empty ledger kept");
        assert!(
            read(&path).expect("an empty ledger reads").is_empty(),
            "a ledger kept empty held findings"
        );
        assert!(
            !unread_at(&path).exists(),
            "a missing or empty ledger set a line aside as unread"
        );
    }

    #[test]
    fn a_peek_reads_the_entries_and_sets_nothing_aside() {
        let folder = tempfile::tempdir().expect("a scratch folder");
        let path = ledger_in(&folder);
        assert!(
            peek(&path).is_ok_and(|entries| entries.is_empty()),
            "a ledger not yet kept held findings, or failed its peek"
        );
        fs::create_dir(&path).expect("a ledger that can't be read");
        let named = path.display().to_string();
        assert!(
            peek(&path).is_err_and(|err| err.to_string().starts_with(&named)),
            "a ledger kept but unread was peeked as holding none, or its error didn't name it"
        );
        fs::remove_dir(&path).expect("the unread ledger taken away");
        let mut ledger = Vec::new();
        update(
            &mut ledger,
            &day("d1", DAY),
            &[found("crashes:tex")],
            &owners(),
        );
        let line = serde_json::to_string(&ledger[0]).expect("an entry as a line");
        fs::write(&path, format!("{line}\n{{\"key\":\n")).expect("a torn ledger");
        assert_eq!(
            peek(&path).ok(),
            Some(ledger),
            "a peek didn't read the entry beside a torn line"
        );
        assert!(
            !unread_at(&path).exists(),
            "a peek, taken without the lock, set a line aside"
        );
    }

    #[test]
    fn a_torn_line_is_set_aside_once_and_its_neighbours_kept() {
        let folder = tempfile::tempdir().expect("a scratch folder");
        let path = ledger_in(&folder);
        let mut ledger = Vec::new();
        let worse = [found("crashes:tex"), found("oom.machine")];
        update(&mut ledger, &day("d1", DAY), &worse, &owners());
        let [first, second] = [&ledger[0], &ledger[1]]
            .map(|entry| serde_json::to_string(entry).expect("an entry as a line"));
        let torn = r#"{"key":"#;
        fs::write(&path, format!("{first}\n{torn}\n{second}\n")).expect("a torn ledger");
        let read_back = read(&path).expect("a ledger with a torn line reads");
        assert_eq!(
            read_back, ledger,
            "the entries either side of a torn line weren't both read"
        );
        let aside = unread_at(&path);
        assert_eq!(
            fs::read_to_string(&aside).expect("the torn line set aside"),
            format!("{torn}\n"),
            "the torn line wasn't set aside as it stood"
        );
        keep(&path, &read_back).expect("the ledger kept");
        assert_eq!(
            read(&path).expect("the kept ledger reads"),
            ledger,
            "the keep after a torn line lost an entry"
        );
        assert_eq!(
            fs::read_to_string(&aside).expect("the torn line still set aside"),
            format!("{torn}\n"),
            "a read after the keep set more aside, or the torn line was lost"
        );
    }

    #[test]
    fn a_line_that_isn_t_text_is_set_aside_and_the_ledger_still_read() {
        let folder = tempfile::tempdir().expect("a scratch folder");
        let path = ledger_in(&folder);
        let mut ledger = Vec::new();
        let worse = [found("crashes:tex"), found("oom.machine")];
        update(&mut ledger, &day("d1", DAY), &worse, &owners());
        let [first, second] = [&ledger[0], &ledger[1]]
            .map(|entry| serde_json::to_string(entry).expect("an entry as a line"));
        let stray: &[u8] = b"{\"key\":\"\xff\"}";
        let mut bytes = format!("{first}\n").into_bytes();
        bytes.extend_from_slice(stray);
        bytes.extend_from_slice(format!("\n{second}\n").as_bytes());
        fs::write(&path, &bytes).expect("a ledger with a stray byte");
        assert_eq!(
            read(&path).expect("a ledger with a stray byte reads"),
            ledger,
            "a byte that isn't text stopped the read or lost its neighbours"
        );
        let mut aside = stray.to_vec();
        aside.push(b'\n');
        assert_eq!(
            fs::read(unread_at(&path)).expect("the stray line set aside"),
            aside,
            "the line that isn't text wasn't set aside as it stood"
        );
    }

    #[test]
    fn a_line_read_again_before_a_keep_is_set_aside_once() {
        let folder = tempfile::tempdir().expect("a scratch folder");
        let path = ledger_in(&folder);
        let torn = r#"{"key":"#;
        fs::write(&path, format!("{torn}\n")).expect("a torn ledger");
        read(&path).expect("the first read");
        read(&path).expect("a second read, no keep between");
        assert_eq!(
            fs::read_to_string(unread_at(&path)).expect("the torn line set aside"),
            format!("{torn}\n"),
            "a run that read and didn't keep set the same line aside again"
        );
    }

    #[test]
    fn the_longest_prefix_owns_a_finding() {
        let owners = owners();
        assert_eq!(
            [
                owner_of("crashes:chrome", &owners),
                owner_of("crashes:tex", &owners),
                owner_of("oom.machine", &owners),
            ],
            [Some("B".to_owned()), Some("A".to_owned()), None],
            "a finding went to the wrong owner"
        );
    }

    /// A line naming no address under a wider one keeps its keys from
    /// the wider line's owner, and names none itself.
    #[test]
    fn a_line_naming_no_address_keeps_its_keys_out_of_a_wider_line() {
        let mut owners = owners();
        owners.insert("crashes:tex".to_owned(), " ".to_owned());
        assert_eq!(
            [
                owner_of("crashes:tex:core", &owners),
                owner_of("crashes:chrome", &owners),
                owner_of("crashes:other", &owners),
            ],
            [None, Some("B".to_owned()), Some("A".to_owned())],
            "a blank line's keys went to the wider line's owner, or to nobody as an \
             owner, or it took a key that isn't its own"
        );
    }

    #[test]
    fn a_unit_named_for_a_session_is_held_by_it_when_no_line_names_it() {
        let mut ledger = Vec::new();
        let mut named = owners();
        named.insert(
            "failed:world-cadence-mt-2af2dh".to_owned(),
            "80ECO2".to_owned(),
        );
        named.insert("unit:google.service".to_owned(), "RTOIMQ".to_owned());
        update(
            &mut ledger,
            &day("d1", DAY),
            &[
                found("failed:garbage-bound-mon-2af2dh.service"),
                found("unstamped:s99ia2-relink-watch.service"),
                found("failed:world-cadence-mt-2af2dh.service"),
                found("failed:camera.service"),
                found("crashes:2af2dh"),
                found("unstamped:google.service"),
            ],
            &named,
        );
        let held: Vec<(&str, Option<&str>)> = ledger
            .iter()
            .map(|e| (e.key.as_str(), e.owner.as_deref()))
            .collect();
        assert_eq!(
            held,
            [
                ("failed:garbage-bound-mon-2af2dh.service", Some("2AF2DH")),
                ("unstamped:s99ia2-relink-watch.service", Some("S99IA2")),
                ("failed:world-cadence-mt-2af2dh.service", Some("80ECO2")),
                ("failed:camera.service", None),
                ("crashes:2af2dh", Some("A")),
                ("unstamped:google.service", Some("RTOIMQ")),
            ],
            "a unit's address didn't hold it, or came before an owner line"
        );
        let his: Vec<Option<String>> = ledger.iter().map(|e| lined(&e.key, &named)).collect();
        let line = |address: &str| Some(address.to_owned());
        assert_eq!(
            his,
            [None, None, line("80ECO2"), None, line("A"), line("RTOIMQ")],
            "a unit's name alone was read as Joel's word of whose it is, or a line of his \
             for it or its unit wasn't"
        );
    }

    /// A session's must under a key the day finds, filed after the day
    /// found it or before, leaves the day's line its own.
    #[test]
    fn a_must_under_a_key_the_day_finds_takes_nothing_of_the_days_line() {
        let key = "crashes:tex";
        let must = |ledger: &mut Vec<Entry>| {
            ledger.push(Entry {
                kind: Some("must".to_owned()),
                owner: Some("Q".to_owned()),
                words: "mine now".to_owned(),
                ..ledger[0].clone()
            });
        };
        let mut after = Vec::new();
        update(&mut after, &day("d1", DAY), &[found(key)], &owners());
        must(&mut after);
        update(&mut after, &day("d2", 2 * DAY), &[found(key)], &owners());
        let mut before = after.clone();
        before.remove(0);
        update(&mut before, &day("d3", 3 * DAY), &[found(key)], &owners());
        let lines = |ledger: &[Entry]| -> Vec<(bool, String, String)> {
            ledger
                .iter()
                .map(|e| (e.kind.is_some(), e.words.clone(), e.last.clone()))
                .collect()
        };
        let worse = "crashes:tex got worse".to_owned();
        let mine = (true, "mine now".to_owned(), "d1".to_owned());
        assert_eq!(
            (lines(&after), lines(&before)),
            (
                vec![(false, worse.clone(), "d2".to_owned()), mine.clone()],
                vec![mine, (false, worse, "d3".to_owned())],
            ),
            "a must under the day's key took a sighting's words, or kept the day from \
             opening or finding again a line of its own"
        );
    }

    #[test]
    fn a_unit_found_before_its_session_was_known_is_held_once_it_is() {
        let mut ledger = Vec::new();
        let unit = "failed:garbage-bound-mon-2af2dh.service";
        super::update(
            &mut ledger,
            &day("d1", DAY),
            &[found(unit)],
            &owners(),
            &BTreeSet::new(),
        );
        assert_eq!(
            ledger[0].owner, None,
            "no session known, so nobody holds it"
        );
        update(&mut ledger, &day("d2", 2 * DAY), &[found(unit)], &owners());
        assert_eq!(
            (ledger[0].owner.as_deref(), ledger[0].due),
            (Some("2AF2DH"), 3 * DAY),
            "an open finding didn't go to the session its unit names, with a day of its own"
        );
    }

    #[test]
    fn a_finding_found_again_stays_one_and_waits_two_days_after_its_last() {
        let mut ledger = Vec::new();
        update(
            &mut ledger,
            &day("d1", DAY),
            &[found("crashes:tex")],
            &owners(),
        );
        update(
            &mut ledger,
            &day("d2", 2 * DAY),
            &[found("crashes:tex")],
            &owners(),
        );
        assert_eq!(
            ledger.len(),
            1,
            "a finding found again was opened twice: {ledger:?}"
        );
        assert_eq!(
            (ledger[0].first.as_str(), ledger[0].last.as_str()),
            ("d1", "d2"),
            "a finding found again didn't keep its first day and take the last"
        );
        update(&mut ledger, &day("d3", 3 * DAY), &[], &owners());
        assert!(
            ledger[0].open,
            "a finding closed after one day back: {ledger:?}"
        );
        update(&mut ledger, &day("d3", 3 * DAY + 3600), &[], &owners());
        assert!(
            ledger[0].open,
            "a run again the same evening closed it: {ledger:?}"
        );
        update(&mut ledger, &day("d4", 4 * DAY), &[], &owners());
        assert_eq!(
            (ledger[0].open, ledger[0].back.as_deref()),
            (true, Some("d4")),
            "a finding two days back closed with no fix said: {ledger:?}"
        );
        assert_eq!(
            fixed(&mut ledger, "crashes:tex", "core #6000"),
            Some(true),
            "its owner's fix didn't close a finding already back"
        );
        assert!(!ledger[0].open, "it stayed open: {ledger:?}");
    }

    #[test]
    fn a_figure_back_alone_asks_its_owner_again_for_the_fix() {
        let mut ledger = Vec::new();
        let worse = [found("crashes:tex")];
        update(&mut ledger, &day("d1", DAY), &worse, &owners());
        tell(&mut ledger, "d1", None);
        let mut asked = Vec::new();
        for at in 2..9 {
            let date = format!("d{at}");
            update(&mut ledger, &day(&date, at * DAY), &[], &owners());
            let told = tell(&mut ledger, &date, None);
            asked.extend(told.into_iter().map(|(_, text)| text));
        }
        assert_eq!(
            (ledger[0].open, ledger[0].back.as_deref()),
            (true, Some("d3")),
            "a week of its figure back closed it, or moved when it was back: {ledger:?}"
        );
        assert!(
            asked.len() == 1
                && asked[0].contains("its figure back since d3 but no fix said")
                && asked[0].contains("cadence owe --done <its key>"),
            "its owner wasn't asked again, once in the week, how to close it: {asked:?}"
        );
        assert!(
            late(&mut ledger, 9 * DAY).is_empty() && !ledger[0].late,
            "a finding back, waiting only on its owner's word, went on as late"
        );
        update(&mut ledger, &day("d9", 9 * DAY), &worse, &owners());
        update(&mut ledger, &day("d11", 11 * DAY), &[], &owners());
        assert_eq!(
            ledger[0].back.as_deref(),
            Some("d11"),
            "found again, it kept the day it was first back"
        );
    }

    #[test]
    fn a_fix_said_before_its_figure_is_back_waits_for_it() {
        let mut ledger = Vec::new();
        let worse = [found("crashes:tex")];
        update(&mut ledger, &day("d1", DAY), &worse, &owners());
        tell(&mut ledger, "d1", None);
        fixed(&mut ledger, "crashes:tex", "core #5999");
        update(&mut ledger, &day("d2", 2 * DAY), &worse, &owners());
        let told = tell(&mut ledger, "d2", None).len();
        assert_eq!(
            (ledger[0].fixed.as_deref(), told),
            (None, 1),
            "a fix found worse again was kept, or its owner wasn't asked again"
        );
        assert_eq!(
            fixed(&mut ledger, "crashes:tex", "core #6000"),
            Some(false),
            "a fix said closed a finding whose figure isn't back"
        );
        update(&mut ledger, &day("d3", 3 * DAY), &[], &owners());
        assert!(ledger[0].open, "one day back closed it: {ledger:?}");
        update(&mut ledger, &day("d4", 4 * DAY), &[], &owners());
        assert_eq!(
            (ledger[0].open, ledger[0].fixed.as_deref()),
            (false, Some("core #6000")),
            "two days back after its fix was said didn't close it: {ledger:?}"
        );
        assert_eq!(
            fixed(&mut ledger, "crashes:tex", "core #6001"),
            None,
            "a closed finding took a fix"
        );
    }

    #[test]
    fn a_fix_that_comes_back_reopens_its_line_and_counts_it() {
        let mut ledger = Vec::new();
        update(
            &mut ledger,
            &day("d1", DAY),
            &[found("crashes:tex")],
            &owners(),
        );
        tell(&mut ledger, "d1", None);
        fixed(&mut ledger, "crashes:tex", "core #6000");
        update(&mut ledger, &day("d3", 3 * DAY), &[], &owners());
        assert!(!ledger[0].open, "the finding didn't close: {ledger:?}");
        update(
            &mut ledger,
            &day("d5", 5 * DAY),
            &[found("crashes:tex")],
            &owners(),
        );
        assert_eq!(
            ledger.len(),
            1,
            "a fix that came back opened a second line: {ledger:?}"
        );
        let entry = &ledger[0];
        assert_eq!(
            (
                entry.open,
                entry.reopened,
                entry.first.as_str(),
                entry.last.as_str()
            ),
            (true, 1, "d1", "d5"),
            "a fix that came back wasn't reopened and counted: {entry:?}"
        );
        assert_eq!(
            (
                entry.due,
                entry.told.as_deref(),
                entry.late,
                entry.fixed.as_deref()
            ),
            (6 * DAY, None, false, None),
            "a reopened finding wasn't due a day on, told afresh and unfixed: {entry:?}"
        );
    }

    #[test]
    fn a_closed_must_is_never_reopened_by_a_day() {
        let mut ledger = Vec::new();
        update(
            &mut ledger,
            &day("d1", DAY),
            &[found("hole:ssh")],
            &owners(),
        );
        ledger[0].kind = Some("hole".to_owned());
        ledger[0].open = false;
        update(
            &mut ledger,
            &day("d2", 2 * DAY),
            &[found("hole:ssh")],
            &owners(),
        );
        assert!(
            !ledger[0].open && ledger[0].reopened == 0,
            "a day reopened a must only its owner closes: {ledger:?}"
        );
    }

    #[test]
    fn each_owner_is_told_once_in_one_message() {
        let mut ledger = Vec::new();
        let worse = [
            found("crashes:tex"),
            found("crashes:biome"),
            found("oom.machine"),
        ];
        update(&mut ledger, &day("d1", DAY), &worse, &owners());
        let told = tell(&mut ledger, "d1", Some("W"));
        let to: Vec<&str> = told.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(
            to,
            vec!["A", "W"],
            "an owner wasn't told once, or no owner's wasn't the watcher's"
        );
        assert!(
            told[0].1.contains("2 things")
                && told[0]
                    .1
                    .contains("- crashes:biome: crashes:biome got worse."),
            "an owner's message didn't hold both its findings: {}",
            told[0].1
        );
        // His order says what's taken first, never a date (4 December).
        assert!(
            told.iter()
                .all(|(_, text)| text.contains("in his order of importance")
                    && !text.contains("tomorrow")
                    && !text.contains("18:00")),
            "an owner was asked for its answer by a date: {told:?}"
        );
        assert!(
            tell(&mut ledger, "d1", Some("W")).is_empty(),
            "a run again the same day told an owner twice"
        );
    }

    #[test]
    fn a_finding_told_after_its_day_says_which_day_found_it() {
        let mut ledger = Vec::new();
        update(
            &mut ledger,
            &day("d1", DAY),
            &[found("crashes:tex")],
            &owners(),
        );
        let today = tell(&mut ledger, "d1", None);
        assert!(
            !today[0].1.contains("found by the"),
            "a finding told the day it was found named a day: {}",
            today[0].1
        );
        let mut ledger = Vec::new();
        update(
            &mut ledger,
            &day("d1", DAY),
            &[found("crashes:tex")],
            &owners(),
        );
        update(&mut ledger, &day("d2", 2 * DAY), &[], &owners());
        let later = tell(&mut ledger, "d2", None);
        assert!(
            later[0]
                .1
                .contains("- crashes:tex: crashes:tex got worse, found by the d1 read."),
            "a finding first told a day on read as that day's: {}",
            later[0].1
        );
    }

    #[test]
    fn an_owner_named_after_a_finding_opened_takes_it_and_is_told_afresh() {
        let mut ledger = Vec::new();
        update(
            &mut ledger,
            &day("d1", DAY),
            &[found("oom.machine")],
            &owners(),
        );
        tell(&mut ledger, "d1", Some("W"));
        late(&mut ledger, 2 * DAY + 1);
        let mut named = owners();
        named.insert("oom.".to_owned(), "D".to_owned());
        // Not found that day, so only the new owner line can move it.
        update(&mut ledger, &day("d2", 2 * DAY + 3600), &[], &named);
        let entry = &ledger[0];
        assert_eq!(
            (
                entry.owner.as_deref(),
                entry.told.as_deref(),
                entry.late,
                entry.due
            ),
            (Some("D"), None, false, 3 * DAY + 3600),
            "a finding kept the owner it opened with, or its new owner got no day: {entry:?}"
        );
        let told = tell(&mut ledger, "d2", Some("W"));
        assert_eq!(
            told.iter().map(|(to, _)| to.as_str()).collect::<Vec<_>>(),
            vec!["D"],
            "the new owner wasn't told of what it now owns"
        );
        update(&mut ledger, &day("d2", 2 * DAY + 7200), &[], &named);
        assert_eq!(
            ledger[0].told.as_deref(),
            Some("d2"),
            "an owner that didn't change was told again"
        );
    }

    #[test]
    fn a_line_that_names_no_address_takes_an_open_finding_from_the_wider_owner() {
        let mut ledger = Vec::new();
        let worse = [found("crashes:tex:core"), found("switch:slow")];
        update(&mut ledger, &day("d1", DAY), &worse, &owners());
        tell(&mut ledger, "d1", Some("W"));
        let mut blanked = owners();
        blanked.insert("crashes:tex".to_owned(), " ".to_owned());
        // A line taken away names nobody to take its finding, which
        // stays with whom it had.
        blanked.remove("switch");
        update(&mut ledger, &day("d2", 2 * DAY), &[], &blanked);
        let had: Vec<_> = ledger
            .iter()
            .map(|entry| (entry.owner.as_deref(), entry.told.as_deref()))
            .collect();
        assert_eq!(
            had,
            [(None, None), (Some("C"), Some("d1"))],
            "a finding open under a line that now names no address stayed with the \
             wider line's owner, or one whose line was taken away lost its owner"
        );
    }

    /// A unit's finding no line is for is held by the line for its unit,
    /// so a blank line for the unit keeps an open one from every owner as
    /// it keeps one newly opened.
    #[test]
    fn a_blank_line_for_its_unit_takes_an_open_finding_from_the_wider_owner() {
        let mut ledger = Vec::new();
        let mut lines = owners();
        lines.insert("unstamped:google.service".to_owned(), "OTHER1".to_owned());
        let worse = [found("failed:google.service")];
        update(&mut ledger, &day("d1", DAY), &worse, &lines);
        lines.insert("unit:google.service".to_owned(), String::new());
        let opened = ledger[0].owner.clone();
        update(&mut ledger, &day("d2", 2 * DAY), &[], &lines);
        assert_eq!(
            (opened.as_deref(), ledger[0].owner.as_deref()),
            (Some("OTHER1"), None),
            "a unit's finding wasn't opened with its unit's line's owner, or stayed with \
             it once a blank line for the unit kept it from every owner"
        );
    }

    /// A blank line for a unit leaves it with the session its name
    /// carries, so a mesh that reads empty once takes nothing from that
    /// session: taken and handed back, it was asked twice more.
    #[test]
    fn a_unit_held_by_its_names_session_keeps_it_when_the_mesh_reads_empty_once() {
        let mut ledger = Vec::new();
        let unit = [found("failed:garbage-bound-mon-2af2dh.service")];
        let mut lines = owners();
        lines.insert("failed:garbage-".to_owned(), String::new());
        update(&mut ledger, &day("d1", DAY), &unit, &lines);
        tell(&mut ledger, "d1", Some("W"));
        let none = BTreeSet::new();
        super::update(&mut ledger, &day("d2", 2 * DAY), &unit, &lines, &none);
        let entry = &ledger[0];
        assert_eq!(
            (entry.owner.as_deref(), entry.told.as_deref(), entry.due),
            (Some("2AF2DH"), Some("d1"), 2 * DAY),
            "a unit under a blank line wasn't held by the session its name carries, or \
             lost it, its day or its telling to a mesh that read empty once"
        );
    }

    #[test]
    fn a_must_keeps_the_owner_that_filed_it() {
        let mut ledger = Vec::new();
        update(
            &mut ledger,
            &day("d1", DAY),
            &[found("crashes:tex")],
            &owners(),
        );
        ledger[0].kind = Some("hole".to_owned());
        ledger[0].owner = Some("Q".to_owned());
        update(&mut ledger, &day("d2", 2 * DAY), &[], &owners());
        assert_eq!(
            ledger[0].owner.as_deref(),
            Some("Q"),
            "a must was given to the prefix's owner rather than the hypha that owes it"
        );
    }

    #[test]
    fn a_finding_its_owner_isnt_on_past_its_window_is_said_once() {
        let mut ledger = Vec::new();
        update(
            &mut ledger,
            &day("d1", DAY),
            &[found("switch.minutes.longest")],
            &owners(),
        );
        assert!(
            late(&mut ledger, 2 * DAY).is_empty(),
            "a finding within its window to answer was said"
        );
        let lines = late(&mut ledger, 2 * DAY + 1);
        assert_eq!(
            lines,
            vec!["Not on it: switch.minutes.longest got worse, open since d1, with C"],
            "a finding its owner isn't on wasn't said with its owner"
        );
        assert!(
            late(&mut ledger, 3 * DAY).is_empty(),
            "a late finding was said twice"
        );
    }
}
