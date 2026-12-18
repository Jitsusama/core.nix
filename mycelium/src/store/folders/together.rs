//! What moved in the claims folder since each record there was last
//! written whole, held by the node's own store and written together
//! in one file.
//!
//! Each link keeps its machine's marks, its tally, its record and
//! what it holds back each minute, and a store that writes each
//! whole makes five files anew a machine a minute. A drive pays for
//! each file written out far more than for its bytes. On a
//! filesystem made as one laptop's is and kept busy with other small
//! files, 33 machines' five files a minute cost the drive 2 to 3 MiB
//! a minute, and one file of 200 KiB remade twice a minute 0.3 to
//! 0.4, measured in a machine made for it. So a
//! store told to ([`Folders::writing_together`]) holds what each of
//! those records now says in memory and writes all of it out
//! together, in [`TOGETHER`], at its next call once the oldest word
//! it holds unwritten is [`UNWRITTEN_FOR`] old. A store with nothing
//! unwritten writes nothing.
//!
//! The file names each record by its file's name and says of it the
//! whole it follows, by the hash of that whole's bytes, how many of
//! those bytes stand, and the text read after them ([`Since`]). The
//! records stay whole on the disk and say everything, so a build
//! that knows no such file reads them alone, as they were last
//! written whole, and a whole another hand wrote has the file's word
//! of it passed over.
//!
//! The store that writes the file reads its own memory and is never
//! behind. Any other reads the file where its stamp moved, and so
//! reads these records late by up to [`UNWRITTEN_FOR`] and the wait
//! for the node's next call of its store, and a node killed leaves
//! them as the file last said them: older, and what a link does
//! again over them it would do after any stop.
//!
//! What is said of a machine's records is said only while this
//! store holds the machine's claim ([`Folders::under_claim`]): of any
//! other machine it writes each record whole at each keep, since a
//! link apart may hold that claim and write them. As the claim is
//! taken and as it
//! is let go each of its records is written whole as it now says
//! and nothing is held of it after ([`Folders::settle`]): so a
//! link apart that claims the machine next, and a build that knows
//! no such file started after a node that stopped in order, read
//! records that say everything. The file waits its turn through a
//! claim let go ([`super::let_go`]): a word it holds of a record
//! written whole since follows another whole than the one that
//! lies there, and every reader passes such a word over. A node
//! that starts holds what the file says as its own word until each
//! claim is taken, and writes nothing until then.
//!
//! Every word the file holds is written again each time it is
//! written, so the file costs what it holds and not what moved. It
//! is held to [`HOLDS`]: past that, once it is written, the records
//! of what is held back that it says most of are written whole, most
//! first and each alone, until what it will say next is within it
//! ([`Folders::hold_to_bound`]).

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::io::Read as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::held_pair::HELD;
use super::{
    Change, Folders, HELD_LONG, SAID, alters, plain_at, read_plain, safe, write_staged, write_whole,
};
use crate::store::held_back::since;

mod let_go;

/// The file of the claims folder that holds what moved.
pub(super) const TOGETHER: &str = "moved.together";

/// How long a word may stand unwritten before the store's next call
/// writes all that is unwritten out. A link keeps its machine's
/// records each minute, so each minute holds one word of every
/// machine linked, and the file is paid for whole at each write: a
/// wait as long as a keep writes each minute's words once, and one
/// half as long would write the file twice a minute for them.
const UNWRITTEN_FOR: Duration = Duration::from_secs(60);

/// The longest file read, in bytes: many times what a thousand
/// machines' five records come to, each said within its bound.
const TOGETHER_AT_MOST: u64 = 64 * 1024 * 1024;

/// The most bytes the file says before the records it says most of
/// are written whole. On one node with 35 machines linked their
/// marks, tallies and measures came to 150 kB of it, which no whole
/// takes out, and a record of what is older than the hour to 46 kB
/// whole: held to half this, the file left so little room for what
/// is held back that fifteen such pairs were written whole a
/// minute, 0.9 MB where the file itself cost 0.2.
const HOLDS: usize = 384 * 1024;

