//! How an armed node has a machine it started dialled at once: it
//! keeps the way to each machine outside its book that its provider
//! started for it as a line of a file of its own, [`STARTED`], in
//! the folder its looks are kept in, and its discovery follows that
//! file beside the links file it was given ([`followed`]).
//!
//! A node dials a make of its book as the make's start ends. A
//! machine root's arming file names beside the book is dialled by a
//! line of the node's links file, which another writer keeps from
//! what runs: the first such machine a node started by itself was
//! linked five minutes after its start, when that writer next
//! wrote. The node holds both halves of the line as it asks the
//! start, its provider and the place root's file says, so it says
//! the line itself.
//!
//! The file is a links file as `--vias-file` is, and held to what
//! one is: a way a line, `PROGRAM:PLACE`, and above each a note of
//! the machine and the second its start ended, which a links file
//! passes over. Its discovery follows the two files as one: a line
//! both name is dialled once, and its link goes on for as long as
//! either names it. Of this file it follows a way only where
//! root's arming file bears it out, or names a mark and not the
//! way's machine ([`super::borne`]), since the folder is one a
//! session of the node's user can write. The file is followed
//! only where the folder is
//! there as the node begins; until its first line is laid the file
//! is not, which the log says once as of any links file.
//!
//! A line is written as a start ends well and at no other time, and
//! taken out by the look that finds its machine among those the
//! node stopped, or read stopped on a word its way in said since
//! the line was laid ([`stay`]): the record a machine left before
//! its start reads stopped too, on an older word, and takes nothing
//! out. A line whose machine root's file names no longer, or the
//! book holds, goes at that look as well, so the file holds no more
//! than the machines the node may stop that are outside its book,
//! [`STARTED_MOST`] at the most, the first started let go past it.
//! A look reads the file and writes it only where a line goes.
//!
//! A machine the node started by a mark is one root's file doesn't
//! name ([`super::marked`]), and its line stays for as long as a
//! line of root's file names a mark: only such a start lays a line
//! for a machine the file doesn't name. The machines so kept are
//! those the node fills beside the ones it names
//! ([`Marking::to_fill`]). One its provider's last answer named
//! among the places that bear the mark no longer goes too, unless
//! it says itself still: a machine released is dialled by nothing.
//! A node that begins again holds no such answer, and one is asked
//! only at need, so the look that finds such a line while the node
//! holds none asks its provider for one
//! ([`Shared::asks_of_the_kept`]): the line stays on the word of
//! an answer, never on none.

use std::fs;
use std::io::{self, Read as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use jiff::Timestamp;
use rustix::fs::{Mode, OFlags};

use super::super::Shared;
use super::super::demand::names_a_machine;
use super::acts::said_now;
use super::armed::{Mark, May};
use super::marked::Marking;
use super::starts::{lay_in, stopped};
use crate::facts::{self, Readiness};
use crate::store::Store;

/// The file, in the folder a node's looks are kept in, of the ways
/// to the machines it started and hasn't kept or read as stopped
/// since: a way a line, as a line of a links file says one, under a
/// note of its machine and when its start ended.
pub(super) const STARTED: &str = "started";

/// How many bytes of that file are read: more, and it isn't taken.
const STARTED_HOLDS: u64 = 1 << 16;

/// How many machines that file keeps: the first started are let go
/// past it.
const STARTED_MOST: usize = 128;

/// Held while the file is read and laid anew, so a start that ends
/// as a look takes a line out loses neither's word.
static LAID: Mutex<()> = Mutex::new(());

/// Why the file wasn't read or laid at a look, as the node's log
/// was last told, so it is told once as that changes.
static UNREAD: Mutex<Option<String>> = Mutex::new(None);

/// One machine the file keeps: its name, the second its start
/// ended, and the way it is dialled by.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Kept {
    machine: String,
    at: i64,
    way: String,
}

/// The files of ways a node follows: the one it was `given`, where
/// it was given one, and after it its own in the folder its looks
/// are kept in under `state`, where that folder is there.
#[must_use]
pub fn followed(given: Option<&PathBuf>, state: &Path) -> Vec<PathBuf> {
    let folder = state.join("stops-and-starts");
    let own = folder.is_dir().then(|| folder.join(STARTED));
    given.cloned().into_iter().chain(own).collect()
}

