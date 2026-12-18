//! How what changes hold rests: one file of the receptors' folder.
//!
//! That folder is one other things are kept in, and a cell with no
//! fence runs as the account that owns it, so the file is read and
//! written as the receptors' own records are ([`receptor::owned`]):
//! through a handle on the folder opened as itself, the file made new
//! under another name and moved over the old, and only a file of its
//! own read, without waiting on a writer. A link or a pipe planted at
//! either name is never written through, followed or waited on.
//!
//! What a unit holds is read back as a receptor's line, and what
//! rests of a record is believed only as its sense is said again
//! ([`Record::taken_again`]), so a file the node wrote gives no cell
//! a word the node didn't. One written by another hand of the node's
//! account can: a record planted under a cell's digest is shown at
//! the count, the time and the moved fields it says, within what the
//! unit it names holds, and keeps a start from telling that sense
//! afresh.

use std::collections::BTreeSet;
use std::fs;
use std::hash::{DefaultHasher, Hash as _, Hasher as _};
use std::io::{self, Read as _, Write as _};
use std::os::fd::OwnedFd;
use std::path::Path;

use rustix::fs::{AtFlags, FileType, Mode, OFlags};
use rustix::io::Errno;
use serde_json::{Map, Value, json};

use super::again::{Again, MOST_RECORDS, RECORD_TAKES, RECORDS_TAKE};
use super::record::Record;
use super::source::{MOST_SAID, shown};
use super::{Held, Kept, LARGEST, MOST_UNITS, moves};
use crate::receptor;
use crate::sense::{changes, sources};

/// What a file's name ends with as it is written, before it is moved
/// over the file: the tray's own is `sensed.json.new` then.
const STAGED: &str = ".new";

/// The largest count taken up again: half the most a count read as a
/// number holds whole, which no node counting its records reaches, so
/// none counted on from it is past what a number holds. One past it is
/// no node's.
const MOST_COUNT: u64 = 1 << 52;

/// What the file's other words may take past what was measured of
/// them, in bytes, as the records are given what is left of it.
const SPARE: usize = 1024;

/// The text of each record of `held` as it rests
/// ([`Record::resting`]), then of each that rested before this node
/// and has yet to be taken up, as it rested: up to [`MOST_RECORDS`]
/// of them and `room` bytes between them, one that takes more than
/// [`RECORD_TAKES`] or than is left being passed over, so it keeps
/// none after it from resting. One whose sense is of a unit the
/// node has yet to judge doesn't rest: it was told nothing of that
/// unit, which the node that starts next may judge, and its sense
/// newly taken then is told how the unit stands. Each that rested
/// before this node is told apart from the node's own by whether it
/// rested [`Rested::Before`].
fn records(held: &Held, mut room: usize) -> Vec<(Part, Rested)> {
    let judged = |record: &&Record| !held.unjudged.keys().any(|unit| record.senses(unit));
    let own = held
        .records
        .iter()
        .filter(|(_, record)| judged(record))
        .map(|((session, want), record)| {
            let resting = record.resting(session, want, held.seq);
            (record_part(&resting), Rested::Live)
        });
    let again = held.again.resting();
    let again = again.map(|record| (record_part(record), Rested::Before));
    own.chain(again)
        .filter(|(record, _)| {
            let takes = record.text.len() + 1;
            let fits = record.text.len() <= RECORD_TAKES && takes <= room;
            room -= if fits { takes } else { 0 };
            fits
        })
        .take(MOST_RECORDS)
        .collect()
}

/// Whether a record rests as one that rested before this node and has
/// yet to be taken up, or as one the node holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Rested {
    /// Rested before this node and has yet to be taken up.
    Before,
    /// Held by this node.
    Live,
}

/// A record as it rests, keyed by its session and want, and marked
/// without the count its node had reached (`as`): a node's own record
/// rests at the node's count, which moves at each move of any unit,
/// so a mark with it would have every record append at every move
/// ([`super::moves`]).
fn record_part(record: &Value) -> Part {
    let key = json!([record["session"], record["want"]]).to_string();
    let text = record.to_string();
    let mut alike = record.clone();
    if let Some(alike) = alike.as_object_mut() {
        alike.remove("as");
    }
    Part {
        alike: mark(&alike.to_string()),
        key,
        text,
    }
}

