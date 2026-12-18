//! What moved of a ledger since it was last written whole, kept as
//! lines in the journal its node keeps of every ledger's.
//!
//! A large quest's ledger runs to megabytes, and a file taken moves a
//! few hundred bytes of it: written whole at each change, a ledger of
//! 15 MB costs its disk 15 MB for each mark set in it. So a keep
//! writes what moved, as one line added to the node's journal
//! ([`journal`]), under the quest's lock, and the ledger is written
//! whole only where a line can't hold the change.
//!
//! A whole names itself by its first key, `whole`, a number made anew
//! at each whole write. A line names its quest, the number of the
//! whole it follows and its count among the lines that follow it,
//! and holds, for each of the ledger's maps, each key that moved
//! with what it now holds, or `null` where it went ([`Moved`]); a
//! value that is its file's own is named by the file's key alone
//! ([`as_files`]). A read takes the whole and then each line that
//! follows it, and a process that read the ledger before reads
//! only the lines added since ([`read_on`]).
//!
//! The ledger is written whole, under a new number its lines follow
//! no longer ([`written_whole`]): where it has no whole yet, or one
//! that names no number, or one that names a file its journey and
//! forgotten deletions stand in, so that the whole written names
//! none; where the folders of its scratch that are shared moved,
//! which a program that reads the whole alone counts on, or its
//! journey, the machines carrying its README alone, or
//! what it waits on or ended by; where a machine is first named as
//! holding some of the quest or as having changed a file of its
//! record or of its scratch, which such a program tells machines by
//! ([`names_anew`]); where the lines would pass the larger of the
//! whole's own bytes and [`LINES_AT_LEAST`]; where a line that
//! follows it was passed over; where a file of lines stands beside
//! it; and where the disk holds anything but what this process last
//! found there. So a write is whole wherever a line is in doubt.
//!
//! A build from before the journal kept a ledger's lines in a file
//! beside it, `<QUEST>.since`, which opens with the number of the
//! whole it follows, `{"follows":N}`, and holds a line a keep after.
//! Such a file is read as that build read it, and the next keep
//! writes the whole and takes it away. No build keeps lines of one
//! whole both there and in the journal, so beside such a file the
//! journal's lines that follow the whole are passed over.
//!
//! Lines of such a file that follow another whole are passed over.
//! Where the whole that stands names a number, it was written after
//! them and holds what they held. Where it names none, a mycelium
//! that reads no lines wrote it, from the whole before without
//! them: what they held is lost, and the log says so once a whole
//! ([`passed::over`]). Where it names none and no file of lines
//! stands beside it, the journal's lines of its hypha are joined
//! to it, so no count this machine held of a file falls
//! ([`older`]).
//! A last line with no end is passed over too: it was never whole on
//! the disk, so nothing counted on it. And a whole line that doesn't
//! read as what moved is passed over with every line after it, since
//! each line is what moved from the ledger the lines before it made;
//! the next keep writes the whole, and the file they stand in is
//! kept, one a quest, for a hand to read ([`passed::set_aside`]).
//!
//! A reader holds no lock. It reads no further into the journal, or
//! a file of lines, than its length as the read began, and takes
//! nothing from either once the whole it read has been written
//! again ([`standing`]), so what it hands back is the ledger as one
//! write left it. The link a keep lays under the name of a ledger's
//! file of lines ([`journal`]) is no lines.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, Read as _, Seek as _, SeekFrom};
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};

use super::super::clones::Clone as Cloned;
use super::super::landed::Landed;
use super::super::settle::State;
use super::super::version::Version;
use super::stamp::Stamp;
use super::{Entry, Ledger};

mod as_files;
mod heard;
mod journal;
mod keys;
mod number;
mod older;
mod passed;
mod turn;

use as_files::AsFiles;
pub(in crate::share) use heard::{Heard, is_journal};
use journal::Laid;
#[cfg(test)]
pub(super) use keys::compared_here;
use keys::{Deep, Keys, lay_deep, lay_part, moved_deep, moved_part};
pub(super) use number::number_of;
use number::{Numbered, number_anew};

