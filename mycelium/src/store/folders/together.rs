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
//! behind. Any other reads the file where its stamp moved, from
//! where it last read to where the file stands the same ([`entries`]),
//! and so reads these records late by up to [`UNWRITTEN_FOR`] and
//! the wait for the node's next call of its store, and a node
//! killed leaves them as the file last said them: older, and what a
//! link does again over them it would do after any stop.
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
//! A write lays at the file's end what moved since the write
//! before, and the file is made anew only where it would end past
//! twice what it says ([`entries`]): so a write costs what moved, and
//! the file is held to no length of its own but that. Each record
//! is held to what may be said of it: a mark and a tally to what
//! each says whole, a
//! machine's record to the keys that moved, and a record of what is
//! held back to 16 KiB or four times the record, whichever is
//! more, and what is older beside it to 16 KiB, past which each is
//! written whole and nothing is said of it ([`super::held_pair`]). So the file is as long as the machines
//! this store holds the claims of make it, and a claim let go takes
//! that machine's records out of it. What a node killed left said
//! of a machine stays said, in no more than it was, until that
//! machine's claim is taken.
//!
//! A length of the file's own, past which the records it said most
//! of were written whole, held nothing. With fifty machines linked
//! their marks, tallies and machine records came to four fifths of
//! such a length and a record written whole said as much again a
//! minute later, so each write of the file was followed by some six
//! records written whole: four fifths of the records of what is
//! held back that the node wrote.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::held_pair::HELD;
use super::{
    Change, Folders, HELD_LONG, SAID, alters, read_plain, safe, write_staged, write_whole,
};
use crate::store::held_back::since;

mod entries;
mod let_go;

/// The file of the claims folder that holds what moved.
pub(super) const TOGETHER: &str = "moved.since";

/// How long a word may stand unwritten before the store's next call
/// writes all that is unwritten out. A link keeps its machine's
/// records each minute, so each minute holds one word of every
/// machine linked, and a drive pays for each write beside its
/// bytes: a wait as long as a keep lays each minute's words in one
/// write, and one half as long would lay them in two.
const UNWRITTEN_FOR: Duration = Duration::from_secs(60);

/// The longest file read, in bytes: many times what a thousand
/// machines' five records come to, each said within its bound.
const TOGETHER_AT_MOST: u64 = 64 * 1024 * 1024;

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
    /// What the file says of each record as this store last wrote
    /// it, or found it as it began, by the record's name.
    filed: BTreeMap<String, Since>,
    /// The file as this store last left it, where it writes it:
    /// none until it has written it whole, and after a write that
    /// failed.
    lies: Option<entries::Lies>,
    /// The stamps of the file `said` was read from and of the one
    /// under the older name, where this store only reads them.
    read: (Option<entries::Stamp>, Option<entries::Stamp>),
    /// Where this store's last read of the file closed, which the
    /// next reads on from.
    place: Option<entries::Place>,
}

impl Held {
    /// Holds `said` as all the file says, each word under a number
    /// of its own: the one it bore, where it was held as it is.
    fn take(&mut self, said: BTreeMap<String, Since>) {
        let was = std::mem::take(&mut self.said);
        for (file, since) in said {
            let number = match was.get(&file) {
                Some((number, stood)) if *stood == since => *number,
                _ => {
                    self.numbered += 1;
                    self.numbered
                }
            };
            self.said.insert(file, (number, since));
        }
    }

    /// Holds what the entries `words`, laid in the file since it
    /// was last read, make of what was held: each word they move
    /// under a number of its own.
    fn lay(&mut self, words: Vec<(String, Option<entries::Word>)>) {
        for (file, word) in words {
            let was = self.said.get(&file).map(|(_, since)| since);
            let now = entries::now(was, word).filter(|_| record(&file));
            if now.as_ref() == was {
                continue;
            }
            match now {
                Some(since) => {
                    self.numbered += 1;
                    self.said.insert(file, (self.numbered, since));
                }
                None => {
                    self.said.remove(&file);
                }
            }
        }
    }
}