/// The way `provider` reaches `place`, as a line of a links file
/// says it, none where a line couldn't say the two: a program is
/// read up to the first colon, and neither half may be empty, hold
/// a line's end or read as a note.
pub(super) fn way(provider: &str, place: &str) -> Option<String> {
    let whole = |half: &str| !half.is_empty() && !half.contains(['\n', '\r']);
    let said = whole(provider) && whole(place) && !provider.contains(':');
    (said && !provider.starts_with('#')).then(|| format!("{provider}:{place}"))
}

/// The machines the file in `folder` keeps, the first started
/// first, none where there is no file: each way under a note that
/// names a machine and a second. The file is opened past no link.
fn kept(folder: &Path) -> io::Result<Vec<Kept>> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let file = match rustix::fs::open(folder.join(STARTED), flags, Mode::empty()) {
        Ok(file) => fs::File::from(file),
        Err(rustix::io::Errno::NOENT) => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("it isn't a plain file"));
    }
    let mut text = String::new();
    file.take(STARTED_HOLDS.saturating_add(1))
        .read_to_string(&mut text)?;
    if text.len() as u64 > STARTED_HOLDS {
        return Err(io::Error::other("it holds more than it may"));
    }
    let mut all = Vec::new();
    let mut noted: Option<(String, i64)> = None;
    for line in text.lines() {
        if let Some(note) = line.strip_prefix("# ") {
            noted = note
                .split_once(' ')
                .filter(|(machine, _)| names_a_machine(machine))
                .and_then(|(machine, at)| Some((machine.to_owned(), at.parse().ok()?)));
        } else if let Some((machine, at)) = noted.take().filter(|_| !line.is_empty()) {
            let way = line.to_owned();
            all.push(Kept { machine, at, way });
        }
    }
    Ok(all)
}

/// Lays `all` as the file in `folder`, whole.
fn lay(folder: &Path, all: &[Kept]) -> io::Result<()> {
    let lines: Vec<String> = (all.iter())
        .flat_map(|one| [format!("# {} {}", one.machine, one.at), one.way.clone()])
        .collect();
    lay_in(folder, STARTED, &lines)
}

/// Keeps `way` in the file in `folder` as the way to `machine`,
/// whose start ended at the second `at`, the last started, and the
/// first started let go past [`STARTED_MOST`].
///
/// # Errors
///
/// When its name could be no machine's, or the file can't be read
/// or laid.
pub(super) fn keep(folder: &Path, machine: &str, way: &str, at: i64) -> io::Result<()> {
    if !names_a_machine(machine) {
        return Err(io::Error::other("its name could be no machine's"));
    }
    let _laid = LAID.lock().unwrap_or_else(PoisonError::into_inner);
    let mut all = kept(folder)?;
    all.retain(|one| one.machine != machine);
    let (machine, way) = (machine.to_owned(), way.to_owned());
    all.push(Kept { machine, at, way });
    let over = all.len().saturating_sub(STARTED_MOST);
    all.drain(..over);
    lay(folder, &all)
}

/// Whether `one` stays in the file: the node `may` act on its
/// machine still, or root's file names a mark, by which alone a
/// machine it doesn't name was started, and the machine is none of
/// those its provider's last answer named no longer (`absent`) or
/// says itself still among `others`, so one released goes and one
/// whose mark was taken off while it runs keeps its link; the
/// machine is none of those it `stopped` nor of those
/// its book holds, `booked`, and no record among `others` reads it
/// stopped, by its provider, on a word said since the line was
/// laid.
fn stay(
    one: &Kept,
    (may, absent): ByMark<'_>,
    others: &[facts::Machine],
    (stopped, booked): Aside<'_>,
) -> bool {
    let since = |said: &facts::Stopped| !said.runs_still() && said.said > one.at;
    let read_stopped = |held: &facts::Machine| {
        held.name == one.machine
            && held.state == Readiness::Stopped
            && held.stopped.as_ref().is_some_and(since)
    };
    let says_itself =
        |held: &facts::Machine| held.name == one.machine && said_now(held, Timestamp::now());
    let by_mark =
        |absent: &[String]| !absent.contains(&one.machine) || others.iter().any(says_itself);
    (may.contains_key(&one.machine) || absent.is_some_and(by_mark))
        && !stopped.contains(&one.machine)
        && !booked.contains(&one.machine)
        && !others.iter().any(read_stopped)
}

