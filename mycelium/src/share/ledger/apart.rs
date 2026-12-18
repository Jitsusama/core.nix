//! The two parts of a ledger that may stand in a file beside it: the
//! journey a merge is taken against and each deletion forgotten. On
//! 12 December they were 33.6 of the 54.4 MB one machine's 247
//! ledgers held, and they seldom change, so a build to come is to
//! write them apart, only as they change. This build writes none and
//! reads a ledger so written, so it may run beside one that does.
//!
//! A ledger written apart names the file its two parts stand in by
//! its key `apart`, 1 or 2, for `<QUEST>.apart1` or `<QUEST>.apart2`,
//! and they are wholly what that file holds. A ledger that names none
//! is whole, and no file beside it is opened.
//!
//! What a build that writes them apart is held to by this reader. It
//! holds the quest's lock from before it writes the file until the
//! ledger is written: a stop or an end between the two would take
//! its file away. It writes the file the ledger that stands does not
//! name, whole, and has it on the disk before the ledger names it: a
//! file cut short by the machine's stop fails every read of its
//! ledger. Where neither part changed it writes the ledger naming the
//! same file, and over a whole ledger it always writes a file. A
//! stop's mark it writes whole, naming no file ([`of_mark`]). Stopped
//! between the two writes, the ledger that stands and the file it
//! names are as they were, and the file a standing ledger names is
//! never written under it.
//!
//! So what is kept as read under a ledger's stamp is true of the file
//! it named too, but where a stamp tells two written files as one
//! ([`Stamp`]): a file system that gives a freed inode back inside one
//! tick of its clock, to a file of the length read. That is as true
//! of a whole ledger, most of whose writes leave its length as it
//! was; a ledger that names a file again two writes on is of the same
//! text where only a part changed, so there the length tells nothing.
//!
//! This build writes a ledger whole, naming no file, and takes none
//! away as it does: a file no ledger names is opened by nothing. Both
//! files go once the ledger is gone, at a stop or an end.
//!
//! A reader holds no lock, so by the time it opens the file a ledger
//! named, that ledger may be gone, or two writes old and the file a
//! newer write's. The ledger's stamp is read again once the file is
//! read, and a ledger that moved is read again ([`read_standing`]).
//!
//! Left for a later step: a ledger written again naming the same file
//! has that file read and parsed again, by each process that reads it.

use std::collections::BTreeMap;
use std::fmt::Display;
use std::fs;
use std::io;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Deserializer};

use super::super::version::Version;
use super::Ledger;
use super::stamp::Stamp;

/// The files a ledger's two parts may stand in, as a ledger names
/// them ([`Ledger::apart`]).
const FILES: [u64; 2] = [1, 2];

/// How many times a ledger written while it and the file it names
/// were read is read again ([`read_standing`]).
const READ_AGAIN: usize = 4;

/// What stands apart of a ledger, in the file it names. A file that
/// holds any other key is one a later build wrote, and isn't read:
/// this build would write the ledger whole without what it held.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Parts {
    /// The journey both ends last held ([`Ledger::journey`]).
    #[serde(default)]
    journey: Option<String>,
    /// Each file deleted and forgotten ([`Ledger::forgotten`]).
    #[serde(default)]
    forgotten: BTreeMap<String, Version>,
}

/// The file a ledger names by its key ([`Ledger::apart`]). A key
/// that is there says a whole number: one that says nothing fails
/// the ledger's parse, and isn't read as a ledger with no key, which
/// is whole.
pub(super) fn named<'de, D: Deserializer<'de>>(key: D) -> Result<Option<u64>, D::Error> {
    u64::deserialize(key).map(Some)
}

/// Where the file the ledger at `path` names `file` stands.
fn beside(path: &Path, file: u64) -> PathBuf {
    path.with_extension(format!("apart{file}"))
}

/// A ledger's read failed for `why`.
fn unread(why: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why)
}

/// The ledger at `path` names the file at `beside`, which `how`
/// says isn't read, for `why`.
fn failed(path: &Path, beside: &Path, how: &str, why: &dyn Display) -> io::Error {
    let (path, beside) = (path.display(), beside.display());
    unread(format!(
        "the ledger {path} says its journey and forgotten deletions stand in {beside}, \
         which {how}: {why}"
    ))
}

/// The text of the file at `beside`, which the ledger at `path`
/// names.
fn text_in(path: &Path, beside: &Path) -> io::Result<Vec<u8>> {
    #[cfg(test)]
    super::tests::kept_apart::as_sought();
    fs::read(beside).map_err(|error| failed(path, beside, "can't be read", &error))
}

/// The parts `text` holds, read from the file at `beside`, which the
/// ledger at `path` names. They are read from an object alone: a
/// reader of two parts that may each be absent would take a list of
/// none as neither.
fn parts_of(path: &Path, beside: &Path, text: &[u8]) -> io::Result<Parts> {
    let unlike = |why: &dyn Display| failed(path, beside, "doesn't read as them", why);
    if text.iter().find(|byte| !byte.is_ascii_whitespace()) != Some(&b'{') {
        return Err(unlike(&"it holds no object"));
    }
    serde_json::from_slice(text).map_err(|error| unlike(&error))
}