/// The least a record's word comes to before the record is written
/// whole to take it out of the file. A file made anew cost the drive
/// some 8 KiB past its bytes, measured in a machine made for it: so
/// this much said costs in a few writes of the file what its whole
/// costs once.
const WORTH: usize = 2 * 1024;

/// What the name of a link's mark ends with, and its tally's.
const SMALL: [&str; 2] = [".linked", ".sent"];

#[cfg(test)]
thread_local! {
    /// How long a test has its own thread leave a word unwritten
    /// ([`unwritten_for_here`]).
    static UNWRITTEN_FOR_HERE: std::cell::Cell<Option<Duration>> =
        const { std::cell::Cell::new(None) };
}

/// Has the thread that calls it leave a word unwritten for `wait`
/// and no longer, so a test of that wait ends in a moment.
#[cfg(test)]
pub(crate) fn unwritten_for_here(wait: Duration) {
    UNWRITTEN_FOR_HERE.set(Some(wait));
}

#[cfg(test)]
thread_local! {
    /// The bound a test has its own thread hold the file to
    /// ([`holds_here`]).
    static HOLDS_HERE: std::cell::Cell<Option<usize>> =
        const { std::cell::Cell::new(None) };
}

/// Has the thread that calls it hold the file to `most` bytes, so a
/// test of that bound needs no file as large as a node's.
#[cfg(test)]
pub(crate) fn holds_here(most: usize) {
    HOLDS_HERE.set(Some(most));
}

/// The most bytes this thread has the file hold: [`HOLDS`].
#[cfg(not(test))]
const fn holds() -> usize {
    HOLDS
}

/// The most bytes this thread has the file hold: [`HOLDS`], but what
/// a test asked of its own thread.
#[cfg(test)]
fn holds() -> usize {
    HOLDS_HERE.get().unwrap_or(HOLDS)
}

/// How long this thread leaves a word unwritten: [`UNWRITTEN_FOR`].
#[cfg(not(test))]
const fn unwritten_for() -> Duration {
    UNWRITTEN_FOR
}

/// How long this thread leaves a word unwritten: [`UNWRITTEN_FOR`],
/// but what a test asked of its own thread.
#[cfg(test)]
fn unwritten_for() -> Duration {
    UNWRITTEN_FOR_HERE.get().unwrap_or(UNWRITTEN_FOR)
}

#[cfg(test)]
thread_local! {
    /// How much older than the clock says a test has its own thread
    /// read an unwritten word ([`older_here`]).
    static OLDER_HERE: std::cell::Cell<Duration> =
        const { std::cell::Cell::new(Duration::ZERO) };
}

/// Has the thread that calls it read each unwritten word as `by`
/// older than the clock says, so a test of how long a word waits
/// waits for nothing itself.
#[cfg(test)]
pub(crate) fn older_here(by: Duration) {
    OLDER_HERE.set(by);
}

/// How much older than the clock says this thread reads an unwritten
/// word: no older.
#[cfg(not(test))]
const fn older() -> Duration {
    Duration::ZERO
}

/// How much older than the clock says this thread reads an unwritten
/// word: what a test asked of its own thread.
#[cfg(test)]
fn older() -> Duration {
    OLDER_HERE.get()
}

/// The name a whole of these bytes goes by in what follows it.
pub(super) fn named(whole: &[u8]) -> String {
    blake3::hash(whole).to_hex().to_string()
}

/// What a record says since it was written whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Since {
    /// The whole it follows, by the hash of its bytes.
    pub(super) follows: String,
    /// How many of the whole's bytes stand before `is`: none where
    /// `is` is read in the place of all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) keeps: Option<usize>,
    /// The text read after the bytes that stand, or, of a record
    /// kept by what moved in it, what moved.
    pub(super) is: String,
}

