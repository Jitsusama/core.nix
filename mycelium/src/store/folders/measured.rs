//! A machine's record written, and what moves of it each time the
//! machine is measured kept apart from it by a store that writes
//! what moved in its claims together ([`super::together`]).
//!
//! A link says its machine again each minute, and nearly all of what
//! it says stands from one minute to the next: what the machine is,
//! declares and links. Such a store writes the record whole only
//! where something moved that hadn't when it was last written whole,
//! and says what moved then alone, since that whole. Any other store
//! writes the record whole at each saying.
//!
//! No key is named here as one that moves. The record is written with
//! the keys that moved since the whole before it last, and what is
//! said of it since holds those keys' text anew, to be read in the
//! place of the record's own from where they begin. The record itself
//! says every key, as it always did: a build that knows nothing of
//! this reads it by itself, as it was when it was last written whole.
//!
//! A key that moved once is said again at each keep after, moved or
//! not. Once the file of what moved is past its bound the record is
//! written whole with only the keys that moved in its last [`RESTS`]
//! keeps written last ([`Folders::rest_measured`]), so what is said
//! of it from there says those alone.
//!
//! What a store last wrote whole is kept in memory, by machine. A
//! store that wrote none, as one just opened, writes the record whole,
//! and so does one that finds another file at the record's name than
//! the one it wrote.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::{Map, Value};

use super::together::{Since, named};
use super::{Folders, SAID, rows, safe, write_staged, write_whole};
use crate::facts::Machine;

/// How many keeps running a key written last says what the keep
/// before said before it rests: a machine is kept each minute, so
/// one that hasn't moved in five. A key that rests and is written
/// into the record costs a whole when it next moves.
const RESTS: u32 = 5;

/// What a store last wrote whole of one machine's record.
#[derive(Debug)]
struct Whole {
    /// What its file said of its writing as it was staged, which a
    /// rename leaves: another file at its name says otherwise.
    written: rows::Written,
    /// The name its bytes go by ([`named`]).
    named: String,
    /// How many of its bytes come before the keys that moved.
    keeps: usize,
    /// What it says, key by key.
    said: Map<String, Value>,
    /// The keys written last in it, which had moved since the whole
    /// before it: what is said of it since says these anew.
    moves: BTreeSet<String>,
    /// What the last keep had it say, whole or since.
    now: Map<String, Value>,
    /// For each of `moves` that has, how many keeps running it has
    /// said what the keep before said.
    rested: BTreeMap<String, u32>,
}

impl Whole {
    /// Notes `said` as what a keep now has the record say, and of
    /// each key written last whether that is what the keep before
    /// had it say.
    fn kept(&mut self, said: &Map<String, Value>) {
        for key in &self.moves {
            if self.now.get(key) == said.get(key) {
                let rested = self.rested.entry(key.clone()).or_default();
                *rested = rested.saturating_add(1);
            } else {
                self.rested.remove(key);
            }
        }
        self.now.clone_from(said);
    }

    /// The keys written last that moved in the last [`RESTS`] keeps.
    fn lately(&self) -> BTreeSet<String> {
        let rests = |key: &&String| self.rested.get(*key).is_some_and(|rested| *rested >= RESTS);
        self.moves
            .iter()
            .filter(|key| !rests(key))
            .cloned()
            .collect()
    }
}

/// What a store and its clones last wrote whole of each machine's
/// record, by the name its file goes by.
#[derive(Debug, Default)]
pub(super) struct Wholes(Mutex<HashMap<String, Whole>>);

/// The keys under which `was` and `is` say otherwise, one that
/// either lacks among them.
fn moved(was: &Map<String, Value>, is: &Map<String, Value>) -> BTreeSet<String> {
    (was.keys().chain(is.keys()))
        .filter(|key| was.get(*key) != is.get(*key))
        .cloned()
        .collect()
}

/// The text of what `said` says under the keys `moves` names, where
/// `those`, and under every other key where not, as an object.
fn text(said: &Map<String, Value>, moves: &BTreeSet<String>, those: bool) -> io::Result<String> {
    let part: Map<String, Value> = (said.iter())
        .filter(|(key, _)| moves.contains(*key) == those)
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    serde_json::to_string(&part).map_err(io::Error::other)
}

/// The text a record of what `said` says opens with: every key but
/// `moves`, short of the brace that would close it.
fn opening(said: &Map<String, Value>, moves: &BTreeSet<String>) -> io::Result<String> {
    let mut opening = text(said, moves, false)?;
    opening.pop();
    Ok(opening)
}

/// The text that closes such a record: what `said` says under `moves`
/// and the closing brace, after a comma where `after` says a key
/// stands before them and `said` says any of `moves`.
fn closing(said: &Map<String, Value>, moves: &BTreeSet<String>, after: bool) -> io::Result<String> {
    let last = text(said, moves, true)?;
    // An object that says nothing is its two braces.
    let comma = if after && last.len() > 2 { "," } else { "" };
    Ok(format!("{comma}{}", last.get(1..).unwrap_or_default()))
}

/// What `machine`'s record says, key by key.
fn said_by(machine: &Machine) -> io::Result<Map<String, Value>> {
    let said = serde_json::to_value(machine).map_err(io::Error::other)?;
    let Value::Object(mut said) = said else {
        return Err(io::Error::other("a machine's record is no object"));
    };
    // Whether it is a worker is never read back from the record, which
    // a session may write, so the record doesn't say it; one an older
    // node wrote saying it still reads, its word passed over.
    said.remove("worker");
    Ok(said)
}

