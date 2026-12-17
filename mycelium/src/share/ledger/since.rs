//! What moved of a ledger since it was last written whole, kept as
//! lines in a file beside it.
//!
//! A large quest's ledger runs to megabytes, and a file taken moves a
//! few hundred bytes of it: written whole at each change, a ledger of
//! 15 MB costs its disk 15 MB for each mark set in it. So a keep
//! writes what moved, as one line added to `<QUEST>.since` beside
//! `<QUEST>.json`, under the quest's lock, and the ledger is written
//! whole only where a line can't hold the change.
//!
//! A whole names itself by its first key, `whole`, a number made anew
//! at each whole write. The file of lines opens with the number of
//! the whole it follows, `{"follows":N}`, and each line after holds,
//! for each of the ledger's maps, each key that moved with what it
//! now holds, or `null` where it went ([`Moved`]). A read takes the
//! whole and then each line of a file that follows it, and a process
//! that read the ledger before reads only the lines added since
//! ([`read_on`]).
//!
//! The ledger is written whole, under a new number, and its lines
//! taken away ([`written_whole`]): where it has no whole yet, or one
//! that names no number, or one that names a file its journey and
//! forgotten deletions stand in, so that the whole written names
//! none; where the folders of its scratch that are shared moved,
//! which a program that reads the whole alone counts on, or its
//! journey, the machines carrying its README alone, or
//! what it waits on or ended by; where a machine is first named as
//! holding some of the quest or as having changed a file of its
//! record or of its scratch, which such a program tells machines by
//! ([`names_anew`]); where the lines would pass the larger of half
//! the whole's bytes and [`LINES_AT_LEAST`]; where the file of lines
//! follows another whole or ends short of a line's end, as a machine
//! that stopped mid-write leaves it; and where the disk holds
//! anything but what this process last found there. So a write is
//! whole wherever a line is in doubt.
//!
//! Lines that follow another whole are passed over. Where the whole
//! that stands names a number, it was written after them and holds
//! what they held. Where it names none, a mycelium that reads no
//! lines wrote it, from the whole before without them: what they
//! held is lost, and the log says so once a whole ([`passed::over`]).
//! A last line with no end is passed over too: it was never whole on
//! the disk, so nothing counted on it. And a whole line that doesn't
//! read as what moved is passed over with every line after it, since
//! each line is what moved from the ledger the lines before it made;
//! the next keep writes the whole, and the file they stand in is
//! kept, one a quest, for a hand to read ([`passed::set_aside`]).
//!
//! A reader holds no lock. It reads no further into the file of lines
//! than its length as the read began, and takes nothing from it once
//! the whole it read has been written again ([`standing`]), so what
//! it hands back is the ledger as one write left it.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, Read as _, Seek as _, SeekFrom, Write as _};
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::super::clones::Clone as Cloned;
use super::super::landed::Landed;
use super::super::settle::State;
use super::super::version::Version;
use super::part::{Columns, Part};
use super::stamp::Stamp;
use super::{Entry, Ledger};

mod passed;

/// The bytes of lines a ledger keeps at the least before it is
/// written whole for their size, however small its whole.
const LINES_AT_LEAST: u64 = 64 * 1024;

/// What moved under each key of one of a ledger's maps: what the key
/// now holds, or nothing where it went.
type Keys<V> = BTreeMap<String, Option<V>>;

/// What moved in a map of a ledger kept by machine and then by key:
/// each key that moved under a machine, or nothing where the machine
/// went whole.
type Deep<V> = BTreeMap<String, Option<Keys<V>>>;

/// The first line of a file of lines: the number of the whole they
/// follow.
#[derive(Serialize, Deserialize)]
struct Opens {
    follows: u64,
}

/// The number a whole names itself by, read from wherever it stands
/// in one.
#[derive(Deserialize)]
struct Named {
    #[serde(default)]
    whole: Option<u64>,
}

/// A ledger as its whole is written: its number first, then each of
/// its own keys.
#[derive(Serialize)]
struct Numbered<'a> {
    whole: u64,
    #[serde(flatten)]
    ledger: &'a Ledger,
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
}