impl Since {
    /// The bytes of the record `whole` is written as, as it now
    /// says: none where this follows another whole or keeps more of
    /// it than it holds.
    pub(super) fn over(&self, whole: &[u8]) -> Option<Vec<u8>> {
        let kept = whole.get(..self.keeps.unwrap_or(0))?;
        (self.follows == named(whole)).then(|| [kept, self.is.as_bytes()].concat())
    }
}

/// What tells the file from another without reading it: its device,
/// inode, length and when it was last written.
type Stamp = (u64, u64, u64, i64, i64);

/// What is held of the file.
#[derive(Debug, Default)]
struct Held {
    /// Whether this store writes the file: then `said` is its own
    /// word, and it never reads the file after it began.
    writes: bool,
    /// What each record says since its whole, by its file's name,
    /// with a number no other word held here bore.
    said: BTreeMap<String, (u64, Since)>,
    /// The last number given.
    numbered: u64,
    /// Since when the oldest word unwritten has stood so.
    unwritten: Option<Instant>,
    /// The whole each word follows in the file as this store last
    /// wrote it, or found it as it began, by the record's name.
    filed: BTreeMap<String, String>,
    /// The stamp of the file `said` was read from, where this store
    /// only reads it.
    read: Option<Stamp>,
}

impl Held {
    /// Holds `said` as what the file says, each word under a number
    /// of its own.
    fn take(&mut self, said: BTreeMap<String, Since>) {
        let mut numbered = self.numbered;
        let said = said.into_iter().map(|(file, since)| {
            numbered += 1;
            (file, (numbered, since))
        });
        self.said = said.collect();
        self.numbered = numbered;
    }
}

/// What moved in a claims folder since each record was written
/// whole, as one store and its clones hold it.
#[derive(Debug)]
pub(super) struct Together {
    /// Where the file lies.
    path: PathBuf,
    held: Mutex<Held>,
    /// Held by whoever writes records or the file out, so one does
    /// at a time and each writes what the one before it left.
    writing: Mutex<()>,
}

/// Whether `file` is the name of a record that may be said of since
/// its whole: a machine's name ([`safe`]) before one of the five
/// endings. The file is held to naming these alone, so what it says
/// is laid on no path but a record's.
fn record(file: &str) -> bool {
    let endings = [HELD_LONG, HELD, SAID].into_iter().chain(SMALL);
    let mut stems = endings.filter_map(|ending| file.strip_suffix(ending));
    stems.any(|stem| safe(stem).is_ok())
}

/// What the file at `path` says of each record, and nothing where
/// none lies there. It fails where what lies there can't be read as
/// a plain file, is longer than [`TOGETHER_AT_MOST`] or doesn't
/// parse.
fn read(path: &Path) -> io::Result<BTreeMap<String, Since>> {
    let file = match plain_at(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(BTreeMap::new()),
        Err(error) => return Err(error),
    };
    if file.metadata()?.len() > TOGETHER_AT_MOST {
        return Err(io::Error::other("it is longer than is read"));
    }
    let mut text = Vec::new();
    file.take(TOGETHER_AT_MOST).read_to_end(&mut text)?;
    let mut said: BTreeMap<String, Since> = serde_json::from_slice(&text)?;
    said.retain(|file, _| record(file));
    Ok(said)
}

/// The stamp of the file at `path`, none where none lies there.
fn stamp(path: &Path) -> Option<Stamp> {
    let found = fs::metadata(path).ok()?;
    let (seconds, nanos) = (found.mtime(), found.mtime_nsec());
    Some((found.dev(), found.ino(), found.len(), seconds, nanos))
}

impl Together {
    /// What moved in `claims`, held by a store that only reads it
    /// until it is told to write it ([`Self::begin`]).
    pub(super) fn of(claims: &Path) -> Self {
        Self {
            path: claims.join(TOGETHER),
            held: Mutex::default(),
            writing: Mutex::default(),
        }
    }