/// The bytes of lines a ledger keeps at the least before it is
/// written whole for their size, however small its whole.
const LINES_AT_LEAST: u64 = 64 * 1024;

/// The first line of a file of lines: the number of the whole they
/// follow.
#[derive(Deserialize)]
struct Opens {
    follows: u64,
}

/// One line: what moved in each map of a ledger between two keeps. A
/// key of a line that this build knows none of is one a later build
/// wrote, of a part of the ledger this build keeps none of either.
#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Moved {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    files: Keys<Entry>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    clones: Keys<Cloned>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    theirs: Deep<State>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    forgotten: Keys<Version>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    away: Keys<State>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    read: Deep<State>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    held_by: Deep<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    cut_by: Deep<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    sent: Deep<Vec<String>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    written: Deep<u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    landed: Keys<Landed>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    weighed: Keys<u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    by_workers: Keys<u64>,
    /// What is held as `files` holds it, said after every other
    /// part and laid after them.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    as_files: AsFiles,
}

/// Whether what no line holds of a ledger stands in `is` as it stood
/// in `was`. Each part of a ledger is named here, so one added to it
/// is told to be a line's or a whole's before this builds.
fn rest_stands(was: &Ledger, is: &Ledger) -> bool {
    let Ledger {
        files: _,
        journey,
        apart,
        scratch,
        clones: _,
        theirs: _,
        forgotten: _,
        away: _,
        readme_alone,
        read: _,
        held_by: _,
        cut_by: _,
        sent: _,
        written: _,
        above,
        aside,
        waits_for,
        ended_by,
        ends_for,
        landed: _,
        weighed: _,
        by_workers: _,
        bound: _,
    } = is;
    let folders = (&was.scratch, &was.readme_alone) == (scratch, readme_alone);
    let marks = (was.above, was.aside, &was.apart) == (*above, *aside, apart);
    let named = (&was.journey, &was.waits_for, &was.ended_by) == (journey, waits_for, ended_by);
    folders && marks && named && was.ends_for == *ends_for
}

/// Whether `moved` names a machine that the ledger `was` names
/// nowhere a program reading the whole alone tells machines by: as
/// holding some of the quest, or as having changed a file of its
/// record, or one of its scratch.
fn names_anew(was: &Ledger, moved: &Moved) -> bool {
    let record = |key: &str| key.starts_with("record/");
    let known_for = |machine: &str, of_record: bool| {
        let held = |(key, entry): (&String, &Entry)| {
            record(key) == of_record && entry.version.count_of(machine) > 0
        };
        was.files.iter().any(held)
    };
    let holds_anew = |(machine, keys): (&String, &Option<Keys<State>>)| {
        keys.is_some() && !was.theirs.contains_key(machine)
    };
    let changes_anew = |(key, entry): (&String, &Option<Entry>)| {
        let mut machines = entry.iter().flat_map(|entry| entry.version.machines());
        machines.any(|machine| !known_for(machine, record(key)))
    };
    moved.theirs.iter().any(holds_anew) || moved.files.iter().any(changes_anew)
}

impl Moved {
    /// What moved from `was` to `is`, or nothing where a line can't
    /// hold it ([`rest_stands`]).
    fn between(was: &Ledger, is: &Ledger) -> Option<Self> {
        rest_stands(was, is).then(|| Self {
            files: moved_part(&was.files, &is.files),
            clones: moved_part(&was.clones, &is.clones),
            theirs: moved_deep(&was.theirs, &is.theirs),
            forgotten: moved_part(&was.forgotten, &is.forgotten),
            away: moved_part(&was.away, &is.away),
            read: moved_deep(&was.read, &is.read),
            held_by: moved_deep(&was.held_by, &is.held_by),
            cut_by: moved_deep(&was.cut_by, &is.cut_by),
            sent: moved_deep(&was.sent, &is.sent),
            written: moved_deep(&was.written, &is.written),
            landed: moved_part(&was.landed, &is.landed),
            weighed: moved_part(&was.weighed, &is.weighed),
            by_workers: moved_part(&was.by_workers, &is.by_workers),
            as_files: AsFiles::new(),
        })
    }

