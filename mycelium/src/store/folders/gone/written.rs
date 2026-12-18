//! How a machine's file of sessions gone is written as one more is
//! let go, and read however a writer left it.
//!
//! Written whole for each session let go, a file cost its length
//! each time, and it grows all week: one of 647 KB written four times
//! in a minute cost its node 2.59 MB. So a session is laid at the end
//! of the file that stands, over its closing brace and in one write:
//! a comma, a line's end, the session under its id, and the brace
//! again. The file is one object still, and what a session let go
//! writes is what it says of itself, whatever the file holds.
//!
//! Nothing is taken out of a file in place. A session let go again
//! stands twice, and every reader of an object takes the later; one
//! past its week stands until the file is written whole, which each
//! reader here passes over by its time. A file is written whole,
//! staged and renamed into place with neither in it: while it is
//! shorter than [`WHOLE_UNDER`], where over half of it would say
//! nothing any more, and where it doesn't end as it was written. So
//! it stays within twice what its week says. A whole write is
//! shorter than what went out of the file since the one before, and
//! a session's words go out once, so the sessions let go write,
//! taken together, under twice their own words, a short file's page
//! aside.
//!
//! A write in place is no rename, so a file may be found torn: cut
//! short, by a reader in the instant of the write and by every
//! reader after a writer that died in it, or as long as it was to
//! be and ending in bytes that are no words, after a machine that
//! reset in it. Each session laid in place begins a line of its own,
//! so the tear is in the last line. The readers here take each
//! session whole before the first fault of an object that opened
//! ([`said`]), and the next session of that machine let go writes the
//! file whole from them: a file that named a week of sessions is
//! never written anew from none for its last line.
//!
//! A whole write takes the place of the file a write in place would
//! add to, so the writers of one file take turns: each holds a lock
//! on the file while it reads and writes, and one that waited looks
//! whether the name is still that file's and opens it again where
//! another's whole write took its place ([`turn`]). A name where no
//! plain file stands is given no turn and never read: the file
//! written whole takes its place.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read as _};
use std::os::unix::fs::FileExt as _;
use std::path::Path;

use rustix::fs::FlockOperation;
use serde::Deserialize;
use serde::de::{MapAccess, Visitor};

use super::super::{GONE_KEPT, GONE_TOLD, read_plain, write_staged};
use super::{Gone, Held, Said};

/// The length, in bytes, under which a file is written whole for each
/// session let go: a page, which a write at its end costs the disk as
/// well, so a short file holds no session twice and none past its
/// week.
const WHOLE_UNDER: usize = 4096;

/// How many times a writer takes its turn on a file whose name
/// another's whole write took meanwhile, before it reads and writes
/// whole with no turn: one of the two then stands, as either could
/// where no writer takes a turn.
const TURNS: usize = 4;

/// How the words of a file end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ends {
    /// As one object, closed.
    Closed,
    /// In a fault, once an object opened: short of its close, as a
    /// writer that died laying a session leaves it, or in words
    /// that are none.
    Torn,
    /// In words that open no object.
    Otherwise,
}

/// Takes each entry of an object as it is read, so those read before
/// a fault in the object's words are kept: none until an object
/// opens.
struct Each<'a, T>(&'a mut Option<BTreeMap<String, T>>);

impl<'de, T: Deserialize<'de>> Visitor<'de> for Each<'_, T> {
    type Value = ();

    fn expecting(&self, says: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        says.write_str("an object of sessions, by their ids")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut said: A) -> Result<(), A::Error> {
        let kept = self.0.insert(BTreeMap::new());
        while let Some((session, one)) = said.next_entry::<String, T>()? {
            kept.insert(session, one);
        }
        Ok(())
    }
}

/// The sessions `bytes` say, by their ids, the later word of one said
/// twice, and how the words end. Of a file torn they are each session
/// whole before the first fault, whatever the fault: words that run
/// out, bytes that are no words, a session of another shape. Of one
/// that opens no object, none.
fn read<'de, T: Deserialize<'de>>(bytes: &'de [u8]) -> (BTreeMap<String, T>, Ends) {
    let mut said = None;
    let mut text = serde_json::Deserializer::from_slice(bytes);
    let read = serde::Deserializer::deserialize_map(&mut text, Each(&mut said));
    match (read.and_then(|()| text.end()), said) {
        (Ok(()), Some(said)) => (said, Ends::Closed),
        (Err(_), Some(said)) => (said, Ends::Torn),
        (_, None) => (BTreeMap::new(), Ends::Otherwise),
    }
}