/// `ledger`, parsed from the file at `path` as it stood at `stamp`,
/// with its two parts where it names the file they stand in: wholly
/// what that file holds. `None` where the ledger's file no longer
/// stood at `stamp` once the file it names was read, or its read had
/// failed, so the two may be of different writes or the ledger gone.
/// The stamp is read again after the file, never before: a ledger
/// written between the two would be handed back with a newer write's
/// parts. And the caller holds the ledger's file open until this
/// returns, which borrows it for that alone: the inode `stamp` names
/// is then given to no later write meanwhile, which is what makes a
/// stamp found standing the same ledger's. The file's text is parsed
/// only once the stamp stood, so a read that is to be made again has
/// parsed none of it. A ledger that names no file is whole, and no
/// file is opened for it.
///
/// # Errors
///
/// When the ledger names a file but 1 or 2, or the file it names is
/// gone, can't be read, or holds no such parts or any key but theirs,
/// saying which file: read without its parts the ledger would hold no
/// deletion forgotten, and a stale copy of a deleted file would be
/// taken as new.
pub(super) fn joined(
    path: &Path,
    _open: &fs::File,
    stamp: &Stamp,
    mut ledger: Ledger,
) -> io::Result<Option<Ledger>> {
    let Some(file) = ledger.apart.take() else {
        return Ok(Some(ledger));
    };
    let ControlFlow::Break(parts) = parts_in(path, stamp, file)? else {
        return Ok(None);
    };
    ledger.journey = parts.journey.into();
    ledger.forgotten = parts.forgotten.into();
    Ok(Some(ledger))
}

/// The parts in the file the ledger at `path` names `file`, or
/// nothing where that ledger no longer stood at `stamp` once the
/// file was read: read and judged as [`joined`] says.
fn parts_in(path: &Path, stamp: &Stamp, file: u64) -> io::Result<ControlFlow<Parts>> {
    if !FILES.contains(&file) {
        let path = path.display();
        let why = format!(
            "{path} names {file} as the file its journey and forgotten deletions stand in, \
             and a ledger names 1 or 2"
        );
        return Err(unread(why));
    }
    let beside = beside(path, file);
    let text = text_in(path, &beside);
    if !fs::metadata(path).is_ok_and(|now| Stamp::of(&now) == *stamp) {
        return Ok(ControlFlow::Continue(()));
    }
    parts_of(path, &beside, &text?).map(ControlFlow::Break)
}

/// The journey in the file the ledger at `path` names `file`, for a
/// read of the journey alone ([`super::journey`]), which holds the
/// ledger's file open as a read of the ledger does ([`joined`]):
/// nothing where that ledger no longer stood at `stamp` once the
/// file was read.
///
/// # Errors
///
/// As [`joined`], of the file named.
pub(super) fn journey_in(
    path: &Path,
    _open: &fs::File,
    stamp: &Stamp,
    file: u64,
) -> io::Result<ControlFlow<Option<String>>> {
    let parts = parts_in(path, stamp, file)?;
    Ok(match parts {
        ControlFlow::Break(parts) => ControlFlow::Break(parts.journey),
        ControlFlow::Continue(()) => ControlFlow::Continue(()),
    })
}

/// What `once` reads of the ledger at `path`, made again while it
/// answers that the ledger was written under its read of it and of
/// the file it named ([`joined`]): [`READ_AGAIN`] times at most.
///
/// # Errors
///
/// When a read fails, as `once` says; and when the ledger was written
/// under every one of them, saying so: nothing is kept as read of it,
/// and the next read of it is made as any is. It takes a ledger that
/// names a file, written five times inside five reads, and no build
/// writes such a ledger. Callers that take a read that fails as an
/// answer would then say it of a sound ledger, among them:
/// `node::spares` refuses a far machine's run as of a ledger that
/// can't be read, `node::shared_here` fails the ask it serves, and
/// `written_by_worker` and `keeps_changed` in `share::exchange` keep
/// what a worker said it holds until a look finds the ledger read.
pub(super) fn read_standing<T>(
    path: &Path,
    mut once: impl FnMut() -> io::Result<ControlFlow<T>>,
) -> io::Result<T> {
    for _ in 0..=READ_AGAIN {
        if let ControlFlow::Break(read) = once()? {
            return Ok(read);
        }
    }
    let (path, reads) = (path.display(), READ_AGAIN + 1);
    let why = format!(
        "{path} was written again under each of {reads} reads of it and of the file it \
         names, so it wasn't read this time"
    );
    Err(io::Error::other(why))
}

/// `ledger` as the mark of a person's stop of `quest` held it, naming
/// no file. A mark holds the ledger whole. One that names a file was
/// written by a build that kept no such rule, and the stop that wrote
/// it took the file away: its ledger is taken as it stands, each
/// file's version in it, without the two parts, and the log says so.
/// Taken as unread it would start every file at nothing. With no
/// journey, the first merge of two journeys written apart is the two
/// joined, so an entry either end took out since comes back
/// ([`super::super::journey::merged`]).
pub(super) fn of_mark(quest: &str, mut ledger: Ledger) -> Ledger {
    if ledger.apart.take().is_some() {
        said!(
            "what {quest}'s ledger held as a person stopped sharing it names a file its \
             journey and forgotten deletions stood in, which the stop took away, so its \
             share starts again without them: a file deleted here and forgotten may come \
             back from another machine's copy"
        );
    }
    ledger
}

/// Takes away both files the parts of the ledger at `path` may have
/// stood in, once that ledger is gone. One that can't be taken away
/// stays, beside no ledger: it is opened by nothing, and a build that
/// writes a ledger there naming it writes it first.
pub(super) fn taken_away(path: &Path) {
    for file in FILES {
        let _ = fs::remove_file(beside(path, file));
    }
}