/// What moved in a claims folder since each record was written
/// whole, as one store and its clones hold it.
#[derive(Debug)]
pub(super) struct Together {
    /// Where the file lies.
    path: PathBuf,
    /// Where the file under the older name lies ([`entries::BEFORE`]).
    before: PathBuf,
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

impl Together {
    /// What moved in `claims`, held by a store that only reads it
    /// until it is told to write it ([`Self::begin`]).
    pub(super) fn of(claims: &Path) -> Self {
        Self {
            path: claims.join(TOGETHER),
            before: claims.join(entries::BEFORE),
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
    /// reads it and the file's stamp moved, or that of the one
    /// under the older name.
    fn held(&self) -> MutexGuard<'_, Held> {
        // Each change is whole: a word put, taken or all replaced.
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        if !held.writes {
            let found = (entries::stamp(&self.path), entries::stamp(&self.before));
            if found != held.read {
                self.read(&mut held, entries::stands(found.0, found.1));
                held.read = found;
            }
        }
        held
    }

    /// Has `held` hold what the file says, where `stands` says it
    /// is the one read, and else what the one under the older name
    /// says: the entries laid since the file was last read, where
    /// it stands the same, and all it says where not. One that
    /// can't be read says nothing, as one that isn't there: the
    /// records beside it say everything it could, older and never
    /// wrong.
    fn read(&self, held: &mut Held, stands: bool) {
        let place = held.place.take();
        if !stands {
            held.take(entries::before(&self.before).unwrap_or_default());
            return;
        }
        match entries::read(&self.path, place.as_ref()) {
            Ok(Some(read)) if read.whole => {
                held.place = read.place;
                held.take(entries::said(read.words));
            }
            Ok(Some(read)) => {
                held.place = read.place;
                held.lay(read.words);
            }
            _ => held.take(BTreeMap::new()),
        }
    }

    /// Whether this store writes the file.
    pub(super) fn writes(&self) -> bool {
        self.held().writes
    }

    /// Has this store write the file from here, holding what the
    /// file says as its own word, or what the one under the older
    /// name says where that was written later. It fails where what
    /// lies there can't be read, naming the file that is so, and the
    /// store then holds nothing of it. Its first write makes the
    /// file anew.
    pub(super) fn begin(&self) -> Result<(), (&Path, io::Error)> {
        let stands = entries::stands(entries::stamp(&self.path), entries::stamp(&self.before));
        let (of, read) = if stands {
            let read = entries::read(&self.path, None);
            let said = |read: entries::Read| entries::said(read.words);
            (
                &self.path,
                read.map(|read| read.map_or_else(BTreeMap::new, said)),
            )
        } else {
            (&self.before, entries::before(&self.before))
        };
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.writes = true;
        held.read = (None, None);
        held.place = None;
        held.lies = None;
        let (said, read) = match read {
            Ok(said) => (said, Ok(())),
            Err(why) => (BTreeMap::new(), Err((of.as_path(), why))),
        };
        held.filed.clone_from(&said);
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
        let held = self.held();
        held.filed.get(file).map(|since| since.follows.clone())
    }

    /// The number of what is said of each record whose file's name
    /// ends with `ending`, by that name.
    pub(super) fn numbers(&self, ending: &str) -> BTreeMap<String, u64> {
        let held = self.held();
        let ends = held.said.iter().filter(|(file, _)| file.ends_with(ending));
        ends.map(|(file, (number, _))| (file.clone(), *number))
            .collect()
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
    /// is the file, under its name or the older, and this store
    /// only reads it: a change to it may be a change to any of
    /// them. The store that writes it tells each as it moves.
    fn told(&self, path: &Path) -> Vec<String> {
        if path != self.path && path != self.before {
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

    /// Writes out what this store holds: what moved since it last
    /// wrote laid at the file's end, or the file made anew where it
    /// can't be laid there ([`entries::Lies`]), and nothing where
    /// nothing moved. The file is taken away where nothing is held,
    /// and the one under the older name with it. A write that fails
    /// has the next make the file anew.
    pub(super) fn write(&self) -> io::Result<()> {
        let mut held = self.held();
        let held = &mut *held;
        let lies = held.lies.take();
        let said: BTreeMap<&str, &Since> = (held.said.iter())
            .map(|(file, (_, since))| (file.as_str(), since))
            .collect();
        if said.is_empty() {
            entries::removed(&self.path).and(entries::removed(&self.before))?;
            held.filed.clear();
            return Ok(());
        }
        let words = entries::words(&held.filed, &said);
        if words.is_empty() && lies.is_some() {
            held.lies = lies;
            return Ok(());
        }
        let laid = match &lies {
            Some(lies) => lies.laid(&self.path, &words)?,
            None => None,
        };
        let lies = match laid {
            Some(lies) => lies,
            None => entries::Lies::whole(self.path.parent().unwrap_or(Path::new(".")), &said)?,
        };
        let filed = said
            .into_iter()
            .map(|(file, since)| (file.to_owned(), since.clone()));
        held.filed = filed.collect();
        held.lies = Some(lies);
        Ok(())
    }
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
        if let Err((file, why)) = self.together.begin() {
            said!(
                "{} can't be read as the node starts, so each record reads as it was \
                 written whole: {why}",
                file.display()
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
    /// record of what was held back first, then the file.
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
        written
    }
}