    /// Holds off every other writer of the records and the file
    /// until what this answers is let go.
    pub(super) fn alone(&self) -> MutexGuard<'_, ()> {
        // Nothing is held under it but the turn itself.
        self.writing.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What is held, read from the file anew where this store only
    /// reads it and the file's stamp moved.
    fn held(&self) -> MutexGuard<'_, Held> {
        // Each change is whole: a word put, taken or all replaced.
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if !held.writes {
            let found = stamp(&self.path);
            if found != held.read {
                // One that can't be read says nothing, as one that
                // isn't there: the records beside it say everything
                // it could, older and never wrong.
                held.take(read(&self.path).unwrap_or_default());
                held.read = found;
            }
        }
        held
    }

    /// Whether this store writes the file.
    pub(super) fn writes(&self) -> bool {
        self.held().writes
    }

    /// Has this store write the file from here, holding what the
    /// file says as its own word. It fails where what lies there
    /// can't be read, and the store then holds nothing of it.
    pub(super) fn begin(&self) -> io::Result<()> {
        let read = read(&self.path);
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.writes = true;
        held.read = None;
        let (said, read) = match read {
            Ok(said) => (said, Ok(())),
            Err(why) => (BTreeMap::new(), Err(why)),
        };
        held.filed = follows(said.iter());
        held.take(said);
        read
    }

    /// Whether anything is said of the record `file` since its
    /// whole.
    pub(super) fn says(&self, file: &str) -> bool {
        self.held().said.contains_key(file)
    }

    /// Whether nothing is said of any record since its whole.
    pub(super) fn says_nothing(&self) -> bool {
        self.held().said.is_empty()
    }

    /// The whole that the file, as this store last wrote it, says
    /// the record `file` follows: none where it says no word of it.
    pub(super) fn filed(&self, file: &str) -> Option<String> {
        self.held().filed.get(file).cloned()
    }

    /// The number of what is said of each record whose file's name
    /// ends with `ending`, by that name.
    pub(super) fn numbers(&self, ending: &str) -> BTreeMap<String, u64> {
        let held = self.held();
        let ends = held.said.iter().filter(|(file, _)| file.ends_with(ending));
        ends.map(|(file, (number, _))| (file.clone(), *number))
            .collect()
    }

    /// How many bytes the file comes to as this store would write it
    /// now, and how many of them each record's word is, most first.
    fn weighed(&self) -> (usize, Vec<(String, usize)>) {
        let held = self.held();
        let share = |(file, (_, since)): (&String, &(u64, Since))| {
            let word = serde_json::to_vec(since).map_or(0, |word| word.len());
            // Its name in quotes, a colon, its word, and the comma
            // or the brace that follows it.
            (file.clone(), file.len() + word + 4)
        };
        let mut shares: Vec<(String, usize)> = held.said.iter().map(share).collect();
        drop(held);
        let weight = 1 + shares.iter().map(|(_, share)| share).sum::<usize>();
        shares.sort_by_key(|(_, share)| std::cmp::Reverse(*share));
        (weight, shares)
    }

    /// What is said of the record `file` since its whole.
    fn since(&self, file: &str) -> Option<Since> {
        (self.held().said.get(file)).map(|(_, since)| since.clone())
    }

    /// The bytes of the record `file`, written whole as `whole`, as
    /// it now says: none where nothing is said of it since, or what
    /// is said follows another whole.
    pub(super) fn over(&self, file: &str, whole: &[u8]) -> Option<Vec<u8>> {
        let held = self.held();
        let (_, since) = held.said.get(file)?;
        since.over(whole)
    }

    /// The machines whose records the file speaks of, where `path`
    /// is the file and this store only reads it: a change to it may
    /// be a change to any of them. The store that writes it tells
    /// each as it moves.
    fn told(&self, path: &Path) -> Vec<String> {
        if path != self.path {
            return Vec::new();
        }
        let held = self.held();
        let read = held.said.keys().filter(|_| !held.writes);
        read.filter_map(|file| file.strip_suffix(SAID))
            .map(str::to_owned)
            .collect()
    }

    /// The change `event` shows to each machine whose record the
    /// file speaks of, where it alters the file.
    pub(super) fn tells(&self, event: &notify::Result<notify::Event>) -> Vec<Change> {
        let Ok(event) = event else {
            return Vec::new();
        };
        let altered = event.paths.iter().filter(|_| alters(event.kind));
        let told = altered.flat_map(|path| self.told(path));
        told.map(Change::Machine).collect()
    }

    /// Holds `since` as what the record `file` says since its whole,
    /// to be written out with the rest, and answers whether that
    /// moved what was held.
    pub(super) fn say(&self, file: &str, since: Since) -> bool {
        let mut held = self.held();
        if held.said.get(file).is_some_and(|(_, said)| *said == since) {
            return false;
        }
        held.numbered += 1;
        let numbered = held.numbered;
        held.said.insert(file.to_owned(), (numbered, since));
        held.unwritten.get_or_insert_with(Instant::now);
        true
    }

    /// Holds nothing of the record `file` any more, as once it is
    /// written whole or taken away.
    pub(super) fn unsay(&self, file: &str) {
        let mut held = self.held();
        if held.said.remove(file).is_some() {
            held.unwritten.get_or_insert_with(Instant::now);
        }
    }

    /// Notes that something this store holds elsewhere is to be
    /// written out with the file.
    pub(super) fn moved(&self) {
        self.held().unwritten.get_or_insert_with(Instant::now);
    }

    /// Whether this store holds a word unwritten for as long as it
    /// may.
    pub(super) fn due(&self) -> bool {
        let held = self.held();
        let waited = |since: Instant| since.elapsed() + older() >= unwritten_for();
        held.writes && held.unwritten.is_some_and(waited)
    }

    /// Takes what is unwritten as being written now, and answers
    /// whether anything was: a word that comes while it is written
    /// out stands unwritten from then.
    pub(super) fn writing(&self) -> bool {
        let mut held = self.held();
        held.writes && held.unwritten.take().is_some()
    }

    /// Has what a write that failed left unwritten wait its time
    /// again: tried at each call, a disk that takes no write would
    /// be asked many times a second.
    pub(super) fn wait_again(&self) {
        self.held().unwritten = Some(Instant::now());
    }

    /// Writes the file out as this store holds it, or takes it away
    /// where it holds nothing.
    pub(super) fn write(&self) -> io::Result<()> {
        let mut held = self.held();
        let said: BTreeMap<&str, &Since> = (held.said.iter())
            .map(|(file, (_, since))| (file.as_str(), since))
            .collect();
        if said.is_empty() {
            match fs::remove_file(&self.path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        } else {
            let text = serde_json::to_vec(&said).map_err(io::Error::other)?;
            let claims = self.path.parent().unwrap_or(Path::new("."));
            write_staged(claims, TOGETHER, &text, |_| Ok(()))?;
        }
        let filed = follows(said);
        held.filed = filed;
        Ok(())
    }
}