/// A mark of `text`, alike for alike text within one run.
fn mark(text: &str) -> u64 {
    let mut alike = DefaultHasher::new();
    text.hash(&mut alike);
    alike.finish()
}

/// What a tray rests as, in parts: each unit and record with the key
/// a later part replaces it by ([`super::moves`]).
pub(super) struct Rests {
    pub(super) seq: u64,
    pub(super) lanes: bool,
    pub(super) units: Vec<Part>,
    /// The count each unit last moved at, by unit.
    pub(super) moved: Map<String, Value>,
    pub(super) records: Vec<Part>,
    /// The key of each of `records` that rested before this node and
    /// has yet to be taken up: each other is the node's own, and rests
    /// at the count `seq`.
    pub(super) again: Vec<String>,
}

/// One unit or record as it rests: its key, its text, and a mark of
/// all of it but when a unit was last said and the count a record's
/// node had reached, so one only said the same again, or only rested
/// at a later count, is known from one that moved.
pub(super) struct Part {
    pub(super) key: String,
    pub(super) text: String,
    pub(super) alike: u64,
}

impl Rests {
    /// The whole file, marked `on` so moves appended beside it are
    /// known from those appended beside an older one.
    pub(super) fn whole(&self, on: &str) -> String {
        let joined = |parts: &[Part]| {
            let texts: Vec<&str> = parts.iter().map(|part| part.text.as_str()).collect();
            texts.join(",")
        };
        format!(
            "{{\"seq\":{},\"on\":{},\"lanes\":{},\"moved\":{},\"units\":[{}],\"records\":[{}]}}",
            self.seq,
            Value::from(on),
            self.lanes,
            Value::Object(self.moved.clone()),
            joined(&self.units),
            joined(&self.records),
        )
    }
}

/// What `held` rests as: the count, each unit with what it holds,
/// whether it ended and when it was last said, the count each last
/// moved at, what each record was told when ([`records`]), and
/// whether lanes say into the tray. The records take only what the
/// rest leaves of a file a node reads whole ([`LARGEST`]), and
/// [`RECORDS_TAKE`] at most. What rested of a
/// source the table has yet to judge rests on beside the rest, so a
/// node put to rest before it read its table loses none of it. The
/// counts units moved at rest by unit apart from what the units
/// hold, since a node built before them reads each unit's line as a
/// receptor's and would take none that held another word.
pub(super) fn rests(held: &Held) -> Rests {
    let all = || held.units.iter().chain(&held.unjudged);
    let moved: Map<String, Value> = all()
        .map(|(unit, kept)| (unit.to_string(), json!(kept.moved)))
        .collect();
    let units: Vec<Part> = all()
        .map(|(unit, kept)| {
            let (key, fields) = (unit.to_string(), shown(unit, &kept.fields));
            let alike =
                json!({"unit": key, "fields": fields, "ends": kept.ended, "moved": kept.moved});
            let text =
                json!({"unit": key, "fields": fields, "ends": kept.ended, "said": kept.said.last});
            Part {
                alike: mark(&alike.to_string()),
                text: text.to_string(),
                key,
            }
        })
        .collect();
    let measured = units.iter().map(|unit| unit.text.len() + 1).sum::<usize>()
        + Value::Object(moved.clone()).to_string().len();
    let largest = usize::try_from(LARGEST).unwrap_or(usize::MAX);
    let left = largest.saturating_sub(measured + SPARE);
    let (mut records, mut again) = (Vec::new(), Vec::new());
    for (record, rested) in self::records(held, left.min(RECORDS_TAKE)) {
        if rested == Rested::Before {
            again.push(record.key.clone());
        }
        records.push(record);
    }
    Rests {
        seq: held.seq,
        lanes: held.lanes,
        records,
        again,
        units,
        moved,
    }
}