    /// Makes in `ledger` what this line says moved, and answers
    /// whether it did: not where the line names as its file's own
    /// what the files can't make ([`Self::reads_on`]), of which
    /// nothing is made.
    fn laid_on(self, ledger: &mut Ledger) -> bool {
        if !self.reads_on(ledger) {
            return false;
        }
        lay_part(&mut ledger.files, self.files);
        lay_part(&mut ledger.clones, self.clones);
        lay_deep(&mut ledger.theirs, self.theirs);
        lay_part(&mut ledger.forgotten, self.forgotten);
        lay_part(&mut ledger.away, self.away);
        lay_deep(&mut ledger.read, self.read);
        lay_deep(&mut ledger.held_by, self.held_by);
        lay_deep(&mut ledger.cut_by, self.cut_by);
        lay_deep(&mut ledger.sent, self.sent);
        lay_deep(&mut ledger.written, self.written);
        lay_part(&mut ledger.landed, self.landed);
        lay_part(&mut ledger.weighed, self.weighed);
        lay_part(&mut ledger.by_workers, self.by_workers);
        as_files::lay(self.as_files, ledger);
        true
    }
}

/// A ledger's file of lines as this process last found it.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Lines {
    inode: u64,
    len: u64,
    /// Where its last whole line ends: short of `len` where it ends
    /// short of a line's end.
    whole_to: u64,
    /// Whether it follows the whole that stood beside it.
    follows: bool,
    /// How many of its whole lines a read passed over that no whole
    /// is known to hold: one that doesn't read and each after it.
    /// The next whole write keeps the file they stand in
    /// ([`passed::set_aside`]).
    aside: usize,
}

/// What this process last found the disk to hold of a ledger, or
/// wrote there: the whole's stamp and number, its file of lines, and
/// the ledger the two make. Apart from what is kept as read, which
/// runs ahead of the disk while a change is held back unwritten.
struct Stood {
    json: Stamp,
    number: Option<u64>,
    /// Whether the whole names a file its journey and forgotten
    /// deletions stand in ([`super::apart`]): the next keep writes
    /// the whole anew, which names none.
    parted: bool,
    lines: Option<Lines>,
    /// How far the node's journal's lines that follow the whole are
    /// made in the ledger.
    journal: Laid,
    ledger: Arc<Ledger>,
}

/// Each ledger as the disk last held it ([`Stood`]), by its path.
static STOOD: LazyLock<Mutex<HashMap<PathBuf, Stood>>> = LazyLock::new(Mutex::default);

/// Each ledger as the disk last held it, whatever a holder that
/// panicked left: each entry is put whole.
fn stood() -> MutexGuard<'static, HashMap<PathBuf, Stood>> {
    STOOD.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where the lines of the ledger at `path` stand.
fn beside(path: &Path) -> PathBuf {
    path.with_extension("since")
}