/// The whole each word of `said` follows, by its record's name.
fn follows<'a, N: AsRef<str>>(
    said: impl IntoIterator<Item = (N, &'a Since)>,
) -> BTreeMap<String, String> {
    (said.into_iter())
        .map(|(file, since)| (file.as_ref().to_owned(), since.follows.clone()))
        .collect()
}

/// The bytes of the record `file`, written whole as `whole`, with
/// `since` laid over it, each kind of record its own way: none where
/// `since` follows another whole or can't be laid on this one.
fn joined(file: &str, whole: &[u8], since: &Since) -> Option<Vec<u8>> {
    if since.follows != named(whole) {
        return None;
    }
    if file.ends_with(HELD_LONG) {
        since::older_over(whole, &since.is)
    } else if file.ends_with(HELD) {
        since::hour_over(whole, &since.is)
    } else {
        since.over(whole)
    }
}

impl Folders {
    /// Has this store hold what moves in its claims and write it
    /// together ([`Together`]), as the one store a node reads its
    /// folders by does. What the file says as it opens is held as
    /// this store's own word of each record, and laid into a
    /// machine's records once its claim is taken ([`Self::settle`]):
    /// nothing is written here, so a node that starts beside one
    /// that stands, and is refused, leaves that one's records and
    /// file as they lie.
    #[must_use]
    pub fn writing_together(self) -> Self {
        if let Err(why) = self.together.begin() {
            said!(
                "{} can't be read as the node starts, so each record reads as it was \
                 written whole: {why}",
                self.claims.join(TOGETHER).display()
            );
        }
        self
    }