impl Folders {
    /// What this store and its clones last wrote whole, by machine.
    fn wholes(&self) -> MutexGuard<'_, HashMap<String, Whole>> {
        // Each change is whole: one record's whole put or taken.
        let Wholes(wholes) = &*self.measured;
        wholes.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps `machine`'s record, as [`crate::store::Store::put_machine`]
    /// asks: whole, or, by a store that writes what moved together,
    /// only what moved of it since the whole that stands.
    pub(super) fn put_measured(&self, machine: &Machine) -> io::Result<()> {
        let name = safe(&machine.name)?;
        // The mark moves first, so a watch the record's write wakes reads
        // the machine as its link now says it, and a record that can't be
        // written still leaves the mark, which is read with no record,
        // as its link said it.
        let marked = self.mark(&machine.name, machine.worker);
        let written = said_by(machine).and_then(|said| self.keep_said(name, said));
        // The mark's move is told once the write is done, not as it moves:
        // a watch woken between the two would read the new mark beside the
        // old record, or beside none for a machine new here. Told though
        // the write failed, since the mark moved all the same. What was
        // only said since the whole wakes no watch of this store's, so
        // it is told here too.
        if marked || matches!(written, Ok(true)) {
            self.tell_machine(&machine.name);
        }
        self.write_due();
        written.map(|_| ())
    }

    /// Writes what the record kept under `name` now says, `said`, and
    /// answers whether it was only said since the whole that stands
    /// and moved what was: so where this store writes what moved
    /// together, wrote that whole, and nothing moved but what had
    /// before it. Else the whole is written.
    fn keep_said(&self, name: &str, said: Map<String, Value>) -> io::Result<bool> {
        let file = format!("{name}{SAID}");
        if !self.under_claim(name) {
            return write_whole(&self.claims, &file, &Value::Object(said)).map(|()| false);
        }
        // Held from the look at the disk to the write, so two keeps of
        // one machine by this store and its clones write one after the
        // other, each over what the one before it left.
        let mut wholes = self.wholes();
        // A record that can't be asked of its writing is taken as
        // another's: the whole written over it says why, where it can't.
        let found = rows::written_at(&self.claims.join(&file)).ok();
        let stands = (wholes.remove(name)).filter(|whole| Some(whole.written) == found);
        let Some(mut whole) = stands else {
            let whole = self.write_said(name, said, BTreeSet::new(), BTreeMap::new())?;
            wholes.insert(name.to_owned(), whole);
            return Ok(false);
        };
        whole.kept(&said);
        let mut moves = moved(&whole.said, &said);
        if moves.is_subset(&whole.moves) {
            let is = closing(&said, &whole.moves, whole.keeps > 1)?;
            let (follows, keeps) = (whole.named.clone(), Some(whole.keeps));
            wholes.insert(name.to_owned(), whole);
            return Ok(self.together.say(&file, Since { follows, keeps, is }));
        }
        // A key that moved before is taken to move again, so one
        // that reads now as that whole said it costs no whole when
        // it next moves.
        moves.extend(whole.moves);
        let whole = self.write_said(name, said, moves, whole.rested)?;
        wholes.insert(name.to_owned(), whole);
        Ok(false)
    }

    /// Writes the record kept under `name` whole as saying `said`,
    /// the keys `moves` last, and says nothing of it since: answers
    /// what was written, with `rested` as how long each of those
    /// keys has rested.
    fn write_said(
        &self,
        name: &str,
        said: Map<String, Value>,
        moves: BTreeSet<String>,
        mut rested: BTreeMap<String, u32>,
    ) -> io::Result<Whole> {
        let file = format!("{name}{SAID}");
        let mut text = opening(&said, &moves)?;
        let keeps = text.len();
        text.push_str(&closing(&said, &moves, keeps > 1)?);
        let written = write_staged(&self.claims, &file, text.as_bytes(), rows::written_at)?;
        self.together.unsay(&file);
        rested.retain(|key, _| moves.contains(key));
        Ok(Whole {
            written,
            named: named(text.as_bytes()),
            keeps,
            now: said.clone(),
            said,
            moves,
            rested,
        })
    }

    /// Writes the record kept under `name` whole as the last keep
    /// had it say, with only the keys that moved in its last
    /// [`RESTS`] keeps written last, and says nothing of it since:
    /// where this store holds that machine's claim, the whole it
    /// wrote still stands and a key written last in it has rested.
    /// Else the record and what is said of it stay as they are.
    pub(super) fn rest_measured(&self, name: &str) -> io::Result<()> {
        if !self.under_claim(name) {
            return Ok(());
        }
        let mut wholes = self.wholes();
        let Some(whole) = wholes.get(name) else {
            return Ok(());
        };
        let found = rows::written_at(&self.claims.join(format!("{name}{SAID}"))).ok();
        let lately = whole.lately();
        if lately.len() == whole.moves.len() || Some(whole.written) != found {
            return Ok(());
        }
        let whole = self.write_said(name, whole.now.clone(), lately, whole.rested.clone())?;
        wholes.insert(name.to_owned(), whole);
        Ok(())
    }

    /// Takes `machine`'s record away, as
    /// [`crate::store::Store::remove_machine`] asks, and with it what
    /// is said of it since it was written whole.
    pub(super) fn remove_measured(&self, machine: &str) -> io::Result<bool> {
        // A name no record is kept by is no machine's, as
        // `machine_said` answers it.
        let Ok(name) = safe(machine) else {
            return Ok(false);
        };
        let file = format!("{name}{SAID}");
        let record = self.claims.join(&file);
        let mut wholes = self.wholes();
        wholes.remove(name);
        match fs::remove_file(&record) {
            // Told by the watch of the claims folder, which sees the
            // file go and so tells it only once it is gone; the marks
            // in memory stand, and nothing of them moved to tell.
            Ok(()) => {
                self.together.unsay(&file);
                Ok(true)
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(io::Error::new(
                error.kind(),
                format!("{}: {error}", record.display()),
            )),
        }
    }
}
