//! How a move landed, as the machine it landed on says it of a carry
//! whose arrival's file comes to the reading machine by no road.
//!
//! A session carried between two machines another made, of a quest
//! one of them began, leaves the file of its arrival on the machine
//! it landed on. That machine tells the one that made it of each
//! carry sworn to it, a line a carry: the machine a session left,
//! the one it went to, its quest, the session and when the carry
//! was ordered. So it says how each landed beside its line
//! ([`Said::with_words`]), under the key [`LANDED`]: when the
//! record of the arrival was written and whether it came whole, by
//! the one rule a file of an arrival is read by ([`by_record`]).
//! The machine that made it keeps each word apart from the line
//! ([`keep`]), a file a machine in [`TOLD`] of its node's state,
//! since a sworn line is let go on the machine that keeps it while
//! its move is printed, and what is told takes the place of what
//! was. The hour's moves read it there ([`Heard`]).
//!
//! A record can say whole and later short: one that says nothing
//! of a scratch reads as laid until the scratch is laid late. So a
//! short word takes the place of a whole one wherever a word is
//! kept, and a whole one never takes the place of a short one. The
//! machine that landed looks at a line's record again for as long
//! as the word it said last is whole or none, by the record's size,
//! time and number, and reads it only where those moved.
//!
//! A record names no carry, and a session that comes to a machine
//! again has its record written over the one before. So a line's
//! word is of the first record stamped since its carry was ordered,
//! and a record stamped at another time is another arrival's, which
//! changes nothing said of the line: a session carried there, back
//! and there again inside a minute lands each time by its own
//! record or by none.
//!
//! The word is the landing machine's claim of a file a fenced
//! session of that quest can write, outside the hash its line is
//! sworn by. It is read here alone: nothing gives, lets go,
//! settles, counts or stops a machine by it. It is taken only as
//! from the machine its file is named for, of the carry whose five
//! words its entry says, in plain names, and stamped inside that
//! carry; anything else is no word, and a carry no word is kept of
//! landed nobody knows how.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use serde_json::{Value, json};

use super::{ARRIVALS, CLOCKS_APART, Landed, NAME_MOST, plain};
use crate::carry::kept::MOST_TOLD;
use crate::carry::through;
use crate::share::ledger::is_quest;

/// The key a line says how its carry landed under.
const LANDED: &str = "landed";

/// The folder of a node's state that holds how the carries each
/// machine it made told it of landed, a file a machine.
pub const TOLD: &str = "landed-told";

/// What a line says of its carry, in the order a sworn line says
/// them.
const SAID: [&str; 5] = ["from", "to", "quest", "session", "at"];

/// The most bytes of a time as a line or a word says it.
const TIME_MOST: usize = 64;

/// The most carries a machine keeps the landing of from one machine
/// it made, the oldest ordered going first: as many as a machine
/// tells of its carries at once. Each name of an entry is at most
/// [`NAME_MOST`] bytes and each time [`TIME_MOST`], so a file is
/// under 128 kB.
pub const KEPT_OF_ONE: usize = MOST_TOLD;

/// How long after it was last written a machine's file is let go:
/// a told carry stands a day, and a day more once its link is gone,
/// so nothing prints a move that old.
pub const LET_GO_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_hours(7 * 24);

/// The most files one keeping takes away, the rest at a later one.
pub const SWEPT_AT_ONCE: usize = 64;

/// How many files this process has laid aside to put in place whole,
/// which names each.
static ASIDES: AtomicU64 = AtomicU64::new(0);

/// How the record of an arrival `said` says it landed: whole where
/// it says `whole`, and of a scratch it brought that it was laid
/// and nothing needed stayed; short where it says otherwise, or
/// that its scratch was laid only after; and not known where it
/// says it is arriving or says no `whole` that reads.
pub(super) fn by_record(said: &Value) -> Landed {
    if said["arriving"] == true || !said["whole"].is_boolean() {
        return Landed::Unknown;
    }
    let scratch = &said["scratch"];
    let laid = scratch.is_null()
        || (scratch["laid"] != false && scratch["stayedNeeded"].as_u64().unwrap_or(0) == 0);
    if said["whole"] == true && laid && said["scratchLate"].is_null() {
        Landed::Whole
    } else {
        Landed::Short
    }
}