/// The sessions a machine's file of `bytes` says that were let go
/// after `since`: none where its words open no object, and each whole
/// before the first fault where it is torn. One past its week
/// as the file is read is not kept, so a file that holds such
/// sessions until it is next written whole costs its reader no memory
/// for them. Each is read as it is kept between asks ([`Held`]), its
/// presence as text.
pub(super) fn said(bytes: &[u8], since: i64) -> Option<Said> {
    let (mut said, ends) = read::<Held>(bytes);
    if ends == Ends::Otherwise {
        return None;
    }
    said.retain(|_, one| one.at > since);
    Some(said)
}

/// The words laid at the end of a machine's file for one session.
pub(super) struct AtEnd {
    /// Where in the file they begin: at its closing brace.
    from: u64,
    /// The words: what parts the session from the one before, the
    /// session under its id, and the brace again.
    words: Vec<u8>,
}

impl AtEnd {
    /// Lays the same words at the end of the copy of `file` in the
    /// folder `claims` name, where one stands there as long as the
    /// claims' file was. Its caller has the copies behind mended
    /// before the session is laid, which proves the folder this
    /// account's alone to write in and leaves this copy level, so the
    /// copy is opened by its name, through no link.
    ///
    /// # Errors
    ///
    /// When no such copy can be opened, it is no plain file or of
    /// another length, or the write fails: the copy is then to be
    /// written whole.
    pub(super) fn copied(&self, claims: &Path, file: &str) -> io::Result<()> {
        use rustix::fs::{Mode, OFlags};
        let flags =
            OFlags::WRONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
        let named = claims.join(GONE_TOLD).join(file);
        let copy = fs::File::from(rustix::fs::open(named, flags, Mode::empty())?);
        let found = copy.metadata()?;
        if !found.is_file() || found.len() != self.from + 1 {
            return Err(io::ErrorKind::InvalidData.into());
        }
        copy.write_all_at(&self.words, self.from)
    }
}

/// The plain file at `path`, opened to be read and written and made
/// where nothing stood, with this writer's turn on it taken: the
/// file the path names as the turn comes. Another writer's whole
/// write may take the name while this one waits, and a session laid
/// at the end of the file that stood would then lie where nothing
/// reads; so the file is opened again, [`TURNS`] times at the most.
/// None where the name was taken each time, or where what stands at
/// it is no plain file, which is opened without waiting and never
/// read.
fn turn(path: &Path) -> io::Result<Option<fs::File>> {
    use rustix::fs::{FileType, Mode, OFlags};
    let flags = OFlags::RDWR | OFlags::CREATE | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
    for _ in 0..TURNS {
        let file = rustix::fs::open(path, flags, Mode::from_raw_mode(0o666))?;
        let mine = rustix::fs::fstat(&file)?;
        if !FileType::from_raw_mode(mine.st_mode).is_file() {
            return Ok(None);
        }
        rustix::fs::flock(&file, FlockOperation::LockExclusive)?;
        let named = rustix::fs::stat(path);
        if named.is_ok_and(|named| (named.st_dev, named.st_ino) == (mine.st_dev, mine.st_ino)) {
            return Ok(Some(fs::File::from(file)));
        }
    }
    Ok(None)
}

/// Keeps `one`, the session `session`, in `file`, a machine's file of
/// sessions gone in `claims`, and answers the words it laid at the
/// file's end, or none where it wrote the file whole. The module's
/// own note says which it does and why.
///
/// # Errors
///
/// When the file can't be opened, read or written.
pub(super) fn keep(
    claims: &Path,
    file: &str,
    session: &str,
    one: Gone,
) -> io::Result<Option<AtEnd>> {
    let since = one.at - GONE_KEPT;
    let path = claims.join(file);
    let held = turn(&path)?;
    let mut bytes = Vec::new();
    if let Some(mut held) = held.as_ref() {
        held.read_to_end(&mut bytes)?;
    } else {
        bytes = read_plain(&path).unwrap_or_default();
    }
    let (mut gone, ends) = read::<Gone>(&bytes);
    let parted: &[u8] = if gone.is_empty() { b"\n" } else { b",\n" };
    gone.retain(|_, kept| kept.at > since);
    gone.insert(session.to_owned(), one);
    let whole = serde_json::to_vec(&gone).map_err(io::Error::other)?;
    let closed = ends == Ends::Closed && bytes.last() == Some(&b'}');
    if let Some(held) = &held
        && closed
        && bytes.len() >= WHOLE_UNDER
    {
        let alone = BTreeMap::from([(session, &gone[session])]);
        let alone = serde_json::to_vec(&alone).map_err(io::Error::other)?;
        let words = [parted, &alone[1..]].concat();
        let closing = bytes.len() - 1;
        if closing + words.len() <= 2 * whole.len() {
            let from = u64::try_from(closing).map_err(io::Error::other)?;
            held.write_all_at(&words, from)?;
            return Ok(Some(AtEnd { from, words }));
        }
    }
    write_staged(claims, file, &whole, |_| Ok(()))?;
    Ok(None)
}
