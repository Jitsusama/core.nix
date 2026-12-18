//! The journal a node keeps of what moved of its ledgers: one file,
//! `ledgers.since`, in the folder of its ledgers, that each keep
//! adds its ledger's line to. Lines added to a file a quest touch
//! as many files as quests moved; added to one journal they touch
//! one.
//!
//! Each line of it stands alone, as
//! `{"quest":"QEST-…","follows":N,"line":K,"moved":{…}}`: the quest
//! whose ledger it is of, the number of the whole it follows, its
//! count among the lines that follow that whole, from 1, and what
//! moved, as a line of the file a build from before the journal
//! kept beside a ledger holds it. A line is written in one write,
//! with a newline before it and after, so what a machine's stop cut
//! short joins no line added later; and a line that names no quest,
//! no whole or no count is no ledger's.
//!
//! A keep adds its line under its quest's lock ([`add`]), holding
//! the journal's lock, `ledgers.lock`, with every other keep that
//! adds one; the keep that turns the journal holds that lock alone
//! ([`super::turn`]). Before a ledger's first line after a whole, a
//! link is laid under the name of its file of lines, to a place
//! nothing can stand at ([`linked`]). A build from before this one
//! could read a journal takes a ledger from its whole and that
//! file alone, so without the journal's lines, and tells every
//! machine what it then finds: that a file a line moved away was
//! deleted. At the link its read of that ledger fails by the
//! system's error, and it tells nothing. The whole written next
//! takes the link away.
//!
//! A read of a ledger with no file of lines beside it lays the
//! journal's lines that name its quest and its whole's number,
//! each one past the count laid before it. A line whose count is
//! more than one past the last laid, or whose `moved` doesn't read,
//! is passed over with each line after it ([`Laid::doubt`]), as
//! each is where a file of lines stands beside the ledger; one
//! whose count was laid already is no line. The next keep of that
//! ledger writes it whole, and keeps what was passed over for a
//! hand to read ([`super::passed::from_journal`]).
//!
//! A process reads the journal once for every ledger and then only
//! what was added to it ([`Read`]), no further than its length as
//! the read began, and keeps where each line stands, not its text.
//! It holds the journal it read open, so the file under the name is
//! told from one put in its place, which is read from its start.

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write as _};
use std::os::unix::fs::{FileExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};

use rustix::fs::FlockOperation;
use serde::{Deserialize, Serialize};

use super::super::Ledger;
use super::{Moved, turn};

/// The journal's name, in the folder of a node's ledgers.
pub(super) const NAME: &str = "ledgers.since";

/// Where the link under the name of a ledger's file of lines
/// points: beneath the journal, which is a file, so nothing stands
/// there and what opens the link is told so, not that nothing is
/// there.
const NOWHERE: &str = "ledgers.since/lines-stand-here";

/// What a line says it is: whose, after which whole, and which.
#[derive(Deserialize)]
pub(super) struct Named<'a> {
    pub(super) quest: &'a str,
    pub(super) follows: u64,
    line: u64,
}

/// A line as a keep writes it.
#[derive(Serialize)]
struct Written<'a> {
    quest: &'a str,
    follows: u64,
    line: u64,
    moved: &'a Moved,
}

/// What a line says moved.
#[derive(Deserialize)]
struct Held {
    moved: Moved,
}

/// One line of a journal as a read found it: the whole it follows,
/// its count, and where its text stands.
#[derive(Clone, Copy)]
struct Seen {
    follows: u64,
    line: u64,
    at: u64,
    len: usize,
}

/// What this process has read of one journal: the file, held open,
/// how far into it whole lines were read, and each line by its
/// quest, in the order they stand.
struct Read {
    file: Arc<fs::File>,
    device: u64,
    inode: u64,
    len: u64,
    through: u64,
    lines: HashMap<String, Vec<Seen>>,
}

/// Each journal this process has read, by its path.
static READ: LazyLock<Mutex<HashMap<PathBuf, Read>>> = LazyLock::new(Mutex::default);