/// The five words `line` says of its carry ([`SAID`]), where each
/// is one a carry's line may say: its machines and its session in
/// plain names, its quest by an id and a time that reads.
fn carry_of(line: &Value) -> Option<[&str; 5]> {
    let mut words = [""; 5];
    for (word, name) in words.iter_mut().zip(SAID) {
        *word = line.get(name)?.as_str()?;
    }
    let [from, to, quest, session, at] = words;
    let named = [from, to, session]
        .iter()
        .all(|name| plain(name, NAME_MOST));
    (named && is_quest(quest) && time(at).is_some()).then_some(words)
}

/// The time `said` says, where it is no longer than a time is.
fn time(said: &str) -> Option<jiff::Timestamp> {
    said.parse().ok().filter(|_| said.len() <= TIME_MOST)
}

/// The word `line` says of how its carry landed: when its record
/// was written and whether it came whole. None where it says no
/// word of that shape, or one stamped before its carry was ordered,
/// which is an earlier carry's: clocks that far apart cost the
/// carry its word, and never give it another's.
fn word_of(line: &Value) -> Option<(jiff::Timestamp, bool)> {
    let ordered = time(carry_of(line)?[4])?;
    let word = line.get(LANDED)?;
    let at = time(word.get("at")?.as_str()?)?;
    let whole = word.get("whole")?.as_bool()?;
    (at >= ordered).then_some((at, whole))
}

/// The word that `at` and `whole` are said as.
fn word(at: jiff::Timestamp, whole: bool) -> Value {
    json!({"at": at.to_string(), "whole": whole})
}

/// What tells one writing of a record from the next: its size, when
/// it was written and the number its folder keeps it under.
type Stamp = (u64, Option<SystemTime>, u64);

/// One line as the landing machine last looked at its record.
#[derive(Debug)]
struct Looked {
    /// The line, as it is kept.
    line: Value,
    /// The record's stamp when it was last read, where it was there.
    stamp: Option<Stamp>,
    /// The word last said of it.
    word: Option<Value>,
}

/// What a link remembers of the lines it told the machine that made
/// its own, so a record is read only where it moved and a line that
/// stands is said as it was.
#[derive(Debug, Default)]
pub struct Said {
    /// Each line last told, as it was looked at.
    looked: Vec<Looked>,
}

impl Said {
    /// `lines`, the sworn lines this machine keeps, each with how
    /// its carry landed where the record of its arrival in
    /// `scratch`, the quests' scratch folders, says: the word last
    /// said of a line whose record stands as it was read, or whose
    /// word was short; else what the record says now, a short word
    /// in place of a whole one and never a whole one in place of a
    /// short. A line no longer told is forgotten.
    pub fn with_words(&mut self, scratch: &Path, lines: Vec<Value>) -> Vec<Value> {
        let mut before = std::mem::take(&mut self.looked);
        let mut told = Vec::with_capacity(lines.len());
        for line in lines {
            let was = before.iter().position(|one| one.line == line);
            let now = looked(scratch, line, was.map(|at| before.swap_remove(at)));
            let mut said = now.line.clone();
            if let (Some(word), Some(said)) = (&now.word, said.as_object_mut()) {
                said.insert(LANDED.to_owned(), word.clone());
            }
            told.push(said);
            self.looked.push(now);
        }
        told
    }
}

/// `line` as it is looked at now, `was` being how it was last.
fn looked(scratch: &Path, line: Value, was: Option<Looked>) -> Looked {
    let short = |word: &Value| word["whole"] == false;
    if let Some(was) = was
        .as_ref()
        .filter(|was| was.word.as_ref().is_some_and(short))
    {
        return Looked {
            line,
            stamp: was.stamp,
            word: was.word.clone(),
        };
    }
    let record = record_of(scratch, &line);
    let stamp = record.as_deref().and_then(stamp);
    let (stood, word) = was.map_or((false, None), |was| (was.stamp == stamp, was.word));
    if stood || stamp.is_none() {
        return Looked { line, stamp, word };
    }
    // A record stamped at another time than the one the line's word
    // came from is a later arrival's, and says nothing of this carry.
    let of_it = |read: &Value| word.as_ref().is_none_or(|word| word["at"] == read["at"]);
    let read = record.as_deref().and_then(|record| read(record, &line));
    Looked {
        word: read.filter(of_it).or(word),
        line,
        stamp,
    }
}