/// What moved from the map `was` to the map `is`.
fn moved<V: Clone + PartialEq>(was: &BTreeMap<String, V>, is: &BTreeMap<String, V>) -> Keys<V> {
    let mut moved = Keys::new();
    for (key, held) in is {
        if was.get(key) != Some(held) {
            moved.insert(key.clone(), Some(held.clone()));
        }
    }
    for key in was.keys() {
        if !is.contains_key(key) {
            moved.insert(key.clone(), None);
        }
    }
    moved
}

/// What moved from `was` to `is`, each kept by machine and then by
/// key. A machine that `was` never held is named even holding
/// nothing, since a ledger tells one so kept from one it never heard.
fn moved_deep<V: Clone + PartialEq>(was: &Columns<V>, is: &Columns<V>) -> Deep<V> {
    let mut deep = Deep::new();
    let none = BTreeMap::new();
    for (machine, held) in is {
        let before = was.get(machine);
        let within = moved(before.unwrap_or(&none), held);
        if before.is_none() || !within.is_empty() {
            deep.insert(machine.clone(), Some(within));
        }
    }
    for machine in was.keys() {
        if !is.contains_key(machine) {
            deep.insert(machine.clone(), None);
        }
    }
    deep
}

/// Makes in `map` what `moved` says moved in it.
fn lay<V>(map: &mut BTreeMap<String, V>, moved: Keys<V>) {
    for (key, held) in moved {
        if let Some(held) = held {
            map.insert(key, held);
        } else {
            map.remove(&key);
        }
    }
}

/// Makes in `part` what `moved` says moved in it: one that nothing
/// moved in is left the part of every ledger that holds it.
fn lay_part<V: Clone>(part: &mut Part<BTreeMap<String, V>>, moved: Keys<V>) {
    if !moved.is_empty() {
        lay(part, moved);
    }
}

