//! The file of what moved in the claims as it lies on the disk: what
//! an entry of it says, how its one writer lays a write's entries at
//! its end, and how a reader reads on from where it last stood.
//!
//! Written whole at each write, the file cost its length each time:
//! one laptop's node, linked to fifty machines, made some 470 KB
//! anew at each write for the fifth or so of it that a minute had
//! moved. So a write lays at the file's end only what moved since
//! the write before, over its closing brace and in one write
//! ([`super::super::plain::at_end`]). The file is one object, each
//! entry a record's name and an entry of it ([`Word`]): all that is
//! said of the record since its whole, what moved in that since the
//! entry before, or nothing, where nothing is said of it any more.
//! A record named twice says what its entries make in the order
//! they lie.
//!
//! What moved is said as the keys that differ ([`moved`]), since
//! most of what is said of a record stands from one write to the
//! next: a tally's counts by kind, the ids a record of what was
//! held back names. It is laid only where a reader's own reading of
//! it ([`Moved::over`]) makes the very text the writer holds, and
//! all that is said is laid in its place where it doesn't.
//!
//! The file is written whole, staged and renamed into place with
//! each record named once, at the writer's first write, where it
//! would end past twice what it last held whole, and where it
//! doesn't lie as the writer left it ([`Lies`]). So it is never
//! longer than twice what it says, and a writer that finds another
//! file at its name lays nothing in it.
//!
//! A reader that read the file to its close remembers where that
//! was and the bytes before it ([`Place`]). Where the same file
//! stands, longer, with those bytes where they were, it reads from
//! there alone; else it reads the file whole. A write in place is
//! no rename, so a reader may find the file torn, in the instant of
//! a write and after a writer that died in one: it takes each entry
//! whole before the first fault, and reads the file whole when it
//! next moves. An entry of what moved with nothing before it to
//! move says nothing of its record, which then reads as it was last
//! written whole.
//!
//! The name the file went by while it was written whole each time,
//! [`BEFORE`], is read where a file lies there that was written
//! later than this one, as a node of a build that writes it leaves,
//! and taken away at each whole write of this one: a build that
//! reads that name alone then reads each record as it was last
//! written whole, never by a word that stands still.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read as _, Seek as _, SeekFrom};
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::super::plain::at_end::{self, AtEnd, Ends};
use super::super::{plain_at, write_staged};
use super::{Since, TOGETHER, TOGETHER_AT_MOST, record};

/// The name the file went by while each write made it anew.
pub(super) const BEFORE: &str = "moved.together";

/// How many bytes before a file's closing brace a reader remembers,
/// to know the file by when it reads on.
const REMEMBERED: usize = 32;

/// What tells a file from another without reading it: its device,
/// inode, length and when it was last written.
pub(super) type Stamp = (u64, u64, u64, i64, i64);

/// The stamp of the file at `path`, none where none lies there.
pub(super) fn stamp(path: &Path) -> Option<Stamp> {
    let found = fs::metadata(path).ok()?;
    let (seconds, nanos) = (found.mtime(), found.mtime_nsec());
    Some((found.dev(), found.ino(), found.len(), seconds, nanos))
}

/// Whether the file is the one read, `found` being its stamp and
/// `before` that of the file under the older name: where it lies
/// and the other was written no later.
pub(super) fn stands(found: Option<Stamp>, before: Option<Stamp>) -> bool {
    match (found, before) {
        (Some(found), Some(before)) => (found.3, found.4) >= (before.3, before.4),
        (found, _) => found.is_some(),
    }
}

/// What one entry of the file says of its record.
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub(super) enum Word {
    /// All that is said of it since its whole.
    Whole(Since),
    /// What moved in what is said of it, since the entry before.
    Moved(Moved),
}

/// What moved in what is said of a record since its whole.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Moved {
    /// Each key that says otherwise, with what it says, and each
    /// that is said no more, with nothing: laid over all that was
    /// said, read as [`spread`] reads it.
    moved: Value,
}