/// Where the record of the arrival `line` names lies in `scratch`.
fn record_of(scratch: &Path, line: &Value) -> Option<PathBuf> {
    let [_, _, quest, session, _] = carry_of(line)?;
    let arrivals = scratch.join(quest).join(ARRIVALS);
    Some(arrivals.join(format!("{session}.json")))
}

/// The stamp of the file at `record`, itself and no link to one.
fn stamp(record: &Path) -> Option<Stamp> {
    let held = fs::symlink_metadata(record).ok()?;
    (held.is_file()).then(|| (held.len(), held.modified().ok(), held.ino()))
}

/// The word the file at `record` says of the carry `line` names.
fn read(record: &Path, line: &Value) -> Option<Value> {
    let said: Value = serde_json::from_str(&through::done_read(record).ok()?).ok()?;
    let at = time(said.get("at")?.as_str()?)?;
    let whole = match by_record(&said) {
        Landed::Whole => true,
        Landed::Short => false,
        Landed::Unknown => return None,
    };
    let mut said = line.clone();
    said.as_object_mut()?
        .insert(LANDED.to_owned(), word(at, whole));
    word_of(&said).map(|(at, whole)| word(at, whole))
}

/// `line` as an entry keeps it: its five words and its word, and
/// nothing else it says. None where it says no carry or no word.
fn entry(line: &Value) -> Option<Value> {
    let words = carry_of(line)?;
    let (at, whole) = word_of(line)?;
    let mut entry: serde_json::Map<String, Value> = (SAID.into_iter().zip(words))
        .map(|(name, word)| (name.to_owned(), json!(word)))
        .collect();
    entry.insert(LANDED.to_owned(), word(at, whole));
    Some(Value::Object(entry))
}

/// Whether `one` and `other`, each an entry, are of one carry.
fn same_carry(one: &Value, other: &Value) -> bool {
    SAID.iter().all(|name| one[*name] == other[*name])
}