/// Makes in `map`, kept by machine and then by key, what `moved`
/// says moved in it.
fn lay_deep<V: Clone>(map: &mut Columns<V>, moved: Deep<V>) {
    for (machine, keys) in moved {
        if let Some(keys) = keys {
            lay(map.entry(machine).or_default(), keys);
        } else {
            map.remove(&machine);
        }
    }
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
            files: moved(&was.files, &is.files),
            clones: moved(&was.clones, &is.clones),
            theirs: moved_deep(&was.theirs, &is.theirs),
            forgotten: moved(&was.forgotten, &is.forgotten),
            away: moved(&was.away, &is.away),
            read: moved_deep(&was.read, &is.read),
            held_by: moved_deep(&was.held_by, &is.held_by),
            cut_by: moved_deep(&was.cut_by, &is.cut_by),
            sent: moved_deep(&was.sent, &is.sent),
            written: moved_deep(&was.written, &is.written),
            landed: moved(&was.landed, &is.landed),
            weighed: moved(&was.weighed, &is.weighed),
            by_workers: moved(&was.by_workers, &is.by_workers),
        })
    }

    /// Makes in `ledger` what this line says moved.
    fn laid_on(self, ledger: &mut Ledger) {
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
/// `path`, or nothing where it has none.
fn lines_at(path: &Path) -> io::Result<Option<(u64, u64)>> {
    match fs::metadata(beside(path)) {
        Ok(found) => Ok(Some((found.ino(), found.len()))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// Whether the whole at `path` is still the one stamped `json`.
fn standing(path: &Path, json: &Stamp) -> bool {
    fs::metadata(path).is_ok_and(|now| Stamp::of(&now) == *json)
}

/// The number a whole's `text` names itself by, or nothing where it
/// names none, as one written by a mycelium that keeps no lines.
pub(super) fn number_of(text: &[u8]) -> Option<u64> {
    // As this build writes it, the number is the whole's first key,
    // and is read with no pass over the rest; a whole a hand or a
    // tool wrote again may name it anywhere.
    if let Some(rest) = text.strip_prefix(br#"{"whole":"#) {
        let digits = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
        return std::str::from_utf8(rest.get(..digits)?).ok()?.parse().ok();
    }
    let named: Option<Named> = serde_json::from_slice(text).ok();
    named.and_then(|named| named.whole)
}

/// A number for a whole written now, which no whole before it had:
/// the clock's, or one past `before` where the clock stands behind.
fn number_anew(before: Option<u64>) -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let now = now.map_or(0, |since| {
        u64::try_from(since.as_nanos()).unwrap_or(u64::MAX)
    });
    now.max(before.map_or(1, |before| before.saturating_add(1)))
}

/// Whether the ledger at `path`, whose whole is stamped `json`, has
/// the lines this process last found beside it, and none since.
pub(super) fn stands(path: &Path, json: &Stamp) -> bool {
    let known = (stood().get(path))
        .filter(|known| known.json == *json)
        .and_then(|known| known.lines)
        .map(|lines| (lines.inode, lines.len));
    lines_at(path).is_ok_and(|now| now == known)
}

/// The inode and length of the file of lines of the ledger at
/// `path`, with its bytes from `from` to that length and no further,
/// or nothing where it has none.
fn text_from(path: &Path, from: u64) -> io::Result<Option<(u64, u64, Vec<u8>)>> {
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
        match serde_json::from_slice::<Moved>(line) {
            Ok(moved) => moved.laid_on(ledger),
            Err(_) => return Some((at, 1 + lines.count())),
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
/// of the same whole that goes as far into its lines, that one is
/// answered and kept, since a read holds no lock and may end after
/// a later one. One of a whole written again meanwhile is answered
/// and kept by none. What is kept as read under the same whole is
/// older than `read`, and is let go.
fn kept_read(path: &Path, read: Stood) -> Arc<Ledger> {
    let mut stood = stood();
    if let Some(known) = stood.get(path)
        && known.json == read.json
        && covers(known.lines, read.lines)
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
/// `parted`, with each line that follows it made in it. `None`
/// where the whole was written again while its lines were read, so
/// the two may be of different writes.
///
/// # Errors
///
/// When the file of lines can't be read.
pub(super) fn joined(
    path: &Path,
    json: &Stamp,
    (number, parted): (Option<u64>, bool),
    mut ledger: Ledger,
) -> io::Result<Option<Arc<Ledger>>> {
    let read = |lines, ledger| Stood {
        json: *json,
        number,
        parted,
        lines,
        ledger: Arc::new(ledger),
    };
    let Some((inode, len, text)) = text_from(path, 0)? else {
        return Ok(Some(kept_read(path, read(None, ledger))));
    };
    if !standing(path, json) {
        return Ok(None);
    }
    let (lines, mut whole_to) = whole_lines(&text);
    let mut lines = lines.into_iter();
    let first = lines.next().map(|(_, first)| first);
    // With no whole line yet, its first is still to come: it follows
    // whatever a later read finds it to.
    let follows = follows_whole(first, number) || (first.is_none() && number.is_some());
    let mut aside = 0;
    if follows {
        if let Some((at, passed)) = laid(lines, &mut ledger) {
            (whole_to, aside) = (at, passed);
        }
    } else if number.is_none() {
        passed::over(path, json, lines.count());
    } else if first.is_some_and(|first| serde_json::from_slice::<Opens>(first).is_err()) {
        // Which whole they follow can't be told, so none is known
        // to hold them.
        (whole_to, aside) = (0, 1 + lines.count());
    }
    let lines = Lines {
        inode,
        len,
        whole_to,
        follows,
        aside,
    };
    Ok(Some(kept_read(path, read(Some(lines), ledger))))
}

/// The ledger at `path`, whose whole stands at `json` as this
/// process last found it, read from what that read made and the
/// lines added since alone. `None` where this process found no such
/// whole, or its lines are not the ones it found grown: the ledger
/// is then read whole.
///
/// # Errors
///
/// As [`joined`].
pub(super) fn read_on(path: &Path, json: &Stamp) -> io::Result<Option<Arc<Ledger>>> {
    let known = (stood().get(path))
        .filter(|known| known.json == *json)
        .map(|known| {
            (
                known.number,
                known.parted,
                known.lines,
                Arc::clone(&known.ledger),
            )
        });
    let Some((number, parted, before, base)) = known else {
        return Ok(None);
    };
    let from = match before {
        Some(lines) if !lines.follows => return Ok(None),
        Some(lines) => lines.whole_to,
        None => 0,
    };
    let Some((inode, len, text)) = text_from(path, from)? else {
        return Ok(before.is_none().then_some(base));
    };
    match before {
        Some(lines) if lines.inode != inode || lines.len > len => return Ok(None),
        Some(lines) if lines.len == len => return Ok(Some(base)),
        _ => {}
    }
    if !standing(path, json) {
        return Ok(None);
    }
    let (lines, taken) = whole_lines(&text);
    let mut lines = lines.into_iter();
    if from == 0 && !lines.as_slice().is_empty() {
        let first = lines.next().map(|(_, first)| first);
        if !follows_whole(first, number) {
            return Ok(None);
        }
    }
    let mut ledger = Ledger::clone(&base);
    let (whole_to, aside) = match laid(lines, &mut ledger) {
        Some((at, passed)) => (from + at, passed),
        None => (from + taken, 0),
    };
    let lines = Lines {
        inode,
        len,
        whole_to,
        follows: number.is_some(),
        aside,
    };
    let read = Stood {
        json: *json,
        number,
        parted,
        lines: Some(lines),
        ledger: Arc::new(ledger),
    };
    Ok(Some(kept_read(path, read)))
}

/// Writes `ledger` to `path`, whose lock its caller holds, as a line
/// of what moved in it since the disk's, where a line holds that
/// ([`kept_as_line`]), and whole where none does ([`written_whole`]);
/// and keeps it as read, so the next hold need not read what was
/// written. Nothing of it is held back unwritten after
/// ([`super::Held::keep_soon`]).
pub(super) fn keep(path: &Path, ledger: Arc<Ledger>) -> io::Result<()> {
    #[cfg(test)]
    super::KEPT.with(|kept| kept.set(kept.get() + 1));
    if !kept_as_line(path, &ledger)? {
        written_whole(path, &ledger)?;
    }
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

/// Adds to the lines of the ledger at `path`, whose lock its caller
/// holds, what moved from the ledger the disk holds to `ledger`, and
/// answers whether the disk now holds `ledger`: not where the ledger
/// is to be written whole (this file's own note says each such).
/// Where nothing moved, nothing is written.
fn kept_as_line(path: &Path, ledger: &Arc<Ledger>) -> io::Result<bool> {
    let mut stood = stood();
    let (Some(known), Ok(whole)) = (stood.get_mut(path), fs::metadata(path)) else {
        return Ok(false);
    };
    let found = known.lines.map(|lines| (lines.inode, lines.len));
    let as_found = Stamp::of(&whole) == known.json && lines_at(path)? == found;
    let sound = !known.parted
        && (known.lines).is_none_or(|lines| lines.follows && lines.whole_to == lines.len);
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
        let mut text = Vec::new();
        if known.lines.is_none() {
            serde_json::to_writer(&mut text, &Opens { follows: number })?;
            text.push(b'\n');
        }
        serde_json::to_writer(&mut text, &moved)?;
        text.push(b'\n');
        let held = known.lines.map_or(0, |lines| lines.len);
        let added = u64::try_from(text.len()).unwrap_or(u64::MAX);
        if held.saturating_add(added) > (whole.len() / 2).max(LINES_AT_LEAST) {
            return Ok(false);
        }
        let mut file = fs::OpenOptions::new()
            .append(true)
            .create_new(known.lines.is_none())
            .open(beside(path))?;
        file.write_all(&text)?;
        let after = file.metadata()?;
        known.lines = Some(Lines {
            inode: after.ino(),
            len: after.len(),
            whole_to: after.len(),
            follows: true,
            aside: 0,
        });
    }
    known.ledger = Arc::clone(ledger);
    Ok(true)
}

/// Writes `ledger` whole to `path`, whose lock its caller holds,
/// under a number no whole before it had, by rename so no reader
/// sees half of it, and takes its lines away: the whole holds what
/// they held. Lines that can't be taken away follow another whole
/// from then on, and are passed over.
fn written_whole(path: &Path, ledger: &Arc<Ledger>) -> io::Result<()> {
    let found = (stood().get(path)).map_or((None, None), |known| (known.number, known.lines));
    let (before, passed) = (found.0, found.1.filter(|lines| lines.aside > 0));
    let whole = number_anew(before);
    let staged = path.with_extension("json.mycelium.tmp");
    let text = serde_json::to_vec(&Numbered {
        whole,
        ledger: ledger.as_ref(),
    })?;
    fs::write(&staged, text)?;
    fs::rename(staged, path)?;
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
    // Read after the rename, which moves a file's change time.
    match fs::metadata(path) {
        Ok(found) => {
            let written = Stood {
                json: Stamp::of(&found),
                number: Some(whole),
                parted: false,
                lines: left,
                ledger: Arc::clone(ledger),
            };
            stood().insert(path.to_owned(), written);
        }
        Err(_) => {
            stood().remove(path);
        }
    }
    Ok(())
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
}