/// Each journal read, whatever a holder that panicked left: each
/// entry is put whole.
fn read() -> MutexGuard<'static, HashMap<PathBuf, Read>> {
    READ.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How far a read of a ledger has laid the journal's lines that
/// follow its whole.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Laid {
    /// The count of the last line laid, none at 0.
    pub(super) lines: u64,
    /// Whether the line after it is passed over, with each after
    /// that: no whole is known to hold them.
    pub(super) doubt: bool,
    /// The bytes the lines laid take, each without its newlines.
    pub(super) bytes: u64,
}

impl Read {
    /// The journal `file` holds, with nothing of it read yet.
    fn anew(file: fs::File) -> io::Result<Self> {
        let found = file.metadata()?;
        Ok(Self {
            file: Arc::new(file),
            device: found.dev(),
            inode: found.ino(),
            len: 0,
            through: 0,
            lines: HashMap::new(),
        })
    }

    /// Reads on to the journal's first `len` bytes, keeping where
    /// each whole line past those read before stands.
    fn on_to(&mut self, len: u64) -> io::Result<()> {
        let more = usize::try_from(len.saturating_sub(self.through)).unwrap_or(usize::MAX);
        let mut text = vec![0; more];
        self.file.read_exact_at(&mut text, self.through)?;
        let ends = text.iter().rposition(|byte| *byte == b'\n');
        let ends = ends.map_or(0, |last| last + 1);
        let whole = text.get(..ends).unwrap_or_default();
        let mut at = self.through;
        for line in whole.split_inclusive(|byte| *byte == b'\n') {
            let said = line.strip_suffix(b"\n").unwrap_or(line);
            // What names no quest, whole and count is what a write
            // cut short left, which its keep took as never written.
            if let Ok(named) = serde_json::from_slice::<Named>(said) {
                let seen = Seen {
                    follows: named.follows,
                    line: named.line,
                    at,
                    len: said.len(),
                };
                let of_quest = self.lines.entry(named.quest.to_owned());
                of_quest.or_default().push(seen);
            }
            at += u64::try_from(line.len()).unwrap_or(u64::MAX);
        }
        (self.len, self.through) = (len, at);
        Ok(())
    }
}

/// What this process has read of the journal at `journal`, read on
/// to its length now, or nothing where there is none: what stands
/// under its name and is no file is none, and is not opened. One
/// put in the place of the one read, or cut shorter than was read
/// of it, is read from its start.
fn read_on<'a>(
    read: &'a mut HashMap<PathBuf, Read>,
    journal: &Path,
) -> io::Result<Option<&'a Read>> {
    let found = match fs::metadata(journal) {
        Ok(found) => found,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            read.remove(journal);
            return Ok(None);
        }
        Err(error) => return Err(error),
    };
    if !found.is_file() {
        read.remove(journal);
        return Ok(None);
    }
    let named = (found.dev(), found.ino());
    let known = read.remove(journal);
    let known = known.filter(|known| (known.device, known.inode) == named);
    let mut known = match known.filter(|known| known.through <= found.len()) {
        Some(known) => known,
        None => match fs::File::open(journal) {
            Ok(file) => Read::anew(file)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        },
    };
    // A journal opened just now may be one put there since its name
    // was asked of: its own length is the one read to.
    let len = if (known.device, known.inode) == named {
        found.len()
    } else {
        known.file.metadata()?.len()
    };
    if len != known.len {
        known.on_to(len)?;
    }
    Ok(Some(read.entry(journal.to_owned()).or_insert(known)))
}