    /// Writes the record `file` whole as what is said of it since
    /// its whole makes it, and holds nothing of it after. What is
    /// said of a whole that no longer stands is let go with it; of
    /// one that can't be read or written just now it stays said.
    pub(super) fn lay(&self, file: &str) -> io::Result<()> {
        let Some(since) = self.together.since(file) else {
            return Ok(());
        };
        match read_plain(&self.claims.join(file)) {
            Ok(whole) => {
                if let Some(now) = joined(file, &whole, &since) {
                    write_staged(&self.claims, file, &now, |_| Ok(()))?;
                }
            }
            // A record that is gone has nothing to be laid on.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        self.together.unsay(file);
        Ok(())
    }

    /// Writes each of `machine`'s records whole as it now says and
    /// holds nothing of them after, as its claim is taken and as it
    /// is let go: what is older than the hour of what is held back
    /// first. Every record is tried, and the first failure answered.
    pub(super) fn settle(&self, machine: &str) -> io::Result<()> {
        let name = safe(machine)?;
        let _alone = self.together.alone();
        let held = self.settle_pair(name);
        let [mark, tally] = SMALL;
        let rest = [mark, tally, SAID].map(|ending| self.lay(&format!("{name}{ending}")));
        rest.into_iter().fold(held, io::Result::and)
    }

    /// Settles `machine`'s records as its claim is taken
    /// ([`Self::settle`]). One that can't be written whole stays
    /// said, and is read so.
    pub(super) fn claimed(&self, machine: &str) {
        if let Err(why) = self.settle(machine) {
            said!(
                "what moved in {machine}'s records isn't written into them as its claim \
                 is taken, and is read from {TOGETHER} beside them: {why}"
            );
        }
    }

    /// Whether this store says what moves in the records kept under
    /// `name` since their wholes: where it writes what moves
    /// together and holds that machine's claim. Of any other machine
    /// a link apart may hold the claim and write the records, so
    /// each keep writes its record whole.
    pub(super) fn under_claim(&self, name: &str) -> bool {
        // Held for the one look: whether a name is in the set.
        let claimed = self.claimed.lock().unwrap_or_else(PoisonError::into_inner);
        let held = claimed.contains(name);
        drop(claimed);
        held && self.together.writes()
    }

    /// What the record `file` of the claims folder now says, as the
    /// bytes a keep would have written whole: what this store holds
    /// of it in memory, or its file with what is said of it since
    /// laid over. It fails as reading its file does.
    pub(super) fn now_of(&self, file: &str) -> io::Result<Vec<u8>> {
        self.write_due();
        if let Some(now) = self.pair_now(file) {
            return now;
        }
        let whole = read_plain(&self.claims.join(file))?;
        let since = self.together.since(file);
        let now = since.and_then(|since| joined(file, &whole, &since));
        Ok(now.unwrap_or(whole))
    }

    /// What the record `file` now says, where it is one a word since
    /// its whole is read in the place of: a mark or a tally, kept
    /// between asks by its stamp ([`super::plain`]).
    pub(super) fn small_now(&self, file: &str) -> Option<Vec<u8>> {
        self.write_due();
        let whole = self.plain.bytes(&self.claims.join(file)).ok()?;
        Some(self.together.over(file, &whole).unwrap_or(whole))
    }

    /// Keeps `body` as what such a record says: whole, or, where
    /// this store says what moves in its machine's records
    /// ([`Self::under_claim`]) and the record stands, said of it since
    /// that whole.
    pub(super) fn keep_small(&self, file: &str, body: &Value) -> io::Result<()> {
        let mut names = SMALL
            .into_iter()
            .filter_map(|ending| file.strip_suffix(ending));
        if !names.any(|name| self.under_claim(name)) {
            return write_whole(&self.claims, file, body);
        }
        let is = serde_json::to_string(body).map_err(io::Error::other)?;
        match self.plain.bytes(&self.claims.join(file)) {
            Ok(whole) if whole == is.as_bytes() => self.together.unsay(file),
            Ok(whole) => {
                let (follows, keeps) = (named(&whole), None);
                self.together.say(file, Since { follows, keeps, is });
            }
            // None stands, or one that can't be read: it is written,
            // and a failure of that is the one told.
            Err(_) => {
                write_whole(&self.claims, file, body)?;
                self.together.unsay(file);
            }
        }
        self.write_due();
        Ok(())
    }

    /// Writes whole the records of what is held back, and of what is
    /// older beside one, that the file says most of, most first and
    /// each alone ([`Self::rest_record`]), until what the file will
    /// say next is within [`HOLDS`], and says nothing of them after.
    /// It is called once the file is written, which then holds what
    /// moved in the record beside each. A record whose word is under
    /// [`WORTH`] is left said. So is a mark or a tally, which is
    /// said whole each time it moves; a machine's record, of which
    /// most that is said moves again within the minute; and a record
    /// of a machine this store holds no claim of: so a file those
    /// take past its bound stays past it. Every record is tried, and
    /// the first failure answered.
    fn hold_to_bound(&self) -> io::Result<()> {
        let (mut weight, shares) = self.together.weighed();
        let mut held = Ok(());
        for (file, share) in shares {
            if weight <= holds() || share < WORTH {
                break;
            }
            let whole = match (file.strip_suffix(HELD_LONG), file.strip_suffix(HELD)) {
                (Some(name), _) => self.rest_record(name, true),
                (None, Some(name)) => self.rest_record(name, false),
                _ => Ok(()),
            };
            if !self.together.says(&file) {
                weight = weight.saturating_sub(share);
            }
            held = held.and(whole);
        }
        held
    }

    /// Writes out what moved where the oldest of it has stood
    /// unwritten as long as it may. A write that fails is said and
    /// tried again once as long has passed again.
    pub(super) fn write_due(&self) {
        if self.together.due()
            && let Err(why) = self.write_together()
        {
            said!(
                "{} isn't written yet, and is tried again: {why}",
                self.claims.join(TOGETHER).display()
            );
        }
    }

    /// Writes out what moved in the claims and stands unwritten,
    /// however lately it moved, as a node does when it stops: each
    /// record of what was held back first, then the file, and then,
    /// where the file is past its bound, the records that bring the
    /// next within it.
    ///
    /// # Errors
    ///
    /// When a record or the file can't be written: what is unwritten
    /// stays held, to be written once it has waited its time again.
    pub fn write_together(&self) -> io::Result<()> {
        let _alone = self.together.alone();
        if !self.together.writing() {
            return Ok(());
        }
        let pairs = self.write_pairs();
        // What those said is written with the file now.
        self.together.writing();
        let written = pairs.and(self.together.write());
        if written.is_err() || !self.held_keeps.unwritten().is_empty() {
            self.together.wait_again();
        }
        // Only over a file that stands as this store holds it: a
        // record written whole alone leans on what that file says of
        // the one beside it.
        written.and_then(|()| self.hold_to_bound())
    }
}
