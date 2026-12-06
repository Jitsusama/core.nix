//! How what changes hold rests: one file of the receptors' folder.
//!
//! That folder is one other things are kept in, and a cell with no
//! fence runs as the account that owns it, so the file is read and
//! written as the receptors' own records are ([`receptor::owned`]):
//! through a handle on the folder opened as itself, the file made new
//! under another name and moved over the old, and only a file of its
//! own read, without waiting on a writer. A link or a pipe planted at
//! either name is never written through, followed or waited on.

use std::collections::BTreeSet;
use std::fs;
use std::io::{self, Read as _, Write as _};
use std::os::fd::OwnedFd;
use std::path::Path;

use rustix::fs::{AtFlags, FileType, Mode, OFlags};
use rustix::io::Errno;
use serde_json::{Map, Value, json};

use super::source::{MOST_SAID, shown};
use super::{FILE, Held, Kept, LARGEST, MOST_UNITS};
use crate::receptor;
use crate::sense::{changes, sources};

/// The name the file is written under before it is moved over [`FILE`].
const STAGED: &str = "sensed.json.new";

/// The largest count taken up again: half the most a count read as a
/// number holds whole, which no node counting its records reaches, so
/// none counted on from it is past what a number holds. One past it is
/// no node's.
const MOST_COUNT: u64 = 1 << 52;

/// What `held` rests as: the count, each unit with what it holds,
/// whether it ended and when it was last said, the count each last
/// moved at, and whether lanes say into the tray. What rested of a
/// source the table has yet to judge rests on beside the rest, so a
/// node put to rest before it read its table loses none of it. The
/// counts units moved at rest by unit apart from what the units
/// hold, since a node built before them reads each unit's line as a
/// receptor's and would take none that held another word.
pub(super) fn resting(held: &Held) -> String {
    let all = || held.units.iter().chain(&held.unjudged);
    let moved: Map<String, Value> = all()
        .map(|(unit, kept)| (unit.to_string(), json!(kept.moved)))
        .collect();
    let units: Vec<Value> = all()
        .map(|(unit, kept)| {
            json!({
                "unit": unit.to_string(),
                "fields": shown(unit, &kept.fields),
                "ends": kept.ended,
                "said": kept.said,
            })
        })
        .collect();
    json!({"seq": held.seq, "units": units, "moved": moved, "lanes": held.lanes}).to_string()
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
/// then moved over it.
pub(super) fn written(file: &Path, resting: &[u8]) -> io::Result<()> {
    let Some(folder) = file.parent() else {
        return Err(io::Error::other("a tray rests in a folder"));
    };
    let opened = receptor::owned(folder)?;
    match rustix::fs::unlinkat(&opened, STAGED, AtFlags::empty()) {
        Err(Errno::NOENT) | Ok(()) => {}
        Err(error) => return Err(error.into()),
    }
    let mut writing = fs::File::from(rustix::fs::openat(
        &opened,
        STAGED,
        OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::from_raw_mode(0o600),
    )?);
    writing.write_all(resting)?;
    writing.sync_all()?;
    drop(writing);
    rustix::fs::renameat(&opened, STAGED, &opened, FILE)?;
    Ok(())
}

/// What stands at [`FILE`] in the folder of `file`, where it is a file
/// of its own of at most [`LARGEST`]; none where nothing is there.
fn read(file: &Path) -> Result<Option<Vec<u8>>, String> {
    let unread = |error: Errno| format!("can't be read: {}", io::Error::from(error));
    let Some(folder) = file.parent() else {
        return Ok(None);
    };
    let folder: OwnedFd = match rustix::fs::open(
        folder,
        OFlags::RDONLY | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        Mode::empty(),
    ) {
        Ok(folder) => folder,
        Err(Errno::NOENT) => return Ok(None),
        Err(error) => return Err(unread(error)),
    };
    let stat = match rustix::fs::statat(&folder, FILE, AtFlags::SYMLINK_NOFOLLOW) {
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
        FILE,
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
        .take(LARGEST + 1)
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
    let Some(resting) = read(file).map_err(|why| unread(&why))? else {
        return Ok(None);
    };
    let rested: Option<Value> = (resting.len() as u64 <= LARGEST)
        .then(|| serde_json::from_slice(&resting).ok())
        .flatten();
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
            said: at,
            moved: 0,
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
    Ok(Some(held))
}