/// The journal's file and where each of its lines stands that
/// names the quest of the ledger at `path` and follows the whole
/// numbered `number`, past those `laid`, in the order they stand:
/// none where the whole names no number, where a line past those
/// laid is passed over already, or where there is no journal.
fn seen_after(
    path: &Path,
    number: Option<u64>,
    laid: Laid,
) -> io::Result<Option<(Arc<fs::File>, Vec<Seen>)>> {
    let (Some(number), false) = (number, laid.doubt) else {
        return Ok(None);
    };
    let Some(quest) = path.file_stem().and_then(|quest| quest.to_str()) else {
        return Ok(None);
    };
    let mut read = read();
    let journal = beside(path);
    let known = read_on(&mut read, &journal).map_err(|error| unread(&journal, &error))?;
    let Some(known) = known else {
        return Ok(None);
    };
    let of_quest = known.lines.get(quest).into_iter().flatten();
    let seen: Vec<Seen> = of_quest
        .filter(|seen| seen.follows == number && seen.line > laid.lines)
        .copied()
        .collect();
    Ok(Some((Arc::clone(&known.file), seen)))
}

/// Whether the journal holds a line of the ledger at `path` that
/// follows the whole numbered `number` and that a read which `laid`
/// so far has yet to lay.
///
/// # Errors
///
/// When the journal can't be read.
pub(super) fn more(path: &Path, number: Option<u64>, laid: Laid) -> io::Result<bool> {
    let seen = seen_after(path, number, laid)?;
    Ok(seen.is_some_and(|(_, seen)| !seen.is_empty()))
}

/// The count and the text of each line the journal holds of the
/// ledger at `path` that follows the whole numbered `number`, past
/// those `laid`, in the order they stand.
///
/// # Errors
///
/// When the journal can't be read.
pub(super) fn after(
    path: &Path,
    number: Option<u64>,
    laid: Laid,
) -> io::Result<Vec<(u64, Vec<u8>)>> {
    let Some((file, seen)) = seen_after(path, number, laid)? else {
        return Ok(Vec::new());
    };
    let text = |seen: Seen| {
        let mut text = vec![0; seen.len];
        let read = file.read_exact_at(&mut text, seen.at);
        read.map_err(|error| unread(&beside(path), &error))?;
        Ok((seen.line, text))
    };
    seen.into_iter().map(text).collect()
}

/// What each line the journal holds of the ledger at `path` says
/// moved, with the number of the whole it follows, whatever whole
/// that is, in the order they stand: what is joined to a whole
/// that names no number ([`super::older`]). A line whose `moved`
/// doesn't read is none of them.
///
/// # Errors
///
/// When the journal can't be read.
pub(super) fn every(path: &Path) -> io::Result<Vec<(u64, Moved)>> {
    let Some(quest) = path.file_stem().and_then(|quest| quest.to_str()) else {
        return Ok(Vec::new());
    };
    let mut read = read();
    let journal = beside(path);
    let known = read_on(&mut read, &journal).map_err(|error| unread(&journal, &error))?;
    let Some(known) = known else {
        return Ok(Vec::new());
    };
    let mut every = Vec::new();
    for seen in known.lines.get(quest).into_iter().flatten() {
        let mut text = vec![0; seen.len];
        let read = known.file.read_exact_at(&mut text, seen.at);
        read.map_err(|error| unread(&journal, &error))?;
        if let Ok(held) = serde_json::from_slice::<Held>(&text) {
            every.push((seen.follows, held.moved));
        }
    }
    Ok(every)
}

/// Makes in `ledger` what each of `lines` says moved, each with its
/// count, on from what `laid` says was laid before, up to the first
/// whose count is more than one past the last laid or whose text
/// doesn't read as what moved: that one is passed over with each
/// after it, which `laid` says from then on. One whose count was
/// laid already is no line, to a read that laid the first of that
/// count just now as to one that laid it before.
pub(super) fn laid_on(lines: Vec<(u64, Vec<u8>)>, laid: &mut Laid, ledger: &mut Ledger) {
    for (count, text) in lines {
        if count <= laid.lines {
            continue;
        }
        let held = serde_json::from_slice::<Held>(&text).ok();
        let held = held.filter(|_| count == laid.lines + 1);
        if !held.is_some_and(|held| held.moved.laid_on(ledger)) {
            laid.doubt = true;
            return;
        }
        laid.lines = count;
        laid.bytes += u64::try_from(text.len()).unwrap_or(u64::MAX);
    }
}