/// The inode and length of the file of lines of the ledger at
/// `path`, or nothing where it has none: a link under their name,
/// as a build that keeps a journal may lay there, is no lines.
fn lines_at(path: &Path) -> io::Result<Option<(u64, u64)>> {
    match fs::symlink_metadata(beside(path)) {
        Ok(found) if found.is_symlink() => Ok(None),
        Ok(found) => Ok(Some((found.ino(), found.len()))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Whether the whole at `path` is still the one stamped `json`.
fn standing(path: &Path, json: &Stamp) -> bool {
    fs::metadata(path).is_ok_and(|now| Stamp::of(&now) == *json)
}

/// Whether the ledger at `path`, whose whole is stamped `json`, has
/// the lines this process last found beside it, and none since,
/// there or in the node's journal. Not where this process found no
/// such whole: which of the journal's lines follow it is then
/// unknown.
pub(super) fn stands(path: &Path, json: &Stamp) -> bool {
    let known = (stood().get(path))
        .filter(|known| known.json == *json)
        .map(|known| (known.lines, known.number, known.journal));
    let Some((lines, number, laid)) = known else {
        return false;
    };
    let lines = lines.map(|lines| (lines.inode, lines.len));
    lines_at(path).is_ok_and(|now| now == lines)
        && journal::more(path, number, laid).is_ok_and(|more| !more)
}

/// The inode and length of the file of lines of the ledger at
/// `path`, with its bytes from `from` to that length and no further,
/// or nothing where it has none.
fn text_from(path: &Path, from: u64) -> io::Result<Option<(u64, u64, Vec<u8>)>> {
    if lines_at(path)?.is_none() {
        return Ok(None);
    }
    let mut file = match fs::File::open(beside(path)) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let found = file.metadata()?;
    let mut text = Vec::new();
    if from < found.len() {
        file.seek(SeekFrom::Start(from))?;
        file.take(found.len() - from).read_to_end(&mut text)?;
    }
    Ok(Some((found.ino(), found.len(), text)))
}

/// Each whole line of `text` with where it begins there, and the
/// bytes they take of it: what follows the last line's end is no
/// line yet.
fn whole_lines(text: &[u8]) -> (Vec<(u64, &[u8])>, u64) {
    let ends = text.iter().rposition(|byte| *byte == b'\n');
    let ends = ends.map_or(0, |last| last + 1);
    let whole = text.get(..ends).unwrap_or_default();
    let mut lines = Vec::new();
    let mut at = 0;
    for line in whole.split_inclusive(|byte| *byte == b'\n') {
        let said = line.strip_suffix(b"\n").unwrap_or(line);
        if !said.is_empty() {
            lines.push((at, said));
        }
        at += u64::try_from(line.len()).unwrap_or(u64::MAX);
    }
    (lines, u64::try_from(ends).unwrap_or(u64::MAX))
}

/// Makes in `ledger` what each of `lines` says moved, up to the
/// first that doesn't read as that, and answers where that one
/// begins and how many it and the lines after it are. Those after
/// it are passed over with it: each line is what moved from the
/// ledger the lines before it made, so made without one of them it
/// is a ledger no keep wrote.
fn laid<'a>(
    mut lines: impl Iterator<Item = (u64, &'a [u8])>,
    ledger: &mut Ledger,
) -> Option<(u64, usize)> {
    while let Some((at, line)) = lines.next() {
        let moved = serde_json::from_slice::<Moved>(line);
        if !moved.is_ok_and(|moved| moved.laid_on(ledger)) {
            return Some((at, 1 + lines.count()));
        }
    }
    None
}

/// Whether `first`, the first line of a file of lines, says they
/// follow the whole numbered `number`.
fn follows_whole(first: Option<&[u8]>, number: Option<u64>) -> bool {
    let named = first.and_then(|first| serde_json::from_slice::<Opens>(first).ok());
    number.is_some() && named.map(|named| named.follows) == number
}

/// Keeps `read` as what the disk holds of the ledger at `path`, and
/// answers the ledger to read it as. Where this process holds a read
/// of the same whole that goes as far into its lines, beside it
/// and in the node's journal, that one is answered and kept, since
/// a read holds no lock and may end after a later one. One of a
/// whole written again meanwhile is answered and kept by none.
/// What is kept as read under the same whole is older than `read`,
/// and is let go.
fn kept_read(path: &Path, read: Stood) -> Arc<Ledger> {
    let mut stood = stood();
    if let Some(known) = stood.get(path)
        && known.json == read.json
        && covers(known.lines, read.lines)
        && known.journal >= read.journal
    {
        return Arc::clone(&known.ledger);
    }
    if !standing(path, &read.json) {
        return read.ledger;
    }
    let mut before = super::read_before();
    if (before.get(path)).is_some_and(|(stamp, _)| *stamp == read.json) {
        before.remove(path);
    }
    drop(before);
    let ledger = Arc::clone(&read.ledger);
    stood.insert(path.to_owned(), read);
    ledger
}

/// Whether lines found as `known` hold all that `read` does.
fn covers(known: Option<Lines>, read: Option<Lines>) -> bool {
    match (known, read) {
        (_, None) => true,
        (None, Some(_)) => false,
        (Some(known), Some(read)) => known.inode == read.inode && known.len >= read.len,
    }
}

/// `ledger`, parsed from the whole at `path` as it stood at `json`,
/// which names itself by `number`, and names a file apart where
/// `parted`, with each line that follows it made in it: those of
/// the file beside it, or with none there those of the node's
/// journal, which are passed over where a file stands beside it.
/// To a whole that names no number, with no file beside it, the
/// journal's lines of its hypha are joined ([`older`]).
/// `None` where the whole was written again while its lines were
/// read, so the two may be of different writes.
///
/// # Errors
///
/// When the file of lines or the journal can't be read.
pub(super) fn joined(
    path: &Path,
    json: &Stamp,
    (number, parted): (Option<u64>, bool),
    mut ledger: Ledger,
) -> io::Result<Option<Arc<Ledger>>> {
    let read = |lines, journal, ledger: Ledger| Stood {
        json: *json,
        number,
        parted,
        lines,
        journal,
        ledger: Arc::new(ledger.held_alike()),
    };
    let beside = text_from(path, 0)?;
    let added = journal::after(path, number, Laid::default())?;
    let older = match (number, &beside) {
        (None, None) => journal::every(path)?,
        _ => Vec::new(),
    };
    if beside.is_none() && added.is_empty() && older.is_empty() {
        return Ok(Some(kept_read(path, read(None, Laid::default(), ledger))));
    }
    if !standing(path, json) {
        return Ok(None);
    }
    older::joined(path, json, older, &mut ledger);
    let lines = beside.map(|beside| laid_beside(path, json, number, beside, &mut ledger));
    let mut journal = Laid::default();
    if lines.is_some() {
        journal.doubt = !added.is_empty();
    } else {
        journal::laid_on(added, &mut journal, &mut ledger);
    }
    Ok(Some(kept_read(path, read(lines, journal, ledger))))
}

/// Makes in `ledger`, parsed from the whole at `path` as it stood
/// at `json`, which names itself by `number`, each line of the file
/// beside it that follows it, the file found as `inode`, `len` and
/// `text`, and answers the file as it was read.
fn laid_beside(
    path: &Path,
    json: &Stamp,
    number: Option<u64>,
    (inode, len, text): (u64, u64, Vec<u8>),
    ledger: &mut Ledger,
) -> Lines {
    let (lines, mut whole_to) = whole_lines(&text);
    let mut lines = lines.into_iter();
    let first = lines.next().map(|(_, first)| first);
    // With no whole line yet, its first is still to come: it follows
    // whatever a later read finds it to.
    let follows = follows_whole(first, number) || (first.is_none() && number.is_some());
    let mut aside = 0;
    if follows {
        if let Some((at, passed)) = laid(lines, ledger) {
            (whole_to, aside) = (at, passed);
        }
    } else if number.is_none() {
        passed::over(path, json, lines.count());
    } else if first.is_some_and(|first| serde_json::from_slice::<Opens>(first).is_err()) {
        // Which whole they follow can't be told, so none is known
        // to hold them.
        (whole_to, aside) = (0, 1 + lines.count());
    }
    Lines {
        inode,
        len,
        whole_to,
        follows,
        aside,
    }
}

/// The ledger at `path`, whose whole stands at `json` as this
/// process last found it, read from what that read made and the
/// lines added since alone, beside it and in the node's journal.
/// `None` where this process found no such whole, the lines
/// beside it are not the ones it found grown, or a file of lines
/// stands beside a ledger it laid the journal's lines in: the
/// ledger is then read whole.
///
/// # Errors
///
/// As [`joined`].
pub(super) fn read_on(path: &Path, json: &Stamp) -> io::Result<Option<Arc<Ledger>>> {
    let known = (stood().get(path))
        .filter(|known| known.json == *json)
        .map(|known| {
            let found = (known.number, known.parted, known.lines, known.journal);
            (found, Arc::clone(&known.ledger))
        });
    let Some(((number, parted, before, mut journal), base)) = known else {
        return Ok(None);
    };
    let from = match before {
        Some(lines) if !lines.follows => return Ok(None),
        Some(lines) => lines.whole_to,
        None => 0,
    };
    let grown = match (before, text_from(path, from)?) {
        (Some(_), None) => return Ok(None),
        (Some(lines), Some((inode, len, _))) if lines.inode != inode || lines.len > len => {
            return Ok(None);
        }
        (Some(lines), Some((_, len, _))) if lines.len == len => None,
        (_, grown) => grown,
    };
    let added = journal::after(path, number, journal)?;
    let beside = before.is_some() || grown.is_some();
    if beside && journal.lines > 0 {
        return Ok(None);
    }
    if grown.is_none() && added.is_empty() {
        return Ok(Some(base));
    }
    if !standing(path, json) {
        return Ok(None);
    }
    let mut ledger = Ledger::clone(&base);
    let mut lines = before;
    if let Some((inode, len, text)) = grown {
        let (found, taken) = whole_lines(&text);
        let mut found = found.into_iter();
        if from == 0 && !found.as_slice().is_empty() {
            let first = found.next().map(|(_, first)| first);
            if !follows_whole(first, number) {
                return Ok(None);
            }
        }
        let (whole_to, aside) = match laid(found, &mut ledger) {
            Some((at, passed)) => (from + at, passed),
            None => (from + taken, 0),
        };
        lines = Some(Lines {
            inode,
            len,
            whole_to,
            follows: number.is_some(),
            aside,
        });
    }
    if beside {
        journal.doubt |= !added.is_empty();
    } else {
        journal::laid_on(added, &mut journal, &mut ledger);
    }
    let read = Stood {
        json: *json,
        number,
        parted,
        lines,
        journal,
        ledger: Arc::new(ledger),
    };
    Ok(Some(kept_read(path, read)))
}

/// Writes `ledger` to `path`, whose lock its caller holds, as a line
/// of what moved in it since the disk's, where a line holds that
/// ([`kept_as_line`]), and whole where none does ([`written_whole`]);
/// and keeps it as read, so the next hold need not read what was
/// written: without the text of a journey it set, which the whole
/// then holds ([`super::journey`]). Nothing of it is held back
/// unwritten after ([`super::Held::keep_soon`]).
pub(super) fn keep(path: &Path, ledger: Arc<Ledger>) -> io::Result<()> {
    #[cfg(test)]
    super::KEPT.with(|kept| kept.set(kept.get() + 1));
    let ledger = if kept_as_line(path, &ledger)? {
        ledger
    } else {
        written_whole(path, &ledger)?
    };
    super::unwritten().remove(path);
    // Read while the ledger is held, so no other writer comes
    // between. The ledger is written by then, so a stamp that can't
    // be read only leaves the next hold to read it anew.
    match fs::metadata(path) {
        Ok(found) => super::read_before().insert(path.to_owned(), (Stamp::of(&found), ledger)),
        Err(_) => super::read_before().remove(path),
    };
    Ok(())
}

/// Adds to the node's journal, as a line of the ledger at `path`,
/// whose lock its caller holds, what moved from the ledger the disk
/// holds to `ledger`, and answers whether the disk now holds
/// `ledger`: not where the ledger is to be written whole (this
/// file's own note says each such). Where nothing moved, nothing is
/// written.
fn kept_as_line(path: &Path, ledger: &Arc<Ledger>) -> io::Result<bool> {
    let mut stood = stood();
    let (Some(known), Ok(whole)) = (stood.get_mut(path), fs::metadata(path)) else {
        return Ok(false);
    };
    let as_found = Stamp::of(&whole) == known.json
        && (known.lines, lines_at(path)?) == (None, None)
        && !journal::more(path, known.number, known.journal)?;
    let sound = !known.parted && !known.journal.doubt;
    let (Some(number), true) = (known.number, as_found && sound) else {
        return Ok(false);
    };
    let Some(moved) = Moved::between(&known.ledger, ledger) else {
        return Ok(false);
    };
    if names_anew(&known.ledger, &moved) {
        return Ok(false);
    }
    if moved != Moved::default() {
        let laid = known.journal;
        let moved = moved.said_short(&ledger.files);
        let line = journal::line_of(path, number, laid.lines + 1, &moved)?;
        let bytes = laid
            .bytes
            .saturating_add(u64::try_from(line.len()).unwrap_or(u64::MAX));
        if bytes > whole.len().max(LINES_AT_LEAST) {
            return Ok(false);
        }
        journal::add(path, laid.lines == 0, &line)?;
        known.journal = Laid {
            lines: laid.lines + 1,
            bytes,
            ..laid
        };
    }
    known.ledger = Arc::clone(ledger);
    Ok(true)
}

/// Writes `ledger` whole to `path`, whose lock its caller holds,
/// under a number no whole before it had, by rename so no reader
/// sees half of it, which the journal's lines follow no longer:
/// the whole holds what they held. What stands under the name of a
/// file of lines is taken away, the link a line laid there or a
/// file a build from before the journal kept; such a file that
/// can't be taken away follows another whole from then on, and is
/// passed over. Lines a read passed over are kept for a hand. A
/// journey left in the file at `path` is read from it as the text
/// is made, before that file is written over, and it answers the
/// ledger as it is kept as read from then ([`super::journey`]).
fn written_whole(path: &Path, ledger: &Arc<Ledger>) -> io::Result<Arc<Ledger>> {
    let known = (stood().get(path)).map(|known| (known.number, known.lines, known.journal));
    let (before, lines, journal) = known.unwrap_or_default();
    let passed = lines.filter(|lines| lines.aside > 0);
    let whole = number_anew(before);
    let staged = path.with_extension("json.mycelium.tmp");
    let text = serde_json::to_vec(&Numbered {
        whole,
        ledger: ledger.as_ref(),
    })?;
    fs::write(&staged, text)?;
    fs::rename(staged, path)?;
    if journal.doubt {
        passed::from_journal(path, journal::passed_over(path, before, journal));
    }
    match passed {
        Some(lines) => passed::set_aside(path, lines),
        None => {
            let _ = fs::remove_file(beside(path));
        }
    }
    let left = lines_at(path).ok().flatten().map(|(inode, len)| Lines {
        inode,
        len,
        whole_to: 0,
        follows: false,
        aside: 0,
    });
    let kept = super::journey::kept_at(path, ledger);
    // Read after the rename, which moves a file's change time.
    match fs::metadata(path) {
        Ok(found) => {
            let written = Stood {
                json: Stamp::of(&found),
                number: Some(whole),
                parted: false,
                lines: left,
                journal: Laid::default(),
                ledger: Arc::clone(&kept),
            };
            stood().insert(path.to_owned(), written);
        }
        Err(_) => {
            stood().remove(path);
        }
    }
    Ok(kept)
}

/// Takes away the lines of the ledger at `path`, and any file of
/// lines passed over that its quest keeps, once that ledger is gone,
/// with what this process kept of them. Lines that can't be taken
/// away stay beside no ledger: a ledger written there is whole and
/// under a number they don't follow.
pub(super) fn taken_away(path: &Path) {
    let _ = fs::remove_file(beside(path));
    let _ = fs::remove_file(passed::kept_aside(path));
    let_go(path);
}

/// Lets go of what this process kept of the ledger at `path` as its
/// disk held it, once it is there no longer.
pub(super) fn let_go(path: &Path) {
    stood().remove(path);
    passed::let_go(path);
    older::let_go(path);
}
