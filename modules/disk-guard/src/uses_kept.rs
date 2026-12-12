//! How what uses each source is kept for the next guard: whole in
//! `uses.json`, and beside it, in `uses.changed.jsonl`, what changed
//! since that whole was written, a line a save. The whole alone was
//! written at every save, after every pass and every five minutes: on
//! 11 December a workstation's was 8 MB, and came to two thirds of the
//! 1.5 GiB its guard wrote in eleven hours, nearly all of it entries
//! that hadn't changed.

use crate::replaced::Uses;
use crate::state;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// The file in the guard's state that keeps the whole.
pub const WHOLE: &str = "uses.json";

/// The file beside it that keeps what changed since the whole was
/// written.
pub const CHANGED: &str = "uses.changed.jsonl";

/// The longest a change waits to be written into the whole, in seconds.
/// A guard from before the changes were kept reads the whole alone, so
/// a machine rolled back to one forgets no more than this of what was
/// opened. What stops a build being dated by what was heard waits for
/// no line, and is in the whole at the next save: see
/// `Changed::distrusts`.
pub const WHOLE_EVERY: f64 = 6.0 * 3600.0;

/// The whole is written once the changes pass one part in this many of
/// its size: by then reading them again at a start costs what the whole
/// does, and the file would only grow.
const PART: u64 = 4;

/// The whole as it's written: what's kept of [`Uses`], which whole it
/// is, counted up at each one written, and when it was. A guard from
/// before the changes were kept reads past both and writes neither, so
/// the changes beside a whole it wrote name another and are left unread.
#[derive(Serialize)]
struct Numbered<'a> {
    #[serde(flatten)]
    uses: &'a Uses,
    whole: u64,
    written: f64,
}

#[derive(Default, Deserialize)]
struct NumberedKept {
    #[serde(flatten)]
    uses: Uses,
    #[serde(default)]
    whole: u64,
    #[serde(default)]
    written: f64,
}

/// The first line of the changes' file: which whole they were made
/// since.
#[derive(Serialize, Deserialize)]
struct Of {
    of: u64,
}

/// Each path whose moment changed, and nothing for one forgotten.
type Moments = BTreeMap<PathBuf, Option<f64>>;

/// Who is told what the keeping says: standard error, and in a case
/// whatever listens, so a line said once is held to the once.
struct Tells(Box<dyn Fn(&str) + Send>);

impl Tells {
    fn aloud() -> Self {
        Self(Box::new(|line| say!("disk-guard: {line}")))
    }

    fn say(&self, line: std::fmt::Arguments<'_>) {
        (self.0)(&line.to_string());
    }
}

impl std::fmt::Debug for Tells {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Tells")
    }
}

/// What changed between two saves, a line of the changes' file.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
struct Changed {
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        with = "crate::state::paths::keys"
    )]
    opened: Moments,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        with = "crate::state::paths::keys"
    )]
    watched: Moments,
    #[serde(
        default,
        skip_serializing_if = "BTreeMap::is_empty",
        with = "crate::state::paths::keys"
    )]
    scratch: Moments,
}

impl Changed {
    /// What `now` holds that `saved` doesn't, or holds otherwise, and
    /// what it no longer holds. Read of the two whole, not noted as each
    /// changes, so nothing that changes what's kept can be left out of
    /// what's saved.
    fn between(saved: &Uses, now: &Uses) -> Self {
        let mut watched = moved(&saved.watched, &now.watched);
        // A folder watched since what is no number was heard from
        // never. Skipped as an open is, the earlier date would stand
        // on disk, the trusting side: it is kept as forgotten.
        let never = now.watched.iter().filter(|(_, at)| !at.is_finite());
        let never = never.filter(|(dir, _)| saved.watched.contains_key(*dir));
        watched.extend(never.map(|(dir, _)| (dir.clone(), None)));
        Self {
            opened: moved(&saved.opened, &now.opened),
            watched,
            scratch: moved(&saved.scratch, &now.scratch),
        }
    }

    fn is_empty(&self) -> bool {
        self.opened.is_empty() && self.watched.is_empty() && self.scratch.is_empty()
    }

    /// Whether this takes a folder `saved` holds out of what's watched,
    /// or moves since when one was watched later: a guard gone deaf, a
    /// mark forgotten, events lost. Each stops a build being dated by
    /// opens heard before it. Kept as a line, a guard that reads the
    /// whole alone, one from before the changes were kept or one whose
    /// lines won't read, would trust the earlier date for as long as the
    /// line waited, and take as unused a build opened unheard. So such a
    /// change is written into the whole by the save that finds it, as
    /// every change was: the next, five minutes on at most while saves
    /// land. A line that says one, as a guard from before this rule
    /// could leave, owes the whole as it is read.
    fn distrusts(&self, saved: &Uses) -> bool {
        self.watched.iter().any(|(dir, at)| {
            saved
                .watched
                .get(dir)
                .is_some_and(|was| at.is_none_or(|at| at > *was))
        })
    }