/// `error`, which a read of the journal at `journal` failed by,
/// naming the journal, so the read of a ledger that fails by it
/// says which file it could not read.
fn unread(journal: &Path, error: &io::Error) -> io::Error {
    let said = format!(
        "the node's journal of its ledgers' lines, {}, can't be read: {error}",
        journal.display()
    );
    io::Error::new(error.kind(), said)
}

/// The line that says `moved` moved in the ledger at `path` after
/// its whole numbered `follows`, the `line`th to follow it, without
/// its newlines.
///
/// # Errors
///
/// When the ledger's path names no quest.
pub(super) fn line_of(path: &Path, follows: u64, line: u64, moved: &Moved) -> io::Result<Vec<u8>> {
    let quest = path.file_stem().and_then(|quest| quest.to_str());
    let quest = quest.ok_or_else(|| io::Error::other("a ledger's path names no hypha"))?;
    let written = Written {
        quest,
        follows,
        line,
        moved,
    };
    Ok(serde_json::to_vec(&written)?)
}

/// The lock of the journal at `journal`, held as `how` until it is
/// dropped.
///
/// # Errors
///
/// When the lock's file can't be opened or made, or held.
pub(super) fn locked(journal: &Path, how: FlockOperation) -> io::Result<fs::File> {
    let at = journal.with_extension("lock");
    let lock = (fs::OpenOptions::new().append(true).create(true)).open(at)?;
    rustix::fs::flock(&lock, how)?;
    Ok(lock)
}

/// Lays the link under the name of the file of lines of the ledger
/// at `path`, where nothing stands there.
fn linked(path: &Path) -> io::Result<()> {
    match std::os::unix::fs::symlink(NOWHERE, super::beside(path)) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => Err(error),
        _ => Ok(()),
    }
}

/// Adds `line`, made by [`line_of`], to the journal of the ledger
/// at `path`, whose quest's lock its caller holds, the first to
/// follow its whole where `first`; and turns the journal where that
/// took it past its bound.
///
/// # Errors
///
/// When the link can't be laid, the journal or its lock opened or
/// held, or the line written whole.
pub(super) fn add(path: &Path, first: bool, line: &[u8]) -> io::Result<()> {
    if first {
        linked(path)?;
    }
    let journal = beside(path);
    let mut text = Vec::with_capacity(line.len() + 2);
    text.push(b'\n');
    text.extend_from_slice(line);
    text.push(b'\n');
    let lock = locked(&journal, FlockOperation::LockShared)?;
    let mut file = (fs::OpenOptions::new().append(true).create(true)).open(&journal)?;
    // One write, which the system adds whole at the journal's end
    // or cuts short: never in two parts with another's between.
    if file.write(&text)? != text.len() {
        let cut = "a line was cut short as it was added to the journal";
        return Err(io::Error::new(io::ErrorKind::WriteZero, cut));
    }
    let len = file.metadata()?.len();
    drop(lock);
    // The line is kept by now. A turn that fails leaves the journal
    // as it stood, for the next keep that finds it past its bound.
    let _ = turn::turned_where_due(&journal, len);
    Ok(())
}

/// The journal's lines of the ledger at `path` that follow the
/// whole numbered `number` and that a read which `laid` so far
/// passed over, each with a newline after it.
///
/// # Errors
///
/// When the journal can't be read.
pub(super) fn passed_over(path: &Path, number: Option<u64>, laid: Laid) -> io::Result<Vec<u8>> {
    let unlaid = Laid {
        doubt: false,
        ..laid
    };
    let lines = after(path, number, unlaid)?.into_iter();
    Ok(lines
        .flat_map(|(_, text)| [text, vec![b'\n']].concat())
        .collect())
}

/// Where the journal of the ledger at `path` stands, there or not.
pub(super) fn beside(path: &Path) -> PathBuf {
    path.with_file_name(NAME)
}