/// The machines the node stopped, and those its book holds.
type Aside<'a> = (&'a [String], &'a [String]);

/// The machines the node may act on, and the mark root's file
/// names, where it names one.
pub(super) type Armed<'a> = (&'a May, Option<&'a Mark>);

/// The machines the node may act on and, where root's file names a
/// mark, those the node started by it that its provider's last
/// answer named no longer.
type ByMark<'a> = (&'a May, Option<&'a [String]>);

/// Takes out of the file in `folder` each line that stays no longer
/// ([`stay`]), by what the node is `armed` for, what it holds of the
/// `others` and the machines its book holds, `booked`, which are
/// read only where the file keeps any: answers the machines whose
/// lines went, and those whose lines stay that root's file doesn't
/// name, which a mark started.
fn forget(
    folder: &Path,
    armed: ByMark<'_>,
    others: &[facts::Machine],
    booked: impl FnOnce() -> io::Result<Vec<String>>,
) -> io::Result<(Vec<String>, Vec<String>)> {
    let _laid = LAID.lock().unwrap_or_else(PoisonError::into_inner);
    let all = kept(folder)?;
    if all.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let aside = (stopped(folder)?, booked()?);
    let stays = |one: &Kept| stay(one, armed, others, (&aside.0, &aside.1));
    let (staying, gone): (Vec<Kept>, Vec<Kept>) = all.into_iter().partition(stays);
    if !gone.is_empty() {
        lay(folder, &staying)?;
    }
    let names = |all: Vec<Kept>| all.into_iter().map(|one| one.machine);
    let unnamed = names(staying).filter(|one| !armed.0.contains_key(one));
    Ok((names(gone).collect(), unnamed.collect()))
}

impl<S: Store> Shared<S> {
    /// Keeps as a way to dial, in the file in `folder`, no machine
    /// the node kept or read as stopped, may act on no longer or
    /// holds in its book ([`forget`]), by root's file as a look
    /// took it, `armed`. Its log is told which went, and once why
    /// the file couldn't be read or laid. The machines whose lines
    /// stay that root's file doesn't name are laid in `marking`, as
    /// those a mark started that the node dials still; where any
    /// stays and the node holds no answer of its provider, the
    /// provider is asked which places bear the mark
    /// ([`Self::asks_of_the_kept`]).
    pub(super) async fn dials_none_stopped(
        &self,
        (may, mark): Armed<'_>,
        marking: &Marking,
        folder: &Path,
    ) {
        let (within, may, book) = (folder.to_owned(), may.clone(), self.book.clone());
        let others = self.others();
        let booked = move || {
            let standing = book.standing()?;
            Ok((standing.made.into_iter().map(|made| made.machine)).collect())
        };
        let absent = mark.map(|_| marking.absent());
        let forgets = move || forget(&within, (&may, absent.as_deref()), &others, booked);
        let gone = tokio::task::spawn_blocking(forgets)
            .await
            .map_err(|error| error.to_string())
            .and_then(|gone| gone.map_err(|error| error.to_string()));
        let mut unread = UNREAD.lock().unwrap_or_else(PoisonError::into_inner);
        match gone {
            Ok((gone, unnamed)) => {
                marking.dials(unnamed);
                if let Some(mark) = mark {
                    self.asks_of_the_kept(mark, marking);
                }
                *unread = None;
                if !gone.is_empty() {
                    said!(
                        "names {} in its own links file no longer: each is kept or read as \
                         stopped, named by root's file no longer, held in its book or \
                         gone from the places that bear root's mark",
                        gone.join(", ")
                    );
                }
            }
            Err(why) if unread.as_ref() != Some(&why) => {
                said!("its own links file of the machines it started isn't kept: {why}");
                *unread = Some(why);
            }
            Err(_) => {}
        }
    }
}