/// All that `since` says, as an object what moved in it is told by
/// and laid on: the whole it follows, how much of it stands, and
/// its text, read as what it says key by key where it is read so.
/// A machine's record is said by the text that closes it, which
/// reads so once it opens as an object does.
fn spread(since: &Since) -> Value {
    let mut all = Map::new();
    all.insert("follows".to_owned(), Value::from(since.follows.as_str()));
    if let Some(keeps) = since.keeps {
        all.insert("keeps".to_owned(), Value::from(keeps));
    }
    let closes = since.is.strip_prefix(',').map(|rest| format!("{{{rest}"));
    let closes = closes.and_then(|text| serde_json::from_str::<Value>(&text).ok());
    let (kind, is) = match (serde_json::from_str::<Value>(&since.is), closes) {
        (Ok(is), _) => ("is", is),
        (Err(_), Some(closes)) => ("closes", closes),
        (Err(_), None) => ("text", Value::from(since.is.as_str())),
    };
    all.insert(kind.to_owned(), is);
    Value::Object(all)
}

/// What `all` says, as it is held: none where it is not what
/// [`spread`] makes.
fn gathered(all: Value) -> Option<Since> {
    let Value::Object(mut all) = all else {
        return None;
    };
    let Value::String(follows) = all.remove("follows")? else {
        return None;
    };
    let keeps = match all.remove("keeps") {
        Some(keeps) => Some(usize::try_from(keeps.as_u64()?).ok()?),
        None => None,
    };
    let is = match (all.remove("is"), all.remove("closes"), all.remove("text")) {
        (Some(is), None, None) => serde_json::to_string(&is).ok()?,
        (None, Some(closes @ Value::Object(_)), None) => {
            let text = serde_json::to_string(&closes).ok()?;
            format!(",{}", text.get(1..)?)
        }
        (None, None, Some(Value::String(text))) => text,
        _ => return None,
    };
    all.is_empty().then_some(Since { follows, keeps, is })
}

/// What moved from `was` to `is`: of two objects, each key that
/// says otherwise with what moved under it, and each that `is`
/// lacks with nothing; of anything else, `is`.
fn moved(was: &Value, is: &Value) -> Value {
    let (Value::Object(was), Value::Object(is)) = (was, is) else {
        return is.clone();
    };
    let mut said = Map::new();
    for (key, now) in is {
        match was.get(key) {
            Some(before) if before == now => {}
            Some(before) => {
                said.insert(key.clone(), moved(before, now));
            }
            None => {
                said.insert(key.clone(), now.clone());
            }
        }
    }
    for key in was.keys().filter(|key| !is.contains_key(*key)) {
        said.insert(key.clone(), Value::Null);
    }
    Value::Object(said)
}

/// Makes in `on` what `moved` says moved: each key of an object
/// laid on what `on` says under it, a key that says nothing taken
/// away, and anything else read in the place of `on`.
fn lay(on: &mut Value, moved: &Value) {
    let Value::Object(moved) = moved else {
        *on = moved.clone();
        return;
    };
    if !on.is_object() {
        *on = Value::Object(Map::new());
    }
    let Value::Object(on) = on else {
        return;
    };
    for (key, value) in moved {
        if value.is_null() {
            on.remove(key);
        } else {
            lay(on.entry(key.as_str()).or_insert(Value::Null), value);
        }
    }
}

impl Moved {
    /// All that is said of a record `was` was said of, with this
    /// laid over it: none where the two make nothing that is said.
    fn over(&self, was: &Since) -> Option<Since> {
        let mut all = spread(was);
        lay(&mut all, &self.moved);
        gathered(all)
    }
}

impl Word {
    /// The entry that takes a reader that holds `was` of a record
    /// to `is`: what moved, where its reader makes `is` of that,
    /// text for text, and all of `is` where not, as where nothing
    /// was said. A value that says nothing is such a one, since a
    /// key that moved to it reads as a key taken away.
    fn between(was: Option<&Since>, is: &Since) -> Self {
        let told = was.map(|was| {
            let moved = Moved {
                moved: moved(&spread(was), &spread(is)),
            };
            (moved.over(was), moved)
        });
        match told {
            Some((Some(made), moved)) if made == *is => Self::Moved(moved),
            _ => Self::Whole(is.clone()),
        }
    }
}

/// What a record says once the entry `word` is read of it, `was`
/// being what it said before: nothing where the entry says so, or
/// says what moved in nothing or in what it can't be laid on.
pub(super) fn now(was: Option<&Since>, word: Option<Word>) -> Option<Since> {
    match word? {
        Word::Whole(since) => Some(since),
        Word::Moved(moved) => moved.over(was?),
    }
}