/// The entries the file at `file` holds, each as an entry is kept;
/// none where it isn't there or holds no list.
fn entries(file: &Path) -> io::Result<Vec<Value>> {
    let held = match fs::read(file) {
        Ok(held) => held,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let held: Vec<Value> = serde_json::from_slice(&held).unwrap_or_default();
    Ok(held.iter().filter_map(entry).collect())
}

/// Keeps, in `state`, a node's own folder, how each carry of `lines`
/// landed, as `teller`, a machine this one made, said it beside the
/// sworn lines it told: a file of [`TOLD`] named for that machine,
/// an entry a carry that went to it. The first word heard of a
/// carry stands, but that a short one takes the place of a whole
/// one; a line that says no word takes none away. It reads the file
/// only where a line says a word, and writes it, whole and moved
/// into place, only where a word is new or turned short, answering
/// how many were. Past [`KEPT_OF_ONE`] the oldest ordered go. As it
/// writes it takes away the files of that folder last written more
/// than [`LET_GO_AFTER`] before `now`, [`SWEPT_AT_ONCE`] at the
/// most.
///
/// # Errors
///
/// When the file is there and can't be read, or can't be written.
pub fn keep(
    state: &Path,
    teller: &str,
    lines: &[Value],
    now: jiff::Timestamp,
) -> io::Result<usize> {
    let came_there = |line: &&Value| line["to"] == teller;
    let said: Vec<Value> = lines.iter().filter(came_there).filter_map(entry).collect();
    if said.is_empty() || !plain(teller, NAME_MOST) {
        return Ok(0);
    }
    let folder = state.join(TOLD);
    let file = folder.join(teller);
    let mut kept = entries(&file)?;
    let mut moved = 0;
    for one in said {
        match kept.iter_mut().find(|held| same_carry(held, &one)) {
            Some(held) if held[LANDED]["whole"] == true && one[LANDED]["whole"] == false => {
                *held = one;
                moved += 1;
            }
            Some(_) => {}
            None => {
                kept.push(one);
                moved += 1;
            }
        }
    }
    if moved == 0 {
        return Ok(0);
    }
    kept.sort_by_key(|held| held["at"].as_str().and_then(time));
    kept.drain(..kept.len().saturating_sub(KEPT_OF_ONE));
    fs::create_dir_all(&folder)?;
    let laid = folder.join(format!(
        ".{teller}.{}.{}",
        std::process::id(),
        ASIDES.fetch_add(1, Ordering::Relaxed)
    ));
    let placed =
        fs::write(&laid, Value::from(kept).to_string()).and_then(|()| fs::rename(&laid, &file));
    if let Err(error) = placed {
        let _ = fs::remove_file(&laid);
        return Err(error);
    }
    sweep(&folder, &file, now);
    Ok(moved)
}

/// Takes away the plain files of `folder` but `kept` that were last
/// written more than [`LET_GO_AFTER`] before `now`, at most
/// [`SWEPT_AT_ONCE`] of them, following no link. One that can't be
/// looked at or is gone as it is taken stays for a later sweep.
fn sweep(folder: &Path, kept: &Path, now: jiff::Timestamp) {
    let old = |entry: &fs::DirEntry| {
        let held = entry.metadata().ok().filter(fs::Metadata::is_file)?;
        let written = jiff::Timestamp::try_from(held.modified().ok()?).ok()?;
        (written.checked_add(LET_GO_AFTER).ok()? < now).then(|| entry.path())
    };
    let listed = fs::read_dir(folder).into_iter().flatten().flatten();
    let stale = listed.filter_map(|entry| old(&entry));
    for file in stale.filter(|file| file != kept).take(SWEPT_AT_ONCE) {
        let _ = fs::remove_file(file);
    }
}

/// How the carries the machines this one made told it of landed, as
/// its node keeps them, each machine's file read once and only as
/// it is asked of.
pub(super) struct Heard<'a> {
    /// The folder they are kept in, a file a machine.
    folder: &'a Path,
    /// The machine that reads, which no file here speaks for.
    here: &'a str,
    /// The entries of each machine's file read so far.
    read: BTreeMap<String, Vec<Value>>,
}

impl<'a> Heard<'a> {
    /// What `folder` keeps, read by the machine `here`.
    pub(super) fn kept_in(folder: &'a Path, here: &'a str) -> Self {
        Self {
            folder,
            here,
            read: BTreeMap::new(),
        }
    }

    /// How the carry of `words`, its five as a sworn line says them,
    /// landed, as the machine it went to said: by the entry of that
    /// machine's file whose five words are these, where its word is
    /// stamped no earlier than the carry was ordered nor more than
    /// two clocks' slack after `until`, when it ended, where that is
    /// said. Not known where there is none.
    pub(super) fn landed(&mut self, words: [&str; 5], until: Option<jiff::Timestamp>) -> Landed {
        let to = words[1];
        if to == self.here || !plain(to, NAME_MOST) {
            return Landed::Unknown;
        }
        let folder = self.folder;
        let entries = self.read.entry(to.to_owned()).or_insert_with(|| {
            let held = through::done_read(&folder.join(to)).unwrap_or_default();
            let held: Vec<Value> = serde_json::from_str(&held).unwrap_or_default();
            held.into_iter().take(KEPT_OF_ONE).collect()
        });
        let of_it = |entry: &&Value| {
            SAID.iter()
                .zip(words)
                .all(|(name, word)| entry[*name] == word)
        };
        let Some((at, whole)) = entries.iter().find(of_it).and_then(word_of) else {
            return Landed::Unknown;
        };
        let before =
            until.is_none_or(|until| until.checked_add(CLOCKS_APART).is_ok_and(|by| at <= by));
        match (before, whole) {
            (false, _) => Landed::Unknown,
            (true, true) => Landed::Whole,
            (true, false) => Landed::Short,
        }
    }
}