    fn onto(self, uses: &mut Uses) {
        takes(&mut uses.opened, self.opened);
        takes(&mut uses.watched, self.watched);
        takes(&mut uses.scratch, self.scratch);
    }

    /// The line the changes' file takes, with the newline that ends it.
    fn line(&self) -> io::Result<Vec<u8>> {
        let mut line = serde_json::to_vec(self).map_err(io::Error::other)?;
        line.push(b'\n');
        Ok(line)
    }
}

/// The paths of `now` whose moment `saved` doesn't hold, and those of
/// `saved` that `now` lacks. Both are read in their one order, side by
/// side, since the lock on what hears the opens is held meanwhile.
fn moved(saved: &BTreeMap<PathBuf, f64>, now: &BTreeMap<PathBuf, f64>) -> Moments {
    let mut moved = Moments::new();
    let mut kept = saved.iter().peekable();
    for (path, at) in now {
        while let Some((gone, _)) = kept.next_if(|(earlier, _)| *earlier < path) {
            moved.insert(gone.clone(), None);
        }
        // By their bits, so a moment that is no number, which equals
        // nothing, isn't a change at every save.
        let same = kept
            .next_if(|(here, _)| *here == path)
            .is_some_and(|(_, was)| was.to_bits() == at.to_bits());
        // Nor is one ever kept: a line writes what is no number as
        // nothing, which reads back as the path forgotten.
        if !same && at.is_finite() {
            moved.insert(path.clone(), Some(*at));
        }
    }
    moved.extend(kept.map(|(gone, _)| (gone.clone(), None)));
    moved
}

fn takes(kept: &mut BTreeMap<PathBuf, f64>, moved: Moments) {
    for (path, at) in moved {
        match at {
            Some(at) => {
                kept.insert(path, at);
            }
            None => {
                kept.remove(&path);
            }
        }
    }
}

/// What a save wrote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saved {
    /// Not a byte, nothing having changed since the last.
    Nothing,
    /// A line of what changed.
    Changes,
    /// The whole, and the changes' file begun again.
    Whole,
}

/// What the two files hold, and where, for the guard that saves to them.
#[derive(Debug)]
pub struct Kept {
    whole: PathBuf,
    changed: PathBuf,
    /// What the two files say together.
    saved: Uses,
    /// The highest count either file names, so the next whole's is
    /// neither's: changes left behind by a write that failed halfway
    /// never name the whole written after them. That lapses at the
    /// last number, where the next whole is numbered one whatever the
    /// other file names: only files written by hand reach it.
    count: u64,
    /// Whether the next save writes the whole whatever changed: the
    /// changes' file isn't there to take a line, or can't be trusted
    /// to, or the last save failed and what it wrote is unknown.
    owed: bool,
    /// Whether the changes' file couldn't be begun after the last
    /// whole that landed: each change is written whole until it can be.
    refused: bool,
    /// Why, as that refusal was said, its end not yet said. Apart
    /// from `refused`, which a whole that doesn't land takes back so
    /// it is owed plainly: a refusal is one, and said once, through
    /// it, and again only where its reason is another.
    told: Option<String>,
    tells: Tells,
    whole_bytes: u64,
    /// The bytes of the lines of changes, less the first that names the
    /// whole.
    changed_bytes: u64,
    /// When the whole was written, in wall seconds.
    whole_at: f64,
}

/// What the changes' file gave as it was read.
struct Read {
    /// Whether every line read, of the whole beside it, and none was a
    /// change no line may wait with (`Changed::distrusts`).
    sound: bool,
    /// The whole it names, or zero where it names none.
    of: u64,
    bytes: u64,
}

/// Reads what uses each source as the last guard kept it in `state`, the
/// whole and each change since, and what the next save goes by.
/// Whatever won't read is said and left out, never a reason not to
/// start: what's kept is a head start, and what it lacks is dated by
/// its writes until it's heard again.
///
/// The changes are read first and the whole after. A command reads
/// beside a running guard, and where that guard writes a whole between
/// the two reads, this holds changes that name the whole before, left
/// unread, beside a whole that holds them. Read the other way it would
/// hold a whole short of every change since, with the changes beside
/// it naming another.
#[must_use]
pub fn read(state: &Path) -> (Uses, Kept) {
    read_between(state, Tells::aloud(), || ())
}