/// What the entries `words` say of each record, read in the order
/// they lie, with nothing before them.
pub(super) fn said(words: Vec<(String, Option<Word>)>) -> BTreeMap<String, Since> {
    let mut said = BTreeMap::new();
    for (file, word) in words {
        match now(said.get(&file), word).filter(|_| record(&file)) {
            Some(since) => said.insert(file, since),
            None => said.remove(&file),
        };
    }
    said
}

/// The entries that take a reader of a file that says `filed` to
/// `said`: of each record that says otherwise, and of each that
/// says nothing any more.
pub(super) fn words<'a>(
    filed: &'a BTreeMap<String, Since>,
    said: &BTreeMap<&'a str, &'a Since>,
) -> BTreeMap<&'a str, Option<Word>> {
    let mut words = BTreeMap::new();
    for (&file, &is) in said {
        let was = filed.get(file);
        if was != Some(is) {
            words.insert(file, Some(Word::between(was, is)));
        }
    }
    for file in filed
        .keys()
        .filter(|file| !said.contains_key(file.as_str()))
    {
        words.insert(file.as_str(), None);
    }
    words
}

/// Takes the file at `path` away, where one lies there.
pub(super) fn removed(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// The file as the store that writes it last left it.
#[derive(Debug)]
pub(super) struct Lies {
    /// Its device and inode.
    of: (u64, u64),
    /// How long it is.
    len: u64,
    /// How long it was when it was last written whole.
    whole: u64,
}

impl Lies {
    /// Writes the file of `claims` whole as `said`, staged and
    /// renamed into place, and takes away the file under the older
    /// name: after it, so a reader that reads both finds one of the
    /// two at every instant.
    pub(super) fn whole(claims: &Path, said: &BTreeMap<&str, &Since>) -> io::Result<Self> {
        let text = serde_json::to_vec(said).map_err(io::Error::other)?;
        let of = write_staged(claims, TOGETHER, &text, |staged| {
            let found = fs::symlink_metadata(staged)?;
            Ok((found.dev(), found.ino()))
        })?;
        removed(&claims.join(BEFORE))?;
        let len = u64::try_from(text.len()).map_err(io::Error::other)?;
        Ok(Self {
            of,
            len,
            whole: len,
        })
    }

    /// Lays `words` at the end of the file at `path`, in one write,
    /// and answers the file as that leaves it: none, and nothing
    /// laid, where it would end past twice what it last held whole
    /// or the file there is not the one this store left, which is
    /// then to be written whole. One store writes the file, so
    /// nothing is waited on here.
    ///
    /// # Errors
    ///
    /// When the write fails: the file may then be torn, and is to be
    /// written whole.
    pub(super) fn laid(
        &self,
        path: &Path,
        words: &BTreeMap<&str, Option<Word>>,
    ) -> io::Result<Option<Self>> {
        use rustix::fs::{Mode, OFlags};
        let object = serde_json::to_vec(words).map_err(io::Error::other)?;
        let end = AtEnd::of(&object, self.len, true);
        if end.ends_at() > self.whole.saturating_mul(2) {
            return Ok(None);
        }
        let flags =
            OFlags::WRONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::NOCTTY | OFlags::CLOEXEC;
        let Ok(opened) = rustix::fs::open(path, flags, Mode::empty()) else {
            return Ok(None);
        };
        let file = fs::File::from(opened);
        let found = file.metadata()?;
        if !found.is_file()
            || (found.dev(), found.ino(), found.len()) != (self.of.0, self.of.1, self.len)
        {
            return Ok(None);
        }
        end.laid(&file)?;
        Ok(Some(Self {
            of: self.of,
            len: end.ends_at(),
            whole: self.whole,
        }))
    }
}

/// Where a reader stood in a file it read to its close.
#[derive(Debug, Clone)]
pub(super) struct Place {
    /// The file's device and inode, and when it was made, where its
    /// system says that: a file renamed into its place was made
    /// later, though its inode be one that was let go.
    of: (u64, u64, Option<SystemTime>),
    /// How long the file was.
    len: u64,
    /// The bytes before its closing brace, [`REMEMBERED`] at the
    /// most.
    before: Vec<u8>,
}

impl Place {
    /// The place at the close of a file `of` says, whose bytes
    /// from `from` on are `text`.
    fn at(of: (u64, u64, Option<SystemTime>), from: u64, text: &[u8]) -> Self {
        let read = u64::try_from(text.len()).unwrap_or(u64::MAX);
        let said = text.split_last().map_or(text, |(_, said)| said);
        let before = said.len().saturating_sub(REMEMBERED);
        Self {
            of,
            len: from.saturating_add(read),
            before: said.get(before..).unwrap_or_default().to_vec(),
        }
    }

    /// Where in the file the bytes remembered begin.
    fn from(&self) -> u64 {
        let before = u64::try_from(self.before.len()).unwrap_or(u64::MAX);
        self.len.saturating_sub(1).saturating_sub(before)
    }
}

/// What a read of the file found.
#[derive(Debug)]
pub(super) struct Read {
    /// Whether the entries are all the file says: where not, they
    /// follow what its reader held.
    pub(super) whole: bool,
    /// Its entries, in the order they lie.
    pub(super) words: Vec<(String, Option<Word>)>,
    /// Where it closed, none where it was found torn.
    pub(super) place: Option<Place>,
}

/// What tells the file `found` says from another.
fn of(found: &fs::Metadata) -> (u64, u64, Option<SystemTime>) {
    (found.dev(), found.ino(), found.created().ok())
}

/// The bytes of `file` from `from` on.
fn text_from(mut file: &fs::File, from: u64) -> io::Result<Vec<u8>> {
    let mut text = Vec::new();
    file.seek(SeekFrom::Start(from))?;
    file.take(TOGETHER_AT_MOST).read_to_end(&mut text)?;
    Ok(text)
}

/// The entries laid in `file` past `place`: none where the bytes
/// remembered don't stand there, or what follows them is no entry
/// laid at an object's end.
fn read_on(file: &fs::File, place: &Place) -> io::Result<Option<Read>> {
    let text = text_from(file, place.from())?;
    let Some(rest) = text.strip_prefix(place.before.as_slice()) else {
        return Ok(None);
    };
    let laid = match rest {
        // The brace that closed it, with nothing laid over it.
        b"}" => b"}".as_slice(),
        [b',' | b'\n', laid @ ..] => laid,
        _ => return Ok(None),
    };
    let object = [b"{".as_slice(), laid].concat();
    let mut words = Vec::new();
    let ends = at_end::read(&object, |file, word| words.push((file, word)));
    let place = at_end::closed(&object, ends).then(|| Place::at(place.of, place.from(), &text));
    Ok(Some(Read {
        whole: false,
        words,
        place,
    }))
}

/// What the file at `path` says, to a reader that last stood at
/// `place` in it: the entries laid since where the same file
/// stands there, else all of them, and nothing where no file lies
/// there. Of a file torn they are each entry whole before the
/// first fault.
///
/// # Errors
///
/// When what lies there can't be read as a plain file, is longer
/// than [`TOGETHER_AT_MOST`] or reads as no JSON object.
pub(super) fn read(path: &Path, place: Option<&Place>) -> io::Result<Option<Read>> {
    let file = match plain_at(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let found = file.metadata()?;
    if found.len() > TOGETHER_AT_MOST {
        return Err(io::Error::other("it is longer than is read"));
    }
    let of = of(&found);
    if let Some(place) = place.filter(|place| place.of == of && place.len <= found.len())
        && let Some(read) = read_on(&file, place)?
    {
        return Ok(Some(read));
    }
    let text = text_from(&file, 0)?;
    let mut words = Vec::new();
    let ends = at_end::read(&text, |file, word| words.push((file, word)));
    if ends == Ends::Otherwise {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "it reads as no JSON object",
        ));
    }
    let place = at_end::closed(&text, ends).then(|| Place::at(of, 0, &text));
    Ok(Some(Read {
        whole: true,
        words,
        place,
    }))
}

/// What the file at `path` says of each record, as one written
/// whole each time under the older name says it, and nothing where
/// none lies there.
///
/// # Errors
///
/// When what lies there can't be read as a plain file, is longer
/// than [`TOGETHER_AT_MOST`] or doesn't parse.
pub(super) fn before(path: &Path) -> io::Result<BTreeMap<String, Since>> {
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