/// Holds each unit of `held` as having moved at the count `counts`
/// says of it, where that is a count of its own: one the node has
/// reached, and that no unit before it took. Each other, as every
/// unit of a file a node built before these counts rested, takes the
/// node's next, so no two units moved at one count and none at a
/// count past the node's; what is held is then yet to rest.
fn counted(held: &mut Held, counts: Option<&Map<String, Value>>) {
    let Held {
        seq,
        units,
        unjudged,
        unrested,
        ..
    } = held;
    let (mut taken, mut uncounted) = (BTreeSet::new(), Vec::new());
    for (unit, kept) in units.iter_mut().chain(unjudged) {
        let rested = counts.and_then(|counts| counts.get(&unit.to_string())?.as_u64());
        match rested.filter(|count| (1..=*seq).contains(count) && taken.insert(*count)) {
            Some(count) => kept.moved = count,
            None => uncounted.push(kept),
        }
    }
    *unrested |= !uncounted.is_empty();
    for kept in uncounted {
        *seq += 1;
        kept.moved = *seq;
    }
}

/// Writes `resting` whole to `file`, for this account alone: beside it
/// first, made new there and never through what stands at that name,
/// then moved over it. The day's feedings are kept by it too
/// ([`super::tied`]), in a folder of their own.
pub(super) fn written(file: &Path, resting: &[u8]) -> io::Result<()> {
    written_as(file, resting, true)
}

/// Writes `resting` to `file` as [`written`] does, but handed to the
/// machine's own time to reach its disk: for a file whose loss, as a
/// machine falls over, costs less than waiting on the disk at each
/// writing does ([`super::shut`]).
pub(super) fn written_unsynced(file: &Path, resting: &[u8]) -> io::Result<()> {
    written_as(file, resting, false)
}

/// Writes `resting` whole to `file` beside it and moves it over, waited
/// on to its disk first where `synced` ([`written`]).
fn written_as(file: &Path, resting: &[u8], synced: bool) -> io::Result<()> {
    let (Some(folder), Some(name)) = (file.parent(), file.file_name()) else {
        return Err(io::Error::other("a tray rests in a folder"));
    };
    let mut staged = name.to_owned();
    staged.push(STAGED);
    let (name, staged) = (Path::new(name), Path::new(&staged));
    let opened = receptor::owned(folder)?;
    match rustix::fs::unlinkat(&opened, staged, AtFlags::empty()) {
        Err(Errno::NOENT) | Ok(()) => {}
        Err(error) => return Err(error.into()),
    }
    let mut writing = fs::File::from(rustix::fs::openat(
        &opened,
        staged,
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::from_raw_mode(0o600),
    )?);
    writing.write_all(resting)?;
    if synced {
        writing.sync_all()?;
    }
    drop(writing);
    rustix::fs::renameat(&opened, staged, &opened, name)?;
    Ok(())
}

/// What stands at `file`, where it is a file of its own, read to one
/// byte past `largest` at the most; none where nothing is there.
pub(super) fn read(file: &Path, largest: u64) -> Result<Option<Vec<u8>>, String> {
    let unread = |error: Errno| format!("can't be read: {}", io::Error::from(error));
    let (Some(folder), Some(name)) = (file.parent(), file.file_name()) else {
        return Ok(None);
    };
    let name = Path::new(name);
    let folder: OwnedFd = match rustix::fs::open(
        folder,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    ) {
        Ok(folder) => folder,
        Err(Errno::NOENT) => return Ok(None),
        Err(error) => return Err(unread(error)),
    };
    let stat = match rustix::fs::statat(&folder, name, AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat) => stat,
        Err(Errno::NOENT) => return Ok(None),
        Err(error) => return Err(unread(error)),
    };
    let own = "is no file of its own";
    if FileType::from_raw_mode(stat.st_mode) != FileType::RegularFile {
        return Err(own.to_owned());
    }
    // Asked again of what was opened, and opened without waiting, so
    // one swapped for a pipe meanwhile holds nothing.
    let opened = rustix::fs::openat(
        &folder,
        name,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
        Mode::empty(),
    )
    .map_err(unread)?;
    let opened = fs::File::from(opened);
    if !opened.metadata().is_ok_and(|opened| opened.is_file()) {
        return Err(own.to_owned());
    }
    let mut resting = Vec::new();
    opened
        .take(largest + 1)
        .read_to_end(&mut resting)
        .map_err(|error| format!("can't be read: {error}"))?;
    Ok(Some(resting))
}