/// As `read`, telling `tells`, with `between` run after the changes
/// are read and before the whole is: where a running guard's whole
/// may land.
fn read_between(state: &Path, tells: Tells, between: impl FnOnce()) -> (Uses, Kept) {
    let whole = state.join(WHOLE);
    let changed = state.join(CHANGED);
    let lines = changes_kept(&changed, &tells);
    between();
    let kept: Option<NumberedKept> = match state::load(&whole) {
        Ok(kept) => kept,
        // One that can't be read starts afresh, as every head start
        // does, and the first save writes it anew.
        Err(error) => {
            tells.say(format_args!(
                "reading what uses each source, which starts afresh: {error}"
            ));
            None
        }
    };
    // A size that can't be read is taken as none, and the whole is
    // written at the next change: what it costs is one write.
    let whole_bytes = fs::metadata(&whole).map_or(0, |meta| meta.len());
    let found = kept.is_some();
    let kept = kept.unwrap_or_default();
    let mut uses = kept.uses;
    let none = Read {
        sound: false,
        of: 0,
        bytes: 0,
    };
    let read = lines.map_or(none, |text| changes(&text, kept.whole, &mut uses, &tells));
    let kept = Kept {
        whole,
        changed,
        saved: uses.clone(),
        count: kept.whole.max(read.of),
        owed: !found || !read.sound,
        refused: false,
        told: None,
        tells,
        whole_bytes,
        changed_bytes: read.bytes,
        whole_at: kept.written,
    };
    (uses, kept)
}

/// The changes' file at `path` as it stands, or none where there is
/// none or it can't be read, which is said.
fn changes_kept(path: &Path, tells: &Tells) -> Option<Vec<u8>> {
    match fs::read(path) {
        Ok(text) => Some(text),
        // None yet: a first start, or the whole is a guard's from
        // before the changes were kept. The first save begins one.
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => {
            tells.say(format_args!(
                "reading what changed of what uses each source: {error}"
            ));
            None
        }
    }
}

/// Brings `uses` up to what the changes in `text` say, where they were
/// made since the whole numbered `whole`.
fn changes(text: &[u8], whole: u64, uses: &mut Uses, tells: &Tells) -> Read {
    let unsound = |of| Read {
        sound: false,
        of,
        bytes: 0,
    };
    let mut lines = text.split(|byte| *byte == b'\n');
    // A first line that won't read names no whole, as zero does, which
    // no whole is numbered: the lines after it are left unread.
    let of = lines
        .next()
        .and_then(|line| serde_json::from_slice::<Of>(line).ok())
        .map_or(0, |of| of.of);
    if of != whole || of == 0 {
        // Changes that name a whole before the one kept were begun
        // before it landed: between a command's two reads beside a
        // running guard, or as a guard stopped or was refused before
        // it began them again. The whole holds them and nothing is
        // wrong, so nothing is said.
        if of == 0 || of > whole {
            tells.say(format_args!(
                "what changed of what uses each source names whole {of} and the whole \
                 kept is {whole}, zero being none that reads or names itself, so the \
                 changes are left unread"
            ));
        }
        return unsound(of);
    }
    let lines: Vec<&[u8]> = lines.filter(|line| !line.is_empty()).collect();
    let mut bytes = 0;
    let mut distrusts = false;
    for (index, line) in lines.iter().enumerate() {
        let Ok(changed) = serde_json::from_slice::<Changed>(line) else {
            // A line torn as the guard or the machine stopped is the
            // last, and whatever follows one that won't read was made
            // from it, so none after it is taken.
            tells.say(format_args!(
                "a line of what changed of what uses each source won't read, as one torn \
                 while it was written doesn't, so it and the {} after it are dropped",
                lines.len() - index - 1
            ));
            return unsound(of);
        };
        distrusts |= changed.distrusts(uses);
        changed.onto(uses);
        bytes += line.len() as u64 + 1;
    }
    // A file cut right before a line's newline reads whole, and a line
    // appended to it would join that one into a line that won't read,
    // taking every line after it at the next start. So the whole is
    // owed, which begins the file again.
    let ended = text.last() == Some(&b'\n');
    if !ended {
        tells.say(format_args!(
            "what changed of what uses each source ends without its newline, as a file \
             cut while it was written does, so the whole is written next"
        ));
    }
    // Said as every other read that owes the whole is, so the log
    // shows an earlier guard's line was found and closed.
    if distrusts {
        tells.say(format_args!(
            "a line of what changed of what uses each source stops a folder counting \
             as watched, or as watched since as early, as a guard from before that \
             rule could leave, so the whole is written next"
        ));
    }
    Read {
        sound: ended && !distrusts,
        of,
        bytes,
    }
}

impl Kept {
    /// Saves what changed in `uses` since the last save, at the wall
    /// time `wall`: nothing where nothing did, a line of the changes, or
    /// the whole where the changes have grown to a part of it, the
    /// oldest has waited [`WHOLE_EVERY`], the change is one no line may
    /// wait with, or the whole is owed. The lock is held to read what
    /// changed and let go before anything is written, so whatever hears
    /// the opens never waits on the disk.
    ///
    /// # Errors
    ///
    /// When a file can't be written. The whole is owed then, since how
    /// much of a line landed is unknown.
    pub fn save(&mut self, uses: &Mutex<Uses>, wall: f64) -> io::Result<Saved> {
        let changed = {
            let uses = uses.lock().unwrap_or_else(PoisonError::into_inner);
            Changed::between(&self.saved, &uses)
        };
        // A clock set back waits out no step: the whole is written
        // rather than a line wait as much longer as the clock went.
        let late = wall < self.whole_at || wall - self.whole_at >= WHOLE_EVERY;
        let waited = self.changed_bytes > 0 && late;
        // Owed with the changes' file refused, the whole that landed
        // holds everything, so only a change writes it again.
        let owed = self.owed && !self.refused;
        if changed.is_empty() && !owed && !waited {
            return Ok(Saved::Nothing);
        }
        let whole = self.owed || waited || changed.distrusts(&self.saved);
        self.owed = true;
        // A line is made only where one may be kept.
        let line = if whole { None } else { Some(changed.line()?) };
        let line =
            line.filter(|line| (self.changed_bytes + line.len() as u64) * PART <= self.whole_bytes);
        changed.onto(&mut self.saved);
        let Some(line) = line else {
            self.writes_whole(wall)?;
            return Ok(Saved::Whole);
        };
        self.appends(&line)?;
        self.owed = false;
        Ok(Saved::Changes)
    }

    /// Writes the whole under the next count, then begins the changes'
    /// file again, naming it. A guard stopped between the two leaves
    /// changes that name the whole before, which the next guard leaves
    /// unread: the whole holds them. So where the changes' file can't
    /// be begun nothing is lost, and that is said, once, rather than
    /// failed: a save that fails is tried again at the next step, which
    /// would write the whole every few seconds, and holds back what is
    /// saved after it. The whole stays owed, so each change is written
    /// whole, as every save was before the changes were kept. A whole
    /// that doesn't land is owed plainly, the changes' file refused or
    /// not: taken as refused still, the step after wrote nothing, as
    /// if the whole before held what this one was to. The refusal's
    /// end is said once too, or nothing would say when megabytes
    /// stopped being written at each change; what was said is kept
    /// apart, so a whole that doesn't land between the two neither
    /// says the refusal again nor leaves its end unsaid. Both are
    /// said within one guard's life: nothing on disk carries what
    /// was said, so a guard started while a refusal lasts says it
    /// again, and one started after its end says nothing of it.
    fn writes_whole(&mut self, wall: f64) -> io::Result<()> {
        // A count at its last number, as only a file written by hand
        // names, begins again at one: zero is the number that means
        // none, and lines naming it are left unread.
        self.count = self.count.checked_add(1).unwrap_or(1);
        let whole = Numbered {
            uses: &self.saved,
            whole: self.count,
            written: wall,
        };
        self.refused = false;
        state::save(&self.whole, &whole)?;
        // A size that can't be read is taken as none, and the whole is
        // written at the next change: what it costs is one write.
        self.whole_bytes = fs::metadata(&self.whole).map_or(0, |meta| meta.len());
        self.changed_bytes = 0;
        self.whole_at = wall;
        let begun = self.begins().map_err(|error| error.to_string());
        match (&begun, &self.told) {
            (Err(error), told) if told.as_ref() != Some(error) => self.tells.say(format_args!(
                "beginning what changed of what uses each source again: {error}; each \
                 change is written whole until it can be"
            )),
            (Ok(()), Some(_)) => self.tells.say(format_args!(
                "what changed of what uses each source is begun again, and each change \
                 is kept as a line once more"
            )),
            _ => {}
        }
        self.refused = begun.is_err();
        self.told = begun.err();
        self.owed = self.refused;
        Ok(())
    }

    /// Begins the changes' file again, naming the whole just written:
    /// made beside it and renamed over the name, so a stop finds the
    /// lines before or this first line, never a file cut between.
    fn begins(&self) -> io::Result<()> {
        let mut first = serde_json::to_vec(&Of { of: self.count }).map_err(io::Error::other)?;
        first.push(b'\n');
        state::save_text(&self.changed, &first)
    }

    /// Appends `line` to the changes' file and flushes it to disk, as
    /// the whole was at every save. Never made here: one that isn't
    /// there names no whole, so the line would be left unread.
    fn appends(&mut self, line: &[u8]) -> io::Result<()> {
        let mut file = fs::OpenOptions::new().append(true).open(&self.changed)?;
        file.write_all(line)?;
        file.sync_data()?;
        self.changed_bytes += line.len() as u64;
        Ok(())
    }
}

#[cfg(test)]
mod tests;