/// What rested in `file`: the count, each change read as a
/// receptor's line is, so one that is none of its source's is left
/// out, and each unit of another source by its shape
/// ([`sources::rested`]), held apart for the table to judge, each as
/// having moved at the count the file says of it or the next
/// ([`counted`]); none where no file is there.
///
/// # Errors
///
/// When the file can't be read, is no file of its own, is larger than
/// [`LARGEST`], isn't the object a tray rests as, or counts past
/// [`MOST_COUNT`]. Why names the file and nothing in it.
pub(super) fn rested(file: &Path) -> Result<Option<Held>, String> {
    let unread = |why: &str| {
        format!(
            "what cells were told isn't taken up again: {} {why}",
            file.display()
        )
    };
    let Some(resting) = read(file, LARGEST).map_err(|why| unread(&why))? else {
        return Ok(None);
    };
    let mut rested: Option<Value> = (resting.len() as u64 <= LARGEST)
        .then(|| serde_json::from_slice(&resting).ok())
        .flatten();
    // What moved since it was written whole is appended beside it; a
    // file there that can't be read leaves the whole file's word.
    if let (Some(rested), Ok(Some(appended))) = (rested.as_mut(), read(&moves::at(file), LARGEST)) {
        moves::replayed(rested, &appended);
    }
    let (Some(seq), Some(units)) = (
        rested
            .as_ref()
            .and_then(|rested| rested.get("seq")?.as_u64()),
        rested
            .as_ref()
            .and_then(|rested| rested.get("units")?.as_array()),
    ) else {
        return Err(unread("isn't what a node rests there"));
    };
    if seq > MOST_COUNT {
        return Err(unread("counts past what a node reaches"));
    }
    // Each is a receptor's line, with when it was said and whether it
    // ended beside it: a change may have ended by a line that said no
    // state, so that isn't judged again by the state it holds. One
    // with no such time is taken as said long ago, and goes at the
    // next gathering. A unit of another source is read by its shape
    // alone, the table that says it not yet read, and held apart
    // until that table judges it ([`Tray::opened`](super::Tray::opened));
    // it never ends, whatever the file says of it.
    let line = |rested: &Value| {
        let mut line = rested.as_object()?.clone();
        let at = line.remove("said").and_then(|at| at.as_i64()).unwrap_or(0);
        let ended = line.remove("ends").and_then(|ends| ends.as_bool());
        let (said, ended) = if let Some(said) = sources::rested(&line) {
            (said, false)
        } else {
            let said = changes::said(&Value::Object(line)).ok()?;
            let ended = ended.unwrap_or(said.ends);
            (said, ended)
        };
        let kept = Kept {
            fields: said.fields,
            ended,
            said: super::unsensed::Said::once(at),
            moved: 0,
            lanes_alone: false,
            here: None,
            // Nothing read it while no node ran ([`super::unsensed`]),
            // so it is told to no sense until a line says it again,
            // and bears what that line gives it ([`super::fenced`]).
            told_to: None,
            unsensed: true,
            said_anew: 0,
        };
        Some((said.unit, kept))
    };
    // Whether lanes said into the tray rests beside them, and is read
    // as set only where it says so: nothing here ever unsets it.
    let lanes = rested
        .as_ref()
        .and_then(|rested| rested.get("lanes")?.as_bool());
    let mut held = Held {
        seq,
        lanes: lanes == Some(true),
        ..Held::default()
    };
    // Each kind is taken up to the most of it a tray holds.
    for (unit, kept) in units.iter().take(MOST_UNITS + MOST_SAID).filter_map(line) {
        let (into, most) = if unit.source() == changes::SOURCE {
            (&mut held.units, MOST_UNITS)
        } else {
            (&mut held.unjudged, MOST_SAID)
        };
        if into.len() < most {
            into.insert(unit, kept);
        }
    }
    let counts = rested
        .as_ref()
        .and_then(|rested| rested.get("moved")?.as_object());
    counted(&mut held, counts);
    // What each record was told when rests by its session and want,
    // and is believed in nothing until its sense is said again: then
    // only where it is that cell's and that sense's, and of counts
    // this node has reached.
    let records = rested
        .as_ref()
        .and_then(|rested| rested.get("records")?.as_array());
    held.again = Again::of(records.map_or(&[], Vec::as_slice));
    Ok(Some(held))
}
