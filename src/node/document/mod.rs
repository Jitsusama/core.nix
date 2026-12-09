//! One document of one quest this node's store holds, got by the name
//! its hypha lists it under, and never sent unasked: quests looked up
//! across links, its second step (5 December). The index
//! ([`super::hyphae`]) says which quests there are and names their
//! documents; this says what one of them holds, to whoever asks this
//! node for it, or the quest's record alone where no document is
//! named, within the terms ISXEG8 set (1 December):
//!
//! - the node's log says who asked for which document of which quest
//!   and how it was answered, never a word of what the document holds
//!   and no name of a quest or a document that an asker made up; the
//!   one thing it writes that an asker chose is who a link's end says
//!   asked, quoted, cut and counted ([`Documents::told_named`]);
//! - a document that holds anything shaped like a token isn't sent: one
//!   whose name says it holds a secret
//!   ([`crate::carry::secrets::names_a_secret`], as a carry judges a
//!   handover's files), or whose text holds one of the shapes
//!   [`shape_of`] lists;
//! - only a document the quest's hypha names is ever opened, so its
//!   attachments, its scratch, its sessions and its memory are never
//!   sent, nor is anything reached through a link: the quest's folder,
//!   the document's folder and the document are each opened from the
//!   folder holding them, as what they are, so none swapped for a link
//!   meanwhile leads anywhere else;
//! - an answer is capped: a document past [`MOST_SENT`] bytes isn't
//!   sent, and none is ever cut short, since half a plan reads as a
//!   whole one;
//! - a quest marked to keep its documents home, by `documents: home` in
//!   its README's front matter, is answered by its record alone.
//!
//! A document that isn't sent is answered with the quest's record and
//! why ([`Kept`]), so its reader knows it is there and asks its owner.
//! Where a term can't be judged it is read as met: a README whose front
//! matter can't be read to its end, or isn't text, keeps its quest's
//! documents home, and a store that can't be read is said to be so,
//! never to hold nothing.
//!
//! Long because every term a document is sent on, and each shape of a
//! token it is kept for, is judged in this one place.

use std::collections::VecDeque;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use rustix::fs::{Mode, OFlags};
use rustix::io::Errno;
use serde_json::Value;
use tokio::sync::Semaphore;

use super::hyphae::{self, Hyphae};
use super::{Processes, Shared, link_end};
use crate::record::Session;
use crate::store::Store;
use crate::wire::{AskedBy, Document, Hypha, Kept, Open, Reply, Response, View};
use crate::{daemon, forage};

pub(super) mod cells;
mod marked;
mod open;

pub(crate) use marked::{Mark, mark_here};

#[cfg(test)]
mod tests;

/// The most bytes of a document an answer holds: 256 KiB, past every
/// plan a person reads whole, and little enough that an asker can't have
/// the node hold much for it.
pub(super) const MOST_SENT: u64 = 256 * 1024;

/// How far into a README its front matter is looked for, as the index
/// reads it.
const README_READ: u64 = 1024 * 1024;

/// How many documents are read at once, each on a thread of its own;
/// one asked meanwhile waits its turn.
const READING_AT_ONCE: usize = 4;

/// How long an ask waits for its turn before it is told to ask again,
/// and how long again for its read once it has one: a store that stops
/// answering holds the turns it was given for as long as it likes, and
/// no asker waits on it for good.
const TURN_WAIT: Duration = Duration::from_secs(10);

/// What an ask is told that found no turn within [`TURN_WAIT`].
const BUSY: &str = "this node is reading as many documents as it reads at once; ask again";

/// What an ask is told whose read didn't end within [`TURN_WAIT`].
const SLOW: &str = "the quest store is slow to answer; ask again";

/// How long the log leaves a line unsaid once it has said it, so an
/// asker repeating one ask fills no log.
const TOLD_AGAIN: Duration = Duration::from_secs(60);

/// The most lines the log is remembered to have said.
const TOLD_MOST: usize = 64;

/// The longest unbroken run of letters and digits after a `_` that is
/// still read as a word: a token minted with a prefix, as most are now,
/// follows it with thirty or more.
const PREFIXED: usize = 30;

/// The longest a signed web token's first part is looked along, and the
/// longest a web address's name and password are: past it neither is
/// one, and no text is walked twice over for either.
const LONGEST_PART: usize = 4096;

/// How many letters the log says of each name a link's end says asked.
const NAMED_MOST: usize = 64;

/// How many lines a minute the log says with the names a link's end
/// says asked, for each machine named. The other machine chooses who
/// it says asked there, so the lines that carry a name it chose are
/// bounded by count, as a link's own log is, and each machine by its
/// own count, so none takes another's. Past them its asks are said as
/// they were before a link's end said who asked, by the machine alone
/// ([`Documents::told`]).
const NAMED_A_MINUTE: usize = 30;

/// The documents of the quests a store holds, each got by name.
pub(super) struct Documents {
    /// The quest store, or none where the node shares none.
    store: Option<PathBuf>,
    /// The index that names each quest's documents.
    hyphae: Arc<Hyphae>,
    /// The turns [`READING_AT_ONCE`] gives out.
    reading: Arc<Semaphore>,
    /// How long an ask waits for its turn, and again for its read
    /// ([`TURN_WAIT`]).
    patience: Duration,
    /// The lines the log said within the last [`TOLD_AGAIN`].
    said: Mutex<VecDeque<(String, Instant)>>,
    /// Of each line the log said within the last [`TOLD_AGAIN`] with
    /// the names a link's end said asked: the machine it named, the
    /// line, and when.
    named: Mutex<VecDeque<(String, String, tokio::time::Instant)>>,
}

impl Documents {
    /// Those of the quests in `store`, which `hyphae` indexes.
    pub(super) fn of(store: Option<PathBuf>, hyphae: Arc<Hyphae>) -> Self {
        Self {
            store,
            hyphae,
            reading: Arc::new(Semaphore::new(READING_AT_ONCE)),
            patience: TURN_WAIT,
            said: Mutex::default(),
            named: Mutex::default(),
        }
    }

    /// A turn among the reads this node makes at once
    /// ([`READING_AT_ONCE`]), for a look that reads no document but
    /// costs as a read does, held until it is dropped.
    ///
    /// # Errors
    ///
    /// When no turn came within the wait.
    async fn turn(&self) -> Result<tokio::sync::OwnedSemaphorePermit, String> {
        let turn = Arc::clone(&self.reading).acquire_owned();
        match tokio::time::timeout(self.patience, turn).await {
            Ok(Ok(turn)) => Ok(turn),
            _ => Err(BUSY.to_owned()),
        }
    }

    /// These, with every turn taken and `patience` the wait for
    /// one, as a store that stopped answering leaves a node.
    #[cfg(test)]
    pub(in crate::node) fn with_no_turn_within(mut self, patience: Duration) -> Self {
        self.reading = Arc::new(Semaphore::new(0));
        self.patience = patience;
        self
    }

    /// [`Self::got`], in its turn and on a thread of its own, since a
    /// store may be slow to answer: at most [`READING_AT_ONCE`] are
    /// read at once, and the turn is held until the read ends, whether
    /// or not its asker still waits: one whose read is no sooner done
    /// than its turn was had is told to ask again, and the read goes on
    /// to its end, holding its turn.
    ///
    /// # Errors
    ///
    /// As [`Self::got`], and when no turn came within the wait, or the
    /// read didn't end within it.
    pub(super) async fn asked(
        self: Arc<Self>,
        asker: String,
        quest: String,
        name: Option<String>,
    ) -> Result<Hypha, String> {
        self.asked_for_one((asker, None), quest, name).await
    }

    /// [`Self::asked`], where the asker is the end of a link that says
    /// `named` asked, whom the log names beside it
    /// ([`Self::told_named`]); an ask told to ask again is said of
    /// the end alone.
    ///
    /// # Errors
    ///
    /// As [`Self::asked`].
    async fn asked_for_one(
        self: Arc<Self>,
        (asker, named): (String, Option<AskedBy>),
        quest: String,
        name: Option<String>,
    ) -> Result<Hypha, String> {
        let what = asked_for(name.as_deref());
        let turn = Arc::clone(&self.reading).acquire_owned();
        let Ok(Ok(turn)) = tokio::time::timeout(self.patience, turn).await else {
            self.told(format!(
                "mycelium: {asker} asked for {what} while {READING_AT_ONCE} were being read, \
                 and was told to ask again"
            ));
            return Err(BUSY.to_owned());
        };
        let (reader, by) = (Arc::clone(&self), asker.clone());
        let read = move || {
            let _turn = turn;
            reader.answered((&by, named.as_ref()), &quest, name.as_deref())
        };
        let reading = tokio::task::spawn_blocking(read);
        let Ok(read) = tokio::time::timeout(self.patience, reading).await else {
            self.told(format!(
                "mycelium: {asker} asked for {what} the quest store was slow to give, and \
                 was told to ask again"
            ));
            return Err(SLOW.to_owned());
        };
        read.map_err(|error| format!("the read of {what} stopped: {error}"))?
    }

    /// The document `name` of the quest `quest`, as `asker` asked for
    /// it, with the quest's record: whole, or kept and why. The log says
    /// who asked for which and how it went, never what it holds.
    ///
    /// # Errors
    ///
    /// When this node holds no such quest, when its hypha names no such
    /// document, when the document isn't text, and when the store can't
    /// be read now.
    #[cfg(test)]
    pub(super) fn got(&self, asker: &str, quest: &str, name: &str) -> Result<Hypha, String> {
        self.answered((asker, None), quest, Some(name))
    }

    /// The record of the quest `quest` alone, as `asker` asked for it,
    /// which the log says as it says a document asked for.
    ///
    /// # Errors
    ///
    /// When this node holds no such quest, and when the store can't be
    /// read now.
    #[cfg(test)]
    pub(super) fn record(&self, asker: &str, quest: &str) -> Result<Hypha, String> {
        self.answered((asker, None), quest, None)
    }

    /// [`Self::got`] where a document is named, else [`Self::record`],
    /// the log naming beside `asker` whom a link's end says asked.
    fn answered(
        &self,
        (asker, named): (&str, Option<&AskedBy>),
        quest: &str,
        name: Option<&str>,
    ) -> Result<Hypha, String> {
        let answered = self.read(quest, name);
        let (what, alone, name) = (asked_for(name), name.is_none(), name.unwrap_or_default());
        // What an asker names is said only once the node is known to
        // hold it: a quest as its index holds it, a document as its
        // hypha names it. A shape is the node's own word for what
        // it found, never what it found.
        let which = match &answered {
            Err(Missing::Quest) => "a quest this node doesn't hold",
            // The store may fold case, so the id is as the asker spelt
            // it and no word of the store's.
            Err(Missing::Index) if alone => "the record of a quest its index doesn't hold",
            Err(Missing::Index) => "a document of a quest its index doesn't hold",
            Err(Missing::Document) => &format!("a document {quest} doesn't name"),
            Err(Missing::Text) => &format!("{quest}'s {name}, which isn't text"),
            Err(Missing::Store(error)) => {
                &format!("{what} while the quest store can't be read: {error}")
            }
            Ok(Sent::Record(_)) => &format!("{quest}'s record, which was sent"),
            Ok(Sent::Open(_, open)) if open.home => {
                &format!("{quest}'s open view, sent less its documents, which it keeps home")
            }
            Ok(Sent::Open(_, _)) => &format!("{quest}'s open view, which was sent"),
            Ok(Sent::Whole(_, _)) => &format!("{quest}'s {name}, which was sent"),
            Ok(Sent::Home(_)) => &format!("a document of {quest}, which keeps its documents home"),
            Ok(Sent::Long(_)) => {
                &format!("{quest}'s {name}, kept since it is past {MOST_SENT} bytes")
            }
            Ok(Sent::Token(_, shape)) => &format!(
                "{quest}'s {name}, kept since it holds something shaped like a token: {shape}"
            ),
        };
        let did = format!("asked for {which}");
        match named {
            Some(named) => self.told_named(asker, named, &did),
            None => self.told(format!("mycelium: {asker} {did}")),
        }
        answered
            .map(Sent::answer)
            .map_err(|missing| missing.said().to_owned())
    }

    /// Says `line` on the node's log unless it said the same within the
    /// last minute and still remembers it: who asked for which is said
    /// once, however often it is asked.
    fn told(&self, line: String) {
        let mut recent = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        recent.retain(|(_, at)| at.elapsed() < TOLD_AGAIN);
        if recent.iter().any(|(said, _)| *said == line) {
            return;
        }
        said!("{line}");
        if recent.len() == TOLD_MOST {
            recent.pop_front();
        }
        recent.push_back((line, Instant::now()));
    }

    /// Says on the node's log that `asker`, the end of a link that says
    /// `named` asked, `did` something: with both names on
    /// [`NAMED_A_MINUTE`] lines a minute for each machine named, and
    /// past them with the machine's alone, as any line is said
    /// ([`Self::told`]). A line said within the last minute isn't said
    /// again and takes no place of the machine's.
    fn told_named(&self, asker: &str, named: &AskedBy, did: &str) {
        let AskedBy { machine, by } = named;
        let word = "by its link's end's word";
        let line = format!("mycelium: {asker}, for {by:?} of {machine:?} {word}, {did}");
        let now = tokio::time::Instant::now();
        let mut lately = self.named.lock().unwrap_or_else(PoisonError::into_inner);
        lately.retain(|(_, _, at)| now.duration_since(*at) < TOLD_AGAIN);
        if lately.iter().any(|(_, said, _)| *said == line) {
            return;
        }
        let its = lately.iter().filter(|(of, _, _)| of == machine);
        if its.count() < NAMED_A_MINUTE {
            said!("{line}");
            lately.push_back((machine.clone(), line, now));
            return;
        }
        drop(lately);
        self.told(format!(
            "mycelium: {asker}, for one of {machine:?} past {NAMED_A_MINUTE} lines a minute \
             {word}, {did}"
        ));
    }

    /// The quest `quest`'s record, with its document `name` where one
    /// is named, or what is missing. The store is looked at first, as
    /// a get of the kind looks at it.
    fn read(&self, quest: &str, name: Option<&str>) -> Result<Sent, Missing> {
        let store = self.store.as_deref().ok_or(Missing::Quest)?;
        if !forage::is_quest_id(quest) {
            return Err(Missing::Quest);
        }
        self.hyphae.ready(Instant::now());
        let record = self
            .hyphae
            .records()
            .remove(&daemon::key(hyphae::KIND, quest))
            .map(|record| record.value());
        sent(store, record, quest, name)
    }
}

/// What an ask names: a document, or with none named its quest's
/// record, in the log's words.
fn asked_for(name: Option<&str>) -> &'static str {
    match name.map(View::named) {
        Some(Some(View::Open)) => "a quest's open view",
        Some(Some(View::Cell)) => "the view of a cell",
        Some(Some(View::Cells)) => "the view of a machine's cells",
        Some(None) => "a document",
        None => "a quest's record",
    }
}

/// What an ask is answered: the quest's record, and the document or
/// why it stays.
#[derive(Debug)]
enum Sent {
    /// The record alone, as asked for.
    Record(Value),
    /// The quest's open view, as asked for.
    Open(Value, Box<Open>),
    /// The document, whole.
    Whole(Value, String),
    /// The quest keeps its documents home.
    Home(Value),
    /// The document is past [`MOST_SENT`].
    Long(Value),
    /// The document holds something shaped like a token, and which
    /// shape, in the node's own words.
    Token(Value, &'static str),
}

impl Sent {
    /// It as the wire says it.
    fn answer(self) -> Hypha {
        let (record, document) = match self {
            Self::Record(record) => (record, None),
            Self::Open(record, open) => (record, Some(Document::Open(open))),
            Self::Whole(record, text) => (record, Some(Document::Said(text))),
            Self::Home(record) => (record, Some(Document::Kept(Kept::Home))),
            Self::Long(record) => (record, Some(Document::Kept(Kept::Long))),
            Self::Token(record, _) => (record, Some(Document::Kept(Kept::Token))),
        };
        Hypha { record, document }
    }
}

/// The document `name` of the quest `quest` in `store`, whose hypha the
/// index held as `record`, if it held one; or that record alone, where
/// no document is named, once the store is seen to hold the quest
/// still. Nothing the record says is trusted to still be so: each name
/// is opened from the folder holding it, as what it is.
fn sent(
    store: &Path,
    record: Option<Value>,
    quest: &str,
    name: Option<&str>,
) -> Result<Sent, Missing> {
    let (folder, readme) = opened(store, quest)?;
    // The store holds the quest. Where the index doesn't, a look is
    // under way or the quest is past the most it holds: neither says
    // the quest isn't there.
    let record = record.ok_or(Missing::Index)?;
    let Some(name) = name else {
        return Ok(Sent::Record(record));
    };
    if View::named(name) == Some(View::Open) {
        return open::view(&folder, readme, record);
    }
    if marked_home(readme)? {
        return Ok(Sent::Home(record));
    }
    let names = |document: &Value| document["name"].as_str() == Some(name);
    if !record["documents"]
        .as_array()
        .is_some_and(|documents| documents.iter().any(names))
    {
        return Err(Missing::Document);
    }
    Ok(match text_of(&folder, name)? {
        Text::Said(text) => Sent::Whole(record, text),
        Text::Long => Sent::Long(record),
        Text::Token(shape) => Sent::Token(record, shape),
    })
}

/// What a document a quest's hypha names holds, read within the terms
/// every document is sent on.
enum Text {
    /// Its text, whole.
    Said(String),
    /// It is past [`MOST_SENT`].
    Long,
    /// It holds something shaped like a token, and which shape.
    Token(&'static str),
}

/// What the document `name`, which its quest's hypha names, holds in
/// the quest's `folder`: opened from the folder holding it and never
/// through a link, read to [`MOST_SENT`] at most, and kept where its
/// name or its text holds something shaped like a token.
fn text_of(folder: &fs::File, name: &str) -> Result<Text, Missing> {
    let (within, file) = name
        .rsplit_once('/')
        .map_or((None, name), |(within, file)| (Some(within), file));
    if crate::carry::secrets::names_a_secret(file) {
        return Ok(Text::Token("its name says it holds a secret"));
    }
    let within = match within {
        Some(within) => &folder_in(folder, within)?.ok_or(Missing::Document)?,
        None => folder,
    };
    let document = file_in(within, file)?.ok_or(Missing::Document)?;
    let mut bytes = Vec::new();
    document.take(MOST_SENT + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).is_ok_and(|read| read > MOST_SENT) {
        return Ok(Text::Long);
    }
    // Text written two bytes a letter holds a byte of nothing between
    // each, which would hide every shape from the walk.
    if bytes.contains(&0) {
        return Err(Missing::Text);
    }
    let text = String::from_utf8(bytes).map_err(|_| Missing::Text)?;
    Ok(match shape_of(&text) {
        Some(shape) => Text::Token(shape),
        None => Text::Said(text),
    })
}

/// The folder of the quest `quest` in `store` and its README, each
/// opened from the folder holding it and never through a link.
fn opened(store: &Path, quest: &str) -> Result<(fs::File, fs::File), Missing> {
    let root = root_at(store)?.ok_or(Missing::Quest)?;
    let folder = folder_in(&root, quest)?.ok_or(Missing::Quest)?;
    let readme = file_in(&folder, "README.md")?.ok_or(Missing::Quest)?;
    Ok((folder, readme))
}

/// Whether `readme`, as [`opened`], keeps its quest's documents home.
fn marked_home(readme: fs::File) -> Result<bool, Missing> {
    let mut front = Vec::new();
    readme.take(README_READ).read_to_end(&mut front)?;
    Ok(keeps_home(&front))
}

/// Whether a README that would land on this machine's disk holding
/// `readme` says the mark that keeps its quest's documents home,
/// read as far in as [`marked_home`] reads one opened, but for what
/// can't be known: only a front matter that closes with the mark
/// inside it says it. For the share, which takes from a worker no
/// README that would leave this machine's without a mark it says
/// ([`readme_says_home`]): a worker's that holds nothing, is no text
/// or leaves its front matter open keeps none, since whoever closes
/// it may leave none.
///
/// It is read as written, and never as a person sees it ([`front`]):
/// what lands here crosses to other machines unweighed, and one on
/// another build reads a mark behind a letter that can't be seen, or
/// past a line end only some readers keep, as none. So a worker puts
/// no mark every build reads out for one this build alone reads, and
/// whatever says the mark here says it to every answer.
pub(crate) fn text_says_home(readme: &[u8]) -> bool {
    let most = usize::try_from(README_READ).unwrap_or(usize::MAX);
    let readme = &readme[..readme.len().min(most)];
    if readme.contains(&0) {
        return false;
    }
    let readme = String::from_utf8_lossy(readme);
    matches!(front(&readme, written, false).marked, Marked::Said)
}

/// What the README of a quest on this machine's disk says of the
/// mark that keeps the quest's documents home ([`readme_says_home`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OnDisk {
    /// The mark, or a README of which it can't be known that it
    /// holds none.
    Marked,
    /// No mark: its front matter closes without one, it is text
    /// with no front matter, or no README is there.
    Unmarked,
    /// Nothing certain, and no mark read: it holds nothing, is cut
    /// short before any mark, or is no text with no whole line that
    /// says one.
    Unsure,
}

/// What the README of the quest `quest` in `store` says of the mark,
/// opened as an answer opens it ([`opened`]) and read as far in. One
/// whose front matter is left open, or that holds a byte of nothing,
/// says it where a whole line read does, as one cut short after its
/// mark: the mark is plainly on the disk. So does one that runs past
/// what is read with nothing certain in it, as a front matter longer
/// than that: what lies past can't be known to hold no mark. One
/// that holds nothing, is cut short before any mark, or is no text
/// with no whole line that says it, says nothing
/// certain, though an answer keeps its quest home: none is there to
/// take off, and what is written over it mends it. One that isn't
/// there or is a link says none.
///
/// # Errors
///
/// A store that can't be read now says neither, and is its error.
pub(crate) fn readme_says_home(store: &Path, quest: &str) -> std::io::Result<OnDisk> {
    // What is no quest's id is opened nowhere.
    if !forage::is_quest_id(quest) {
        return Ok(OnDisk::Unmarked);
    }
    let said = || -> Result<OnDisk, Missing> {
        let mut front = Vec::new();
        let readme = opened(store, quest)?.1;
        readme.take(README_READ).read_to_end(&mut front)?;
        let past = u64::try_from(front.len()).is_ok_and(|read| read >= README_READ);
        Ok(match mark_in(&front) {
            Marked::Said => OnDisk::Marked,
            Marked::Unknown { line } if line || past => OnDisk::Marked,
            Marked::Unknown { .. } => OnDisk::Unsure,
            Marked::Unsaid => OnDisk::Unmarked,
        })
    };
    match said() {
        Ok(said) => Ok(said),
        Err(Missing::Store(error)) => Err(error.into()),
        Err(_) => Ok(OnDisk::Unmarked),
    }
}

/// Whether the quest `quest` in `store` keeps its documents home, for
/// a link answering a quest to an end it wasn't given, whose record
/// names them: asked before any node is, by the reading this node's
/// own answer takes ([`marked_home`]). What can't be read keeps them:
/// an id that is no quest's, a quest or a store that isn't there, a
/// README that is a link or won't open.
pub(crate) fn kept_home(store: &Path, quest: &str) -> bool {
    let marked = || marked_home(opened(store, quest)?.1);
    !forage::is_quest_id(quest) || marked().unwrap_or(true)
}

/// Whether `file`, standing in one of a quest's folders of documents,
/// is named as a document a hypha names and an ask by name is
/// answered: a plain name shaped like no token before its `.md`, as
/// the walk lists one, that says no secret ([`text_of`]). For the
/// share, which sends the machine that keeps copies no file an open
/// view would not read.
pub(crate) fn names_a_document(file: &str) -> bool {
    let plain = |stem: &str| forage::is_quest_id(stem) && shape_of(stem).is_none();
    !crate::carry::secrets::names_a_secret(file) && file.strip_suffix(".md").is_some_and(plain)
}

/// Whether `text`, all a document holds, is what one asked for by name
/// is answered whole ([`text_of`]): no longer than [`MOST_SENT`], text
/// with no byte of nothing in it, and nothing in it shaped like a
/// token. For the share, as [`names_a_document`] is.
pub(crate) fn says_whole(text: &[u8]) -> bool {
    u64::try_from(text.len()).is_ok_and(|long| long <= MOST_SENT)
        && !text.contains(&0)
        && std::str::from_utf8(text).is_ok_and(|text| shape_of(text).is_none())
}

/// What an ask for a document found missing.
#[derive(Debug)]
enum Missing {
    /// The quest: this node's store holds none by that id.
    Quest,
    /// The quest's hypha: the store holds the quest and the index
    /// doesn't, yet or at all.
    Index,
    /// The document: the quest's hypha names none by that name, or it
    /// went since the hypha was read.
    Document,
    /// Its text: it isn't text.
    Text,
    /// The store: it is there and can't be read now.
    Store(Errno),
}

impl Missing {
    /// What the asker is told.
    const fn said(&self) -> &'static str {
        match self {
            Self::Quest => "this node holds no such quest",
            Self::Index => "this node's store holds that quest and its index doesn't; ask again",
            Self::Document => "the quest's hypha names no such document",
            Self::Text => "the document isn't text",
            Self::Store(_) => "the quest store can't be read now; ask again",
        }
    }
}

impl From<Errno> for Missing {
    fn from(error: Errno) -> Self {
        Self::Store(error)
    }
}

impl From<std::io::Error> for Missing {
    fn from(error: std::io::Error) -> Self {
        Self::Store(Errno::from_io_error(&error).unwrap_or(Errno::IO))
    }
}

/// `found`, or none where the name isn't what was looked for there:
/// absent, a link or no folder. Any other failure says the store can't
/// be read now, which is no word on what it holds: so of a name this
/// account may not open, which the index passes over and its hypha may
/// still name, having only measured it.
fn if_there<T>(found: Result<T, Errno>) -> Result<Option<T>, Errno> {
    match found {
        Ok(found) => Ok(Some(found)),
        Err(Errno::NOENT | Errno::NOTDIR | Errno::LOOP | Errno::MLINK | Errno::NAMETOOLONG) => {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

/// How a folder is opened: as a folder and never through a link.
const AS_FOLDER: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

/// The store at `path`, opened as the index opens it: wherever its
/// owner's path leads, since that path is the owner's own word; every
/// name below it is opened from the folder holding it. None only where
/// nothing is there: a store that is there and is no folder, or isn't
/// this account's to read, can't be read, which says nothing of what
/// it holds.
fn root_at(path: &Path) -> Result<Option<fs::File>, Errno> {
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
    match rustix::fs::open(path, flags, Mode::empty()) {
        Ok(root) => Ok(Some(fs::File::from(root))),
        Err(Errno::NOENT) => Ok(None),
        Err(error) => Err(error),
    }
}

/// The folder named `name` in `folder`, or none when it is a link or no
/// folder.
fn folder_in(folder: &fs::File, name: &str) -> Result<Option<fs::File>, Errno> {
    let opened = rustix::fs::openat(folder, name, AS_FOLDER, Mode::empty());
    Ok(if_there(opened)?.map(fs::File::from))
}

/// The regular file named `name` in `folder`, opened never through a
/// link and without waiting on a writer, or none when it isn't one.
fn file_in(folder: &fs::File, name: &str) -> Result<Option<fs::File>, Errno> {
    let flags = OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC;
    let Some(opened) = if_there(rustix::fs::openat(folder, name, flags, Mode::empty()))? else {
        return Ok(None);
    };
    let file = fs::File::from(opened);
    let regular = file.metadata().is_ok_and(|meta| meta.file_type().is_file());
    Ok(regular.then_some(file))
}

/// Whether a quest's README, of which `readme` is the beginning, marks
/// it to keep its documents home: its front matter, found where a
/// person reading it sees one ([`front`]), blank lines before it or
/// not, says `documents: home`. The mark is looked for in each
/// line, as it is written and as it is seen, and through no reader of
/// YAML, which would pass over
/// a key it reads another way than its writer meant: a mark misspelt,
/// quoted, indented or said on the line after its key is a mark still,
/// so any word said for `documents`, in any case, keeps them
/// ([`marks`]). So does a README whose front matter doesn't close
/// within what was read, one that holds nothing, as one caught being
/// written does, and one written two bytes a letter: what each would
/// have said can't be known.
fn keeps_home(readme: &[u8]) -> bool {
    !matches!(mark_in(readme), Marked::Unsaid)
}

/// What the beginning of a README says of the mark that keeps its
/// quest's documents home ([`mark_in`]).
enum Marked {
    /// A word for `documents`, in a front matter that closes.
    Said,
    /// None: its front matter closes without one, or it has text and
    /// no front matter.
    Unsaid,
    /// Nothing certain: it holds nothing, is no text, or its front
    /// matter doesn't close within what was read.
    Unknown {
        /// Whether a whole line read after the front matter opened
        /// says a word for `documents`.
        line: bool,
    },
}

/// What a README of which `readme` is the beginning says of the mark,
/// as [`keeps_home`] reads one. Of a front matter that doesn't close
/// within what was read the last line may be cut short, and says
/// nothing. One that holds a byte of nothing is no text, so nothing
/// is certain of it, and no line of it is trusted to open or close a
/// front matter: with each such byte taken out, every whole line is
/// read for what it says, so a byte on the opening line, a line that
/// reads as closing the front matter above the mark, and a README
/// written two bytes a letter each hide no line that says the mark.
///
/// A README of text is read first with a line ended as any writer of
/// one ends it, and no further than the line that closes its front
/// matter, or than its first line that isn't blank where that opens
/// none. Where a line end only some readers keep stands in what was
/// read so, a wider one ([`ENDS`]) or a return with no line fed after
/// it, a person may see another front matter than that reading did:
/// it is read again as each other reader ends a line ([`others`]),
/// and what any reading finds stands, so the others only add. A
/// reader may keep some of the wider line ends and not others, so
/// none of the readings is sure where the front matter closes: where
/// none finds a mark, a whole line that says one says nothing
/// certain and not none.
///
/// A front matter that closes with no such line end through its
/// closing line is read by every such reader as it is here: each
/// opens it on the same line and closes it no later, so what lies
/// below it is read by none, whatever line end stands there. One
/// whose closing line is the last thing read, where the read ran to
/// its bound, closes nothing, and a first line that isn't blank and
/// is the last thing read there opens nothing certain: either may be
/// cut short ([`Front::within`]).
fn mark_in(readme: &[u8]) -> Marked {
    let text = !readme.contains(&0);
    let past = u64::try_from(readme.len()).is_ok_and(|read| read >= README_READ);
    let readme = String::from_utf8_lossy(readme);
    if !text {
        let line = whole(&readme.replace('\0', ""));
        return Marked::Unknown { line };
    }
    let first = front(&readme, written, true);
    let odd = lone_return(&readme, first.through) || readme[..first.through].contains(ENDS);
    let mut marked = first.within(past);
    if !odd || matches!(marked, Marked::Said) {
        return marked;
    }
    for ends in others(&readme) {
        marked = marked.or(front(&readme, ends, true).within(past));
    }
    match marked {
        Marked::Said => Marked::Said,
        Marked::Unknown { line } => Marked::Unknown {
            line: line || whole(&readme),
        },
        Marked::Unsaid if whole(&readme) => Marked::Unknown { line: true },
        Marked::Unsaid => Marked::Unsaid,
    }
}

impl Marked {
    /// What two readings of one README say between them: a mark
    /// either finds stands, and where neither finds one, what either
    /// left uncertain is uncertain, a line that says the mark under
    /// either saying it.
    fn or(self, other: Self) -> Self {
        match (self, other) {
            (Self::Said, _) | (_, Self::Said) => Self::Said,
            (Self::Unknown { line }, Self::Unknown { line: other }) => Self::Unknown {
                line: line || other,
            },
            (Self::Unknown { line }, Self::Unsaid) | (Self::Unsaid, Self::Unknown { line }) => {
                Self::Unknown { line }
            }
            (Self::Unsaid, Self::Unsaid) => Self::Unsaid,
        }
    }
}

/// Whether a whole line of `text` says a word for `documents`
/// ([`says`]), its lines ended as a writer ends them or as any other
/// reader of it does ([`others`]): the last under each may be cut
/// short, and says nothing.
fn whole(text: &str) -> bool {
    let whole = |ends: Ends| {
        let lines: Vec<&str> = text.split(ends).collect();
        says(&lines[..lines.len().saturating_sub(1)], true)
    };
    whole(written) || others(text).any(whole)
}

/// How each reader of `text` that reads it otherwise than as written
/// ends a line: at each wider line end too where it holds one
/// ([`ENDS`]); where one is fed alone, where it holds a return with
/// no line fed after it; and where it holds both, at a line fed and
/// at each wider one and at no return alone.
fn others(text: &str) -> impl Iterator<Item = Ends> {
    let (wide, lone) = (text.contains(ENDS), lone_return(text, text.len()));
    let each: [(bool, Ends); 3] = [(wide, ends), (lone, fed), (wide && lone, apart)];
    each.into_iter()
        .filter_map(|(stands, ends)| stands.then_some(ends))
}

/// Whether `text` holds, within its first `through` bytes, a return
/// with no line fed after it: a line end to a writer of one kind and
/// none to a reader of another, which draws what follows over the
/// line.
fn lone_return(text: &str, through: usize) -> bool {
    let bytes = text.as_bytes();
    bytes
        .iter()
        .take(through)
        .enumerate()
        .any(|(at, byte)| *byte == b'\r' && bytes.get(at + 1) != Some(&b'\n'))
}

/// Where a reader of text may end a line and a writer of a README
/// seldom does: a line or page fed, a file, group or record set
/// apart, a next line, and a line or paragraph set apart.
const ENDS: [char; 8] = [
    '\u{b}', '\u{c}', '\u{1c}', '\u{1d}', '\u{1e}', '\u{85}', '\u{2028}', '\u{2029}',
];

/// Whether a letter ends a line, to one reader of text.
type Ends = fn(char) -> bool;

/// Whether `letter` ends a line to any reader of text ([`ENDS`]).
fn ends(letter: char) -> bool {
    written(letter) || ENDS.contains(&letter)
}

/// Whether `letter` ends a line as a writer of a README ends one: a
/// line fed or a return.
fn written(letter: char) -> bool {
    matches!(letter, '\n' | '\r')
}

/// Whether `letter` is a line fed, the one line end every reader of
/// text keeps.
fn fed(letter: char) -> bool {
    letter == '\n'
}

/// Whether `letter` ends a line to a reader that ends one at each
/// wider line end ([`ENDS`]) and where one is fed, and none at a
/// return alone.
fn apart(letter: char) -> bool {
    fed(letter) || ENDS.contains(&letter)
}

/// The lines of a text, each ended where `ends` says, taken one at a
/// time so a reading stops where it has read enough.
struct Lines<'a> {
    /// What is yet to be taken, or none once the last line was.
    rest: Option<&'a str>,
    /// Whether a letter ends a line.
    ends: Ends,
}

impl Lines<'_> {
    /// How many bytes of `text`, whose lines these are, were taken.
    fn taken(&self, text: &str) -> usize {
        text.len() - self.rest.map_or(0, str::len)
    }
}

impl<'a> Iterator for Lines<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let rest = self.rest?;
        #[cfg(test)]
        LINES_TAKEN.with(|taken| taken.set(taken.get() + 1));
        let Some(at) = rest.find(self.ends) else {
            self.rest = None;
            return Some(rest);
        };
        let end = rest[at..].chars().next().map_or(0, char::len_utf8);
        self.rest = Some(&rest[at + end..]);
        Some(&rest[..at])
    }
}

#[cfg(test)]
thread_local! {
    /// How many lines the readings on this thread took from a text,
    /// for a test of how far in a README is read.
    static LINES_TAKEN: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many lines the readings on this thread have taken, and none
/// from here on, for a test that counts them.
#[cfg(test)]
fn lines_taken() -> usize {
    LINES_TAKEN.with(std::cell::Cell::take)
}

/// Whether `letter` is one a person reading can't see: a control
/// other than a tab, what draws as nothing ([`forage::unseen`]), a
/// mark of which way the text runs ([`forage::turns_direction`]), or
/// a braille cell with no dot raised, which draws as a space.
fn hidden(letter: char) -> bool {
    (letter.is_control() && letter != '\t')
        || forage::unseen(letter)
        || forage::turns_direction(letter)
        || letter == forage::BRAILLE_BLANK
}

/// What `text`, a README's, says of the mark ([`mark_in`]), its
/// lines ended where `ends` says and taken no further than the one
/// that closes its front matter ([`Lines`]): its front matter opens
/// at the first line that isn't blank where that line is `---`. Read
/// as `seen`, each is read with what a person can't see
/// taken off it ([`hidden`]) and a line of any spaces is blank, so a
/// front matter a person sees is one read here: a letter of no width
/// above or on its opening hides it from no answer, and a mark laid
/// in it after is a mark, its key read so too ([`says`]). Read as
/// written, only a mark of byte order is taken off, as every build
/// reads one ([`text_says_home`]). The line that closes it is read
/// as written either way, so none closes it that didn't.
fn front(text: &str, ends: Ends, seen: bool) -> Front {
    let mut lines = Lines {
        rest: Some(text),
        ends,
    };
    let blank = |line: &str| {
        if seen {
            line.chars()
                .all(|letter| hidden(letter) || letter.is_whitespace())
        } else {
            line.trim_matches(['\u{feff}', ' ', '\t']).is_empty()
        }
    };
    let opens = |line: &str| {
        if !seen {
            return line.trim_start_matches('\u{feff}').trim_end() == "---";
        }
        let shown: String = line.chars().filter(|letter| !hidden(*letter)).collect();
        shown.trim_end() == "---"
    };
    let Some(first) = lines.by_ref().find(|line| !blank(line)) else {
        let marked = Marked::Unknown { line: false };
        return Front::open(marked, text);
    };
    if !opens(first) {
        return Front {
            marked: Marked::Unsaid,
            through: lines.taken(text),
            cut: lines.rest.is_none(),
        };
    }
    let mut inside = Vec::new();
    let closed = lines.by_ref().any(|line| {
        let closes = line.trim_end() == "---";
        if !closes {
            inside.push(line);
        }
        closes
    });
    if !closed {
        // The last line read may be cut short.
        inside.pop();
        let line = says(&inside, seen);
        return Front::open(Marked::Unknown { line }, text);
    }
    let marked = if says(&inside, seen) {
        Marked::Said
    } else {
        Marked::Unsaid
    };
    Front {
        marked,
        through: lines.taken(text),
        cut: lines.rest.is_none(),
    }
}

/// What one reading of a README found ([`front`]).
struct Front {
    /// What it says of the mark.
    marked: Marked,
    /// How many bytes of the README it read to say so: through the
    /// line that closes the front matter, through the first line
    /// that isn't blank where that opens none, or all of it.
    through: usize,
    /// Whether the last line it read, the one that closed a front
    /// matter or the first that isn't blank and opened none, was the
    /// last of the text, with no line end after it.
    cut: bool,
}

impl Front {
    /// What a reading of all of `text` found that closed no front
    /// matter.
    fn open(marked: Marked, text: &str) -> Self {
        Self {
            marked,
            through: text.len(),
            cut: false,
        }
    }

    /// What it says of the mark where the README was read as far as
    /// is read, or `past` that: a line that closed its front matter
    /// as the last thing read may be cut short there and close
    /// nothing, and one that opened none so may be the beginning of
    /// one that does, so a reading that ended on such a line with no
    /// mark says nothing certain and not none.
    fn within(self, past: bool) -> Marked {
        match self.marked {
            Marked::Unsaid if self.cut && past => Marked::Unknown { line: false },
            marked => marked,
        }
    }
}

/// Whether a line of `lines` says a word for `documents` ([`marks`]),
/// as written or, read as `seen`, with what a person can't see taken
/// off each ([`hidden`]): a key a person reads is a key, whatever
/// letter of no width is laid in it. The lines are walked once from
/// the last, each with the next that isn't blank, so a README of
/// blank lines costs no more than its length.
fn says(lines: &[&str], seen: bool) -> bool {
    let walk = |lines: &[&str]| {
        let (mut said, mut after) = (false, None);
        for line in lines.iter().rev() {
            said = said || marks(line, after);
            if !line.trim().is_empty() {
                after = Some(*line);
            }
        }
        said
    };
    if walk(lines) {
        return true;
    }
    let unseen = |letter: char| hidden(letter) || matches!(letter, '\u{2028}' | '\u{2029}');
    if !seen || !lines.iter().any(|line| line.contains(unseen)) {
        return false;
    }
    let shown =
        |line: &&str| -> String { line.chars().filter(|letter| !unseen(*letter)).collect() };
    let shown: Vec<String> = lines.iter().map(shown).collect();
    walk(&shown.iter().map(String::as_str).collect::<Vec<_>>())
}

/// Whether `line` of a front matter says a word for `documents`, the
/// line `after` it being the next that isn't blank: the key, in any
/// case, quoted or not, wherever on the line it stands, then a `:` and
/// any word but YAML's null; or no word there and `after` set in from
/// it or opening a list, where the word is said below its key. A line
/// costs no more than its length however often it holds the key: one
/// that begins no word is passed over unread, and the word after one
/// is read once, as far as what ends it.
fn marks(line: &str, after: Option<&str>) -> bool {
    const KEY: &str = "documents";
    let lower = line.to_ascii_lowercase();
    let quotes = ['"', '\''];
    lower.match_indices(KEY).any(|(at, _)| {
        let begins = lower[..at]
            .chars()
            .next_back()
            .is_none_or(|before| !before.is_alphanumeric() && before != '_' && before != '-');
        if !begins {
            return false;
        }
        let rest = lower[at + KEY.len()..].trim_start_matches(quotes);
        let Some(said) = rest.trim_start_matches([' ', '\t']).strip_prefix(':') else {
            return false;
        };
        // A `#` after a blank begins a note, and a `,` the next key of
        // front matter written on one line.
        let ends = said.char_indices().find(|(at, ends)| {
            *ends == ',' || (matches!(*ends, ' ' | '\t') && said[*at + 1..].starts_with('#'))
        });
        let said = ends.map_or(said, |(at, _)| &said[..at]);
        let said = said.trim_end_matches(|c: char| c.is_whitespace() || c == '}' || c == ']');
        let said = said.trim_matches(|c: char| c.is_whitespace() || quotes.contains(&c));
        let nothing = said.is_empty() || said == "null" || said == "~";
        let below = after.is_some_and(|after| after.starts_with([' ', '\t', '-']));
        !nothing || below
    })
}

/// How many bytes from `at` on `fits` holds of, counting no further
/// than `most`.
fn run(bytes: &[u8], at: usize, most: usize, fits: impl Fn(u8) -> bool) -> usize {
    bytes.get(at..).map_or(0, |rest| {
        rest.iter()
            .take(most)
            .take_while(|byte| fits(**byte))
            .count()
    })
}

/// Whether `at` begins a word: nothing, or no letter or digit, is before
/// it.
fn begins_word(bytes: &[u8], at: usize) -> bool {
    at.checked_sub(1)
        .and_then(|before| bytes.get(before))
        .is_none_or(|before| !before.is_ascii_alphanumeric())
}

/// A letter or digit.
const fn plain(byte: u8) -> bool {
    byte.is_ascii_alphanumeric()
}

/// A letter or digit of a token's body, or `-` or `_`.
const fn of_a_token(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
}

/// A capital or a digit.
const fn capital(byte: u8) -> bool {
    byte.is_ascii_uppercase() || byte.is_ascii_digit()
}

/// A token told by how it opens: what it opens with, how many more
/// follow at the least, and what those are.
type Opened = (&'static [u8], usize, fn(u8) -> bool);

/// The tokens told by how they open, at a word's start.
const OPENED: [Opened; 20] = [
    // A key some services mint.
    (b"sk-", 20, of_a_token),
    // A payments service's secret and restricted keys.
    (b"sk_live_", 16, plain),
    (b"sk_test_", 16, plain),
    (b"rk_live_", 16, plain),
    (b"rk_test_", 16, plain),
    // A cloud's access key, lasting and passing.
    (b"AKIA", 16, capital),
    (b"ASIA", 16, capital),
    // Another cloud's key, and its token for a signed-in account.
    (b"AIza", 35, of_a_token),
    (b"ya29.", 20, of_a_token),
    // A forge's own token, and a package index's.
    (b"glpat-", 20, of_a_token),
    (b"pypi-", 20, of_a_token),
    // Another forge's tokens, a package registry's and a model hub's,
    // each as long as it is minted: told by a prefix alone they need a
    // digit among their letters, which one in some hundreds lacks.
    (b"ghp_", 36, plain),
    (b"gho_", 36, plain),
    (b"ghu_", 36, plain),
    (b"ghs_", 36, plain),
    (b"ghr_", 36, plain),
    (b"github_pat_", 22, of_a_token),
    (b"npm_", 36, plain),
    (b"hf_", 34, plain),
    // A file-encryption tool's secret key.
    (b"AGE-SECRET-KEY-1", 20, capital),
];

/// Whether a token told by how it opens begins at `at`, a word's start:
/// one of [`OPENED`], or a chat service's, `xox`, a letter, a `-` and
/// ten or more. None is looked along further than its least.
fn opened_at(bytes: &[u8], at: usize) -> bool {
    let rest = &bytes[at..];
    let at_least =
        |from: usize, least: usize, fits: fn(u8) -> bool| run(bytes, from, least, fits) == least;
    let chat = rest.starts_with(b"xox")
        && bytes.get(at + 3).is_some_and(u8::is_ascii_lowercase)
        && bytes.get(at + 4) == Some(&b'-')
        && at_least(at + 5, 10, of_a_token);
    chat || OPENED.iter().any(|(opens, least, fits)| {
        rest.starts_with(opens) && at_least(at + opens.len(), *least, *fits)
    })
}

/// Whether a signed web token begins at `at`: two parts each beginning
/// `eyJ` and ten or more long, a `.` between. It is looked for only
/// where a run of a token's letters begins, so no run is walked from
/// each of its own letters.
fn signed_at(bytes: &[u8], at: usize) -> bool {
    let begins = at
        .checked_sub(1)
        .and_then(|before| bytes.get(before))
        .is_none_or(|before| !of_a_token(*before));
    if !begins || !bytes[at..].starts_with(b"eyJ") {
        return false;
    }
    let first = run(bytes, at, LONGEST_PART, of_a_token);
    let second = at + first + 1;
    first >= 10
        && bytes.get(at + first) == Some(&b'.')
        && bytes
            .get(second..)
            .is_some_and(|rest| rest.starts_with(b"eyJ"))
        && run(bytes, second, 10, of_a_token) == 10
}

/// Whether what a request's header carries begins at `at`, a word's
/// start: the word `bearer`, a space, and twenty or more unbroken with
/// a digit among them; or the word `basic`, a space, and twenty or more
/// of the letters a name and password are carried in, which no word
/// after it in a sentence is.
fn borne_at(bytes: &[u8], at: usize) -> bool {
    let opens = |word: &[u8]| {
        bytes
            .get(at..at + word.len())
            .is_some_and(|found| found.eq_ignore_ascii_case(word))
            .then_some(at + word.len())
    };
    if let Some(body) = opens(b"basic ") {
        let carried = |byte: u8| plain(byte) || b"+/=".contains(&byte);
        return run(bytes, body, 20, carried) == 20;
    }
    let Some(body) = opens(b"bearer ") else {
        return false;
    };
    let carried = |byte: u8| of_a_token(byte) || b"._~+/=".contains(&byte);
    let long = run(bytes, body, usize::MAX, carried);
    long >= 20 && bytes[body..body + long].iter().any(u8::is_ascii_digit)
}

/// Whether the address whose `://` ends at `at` carries a secret before
/// its `@`: a `:` and a password, after a name or none, as a remote
/// does that was given a token to push with; or a name alone that is
/// twenty or more long with a letter and a digit, as a token given for
/// the name is.
fn carries_a_password(bytes: &[u8], at: usize) -> bool {
    // A password holds whatever its writer put there but these, which
    // an address writes another way.
    let ends = |byte: u8| byte == b'/' || byte == b'@' || byte.is_ascii_whitespace();
    let named = run(bytes, at, LONGEST_PART, |byte| !ends(byte));
    if bytes.get(at + named) != Some(&b'@') {
        return false;
    }
    let named_as = &bytes[at..at + named];
    match named_as.iter().position(|byte| *byte == b':') {
        Some(colon) => colon + 1 < named,
        None => {
            named >= 20
                && named_as.iter().any(u8::is_ascii_digit)
                && named_as.iter().any(u8::is_ascii_alphabetic)
        }
    }
}

/// The shape of a token `text` holds, in the node's own words, if it
/// holds any: no document that does leaves this node. The shapes, few,
/// and each told in one walk of the text however it was written:
///
/// - a private key's opening line, `-----BEGIN` … `PRIVATE KEY`;
/// - a token minted with a prefix: a letter or digit, a `_`, then
///   [`PREFIXED`] or more letters and digits unbroken with both among
///   them, as a forge's and a shop's tokens are;
/// - a token told by how it opens ([`opened_at`]), at a word's start
///   and as long as it is minted;
/// - a signed web token: two runs each beginning `eyJ`, a `.` between;
/// - what a request's header carries: the word `bearer`, a space, and
///   twenty or more unbroken with a digit among them, or the word
///   `basic`, a space, and twenty or more letters, digits, `+`, `/`
///   and `=`;
/// - a web address carrying a password, `://name:word@`, or a token for
///   its name.
///
/// A commit's id, a checksum and a store path are none of these, so a
/// plan that names them is sent; one joined to a word by a `_`, and an
/// address written out with a password though it is nobody's, read as
/// tokens, since nothing tells them from one.
pub(super) fn shape_of(text: &str) -> Option<&'static str> {
    let bytes = text.as_bytes();
    let key = text.lines().any(|line| {
        line.split_once("-----BEGIN ")
            .is_some_and(|(_, rest)| rest.contains("PRIVATE KEY"))
    });
    if key {
        return Some("a private key");
    }
    (0..bytes.len()).find_map(|at| match bytes[at] {
        b'_' => {
            let long = run(bytes, at + 1, usize::MAX, plain);
            let body = &bytes[at + 1..at + 1 + long];
            let minted = at > 0
                && plain(bytes[at - 1])
                && long >= PREFIXED
                && body.iter().any(u8::is_ascii_digit)
                && body.iter().any(u8::is_ascii_alphabetic);
            minted.then_some("a token minted with a prefix")
        }
        b':' if bytes[at..].starts_with(b"://") => {
            carries_a_password(bytes, at + 3).then_some("an address carrying a password")
        }
        _ if signed_at(bytes, at) => Some("a signed web token"),
        _ if !begins_word(bytes, at) => None,
        _ if opened_at(bytes, at) => Some("a token told by how it opens"),
        _ => borne_at(bytes, at).then_some("what a request's header carries"),
    })
}

impl<S: Store> Shared<S> {
    /// The answer to a client of this node's own socket asking for the
    /// quest `quest`, and its document `name` where it names one, the
    /// log naming it as the kernel does: its process, its account and
    /// its control group, which says what it was long after the
    /// process is gone. The end of a link is such a client, and the
    /// machine and session it says asked (`asked_by`) are written
    /// beside it as its word ([`Documents::told_named`]), each cut to
    /// one line of [`NAMED_MOST`] letters. Said by any asker that is
    /// no link's end ([`Self::no_links_end_because`]) they are
    /// dropped, so no session is written of as a link's end is, and
    /// the log says why, once a minute as any line. They are for the
    /// log alone: who is answered, and what, is the same with them and
    /// without.
    pub(super) async fn hypha(
        &self,
        quest: String,
        name: Option<String>,
        asked_by: Option<AskedBy>,
    ) -> Reply {
        let procs = match self.processes.kernel() {
            Processes::Folder(procs) => Some(procs.as_path()),
            _ => None,
        };
        let client = (self.client, self.client_user);
        let asker = crate::take::told::Asker::of(client, procs, None).to_string();
        let cut =
            |said: &str| -> String { (forage::one_line(said).chars().take(NAMED_MOST)).collect() };
        let unbelieved = match &asked_by {
            Some(_) => self.no_links_end_because().await,
            None => None,
        };
        if let Some(why) = &unbelieved {
            let left = "names who asked, which this log leaves out";
            (self.documents).told(format!("mycelium: {asker} {left}: {why}"));
        }
        let named = asked_by
            .filter(|_| unbelieved.is_none())
            .map(|AskedBy { machine, by }| AskedBy {
                machine: cut(&machine),
                by: cut(&by),
            });
        // A cell's view is of no quest, and the store isn't read for
        // it.
        if let Some(view @ (View::Cell | View::Cells)) = name.as_deref().and_then(View::named) {
            let who = (asker.as_str(), named.as_ref());
            return self.cells_asked(who, view, &quest).await;
        }
        let holding = quest.clone();
        Arc::clone(&self.documents)
            .asked_for_one((asker, named), quest, name)
            .await
            .map(|hypha| Response::Hypha(Box::new(self.held_by(&holding, hypha))))
    }

    /// `hypha`, this node's answer for the quest `quest`, with the
    /// sessions this node knows work on that quest named in its open
    /// view, where it holds one ([`open::holders`]): never of a quest
    /// that keeps its documents home, since a session's own row says
    /// its quest's title, so naming who works on one would name it.
    fn held_by(&self, quest: &str, mut hypha: Hypha) -> Hypha {
        if let Some(Document::Open(view)) = &mut hypha.document
            && !view.home
        {
            let works_on = |session: &&Session| session.quest.as_deref() == Some(quest);
            let inner = self.lock();
            let sessions: Vec<&Session> = inner.state.each_session().filter(works_on).collect();
            (view.holders, view.more) = open::holders(&sessions, view.more);
        }
        hypha
    }

    /// Why who asks is no end of a link, whose word of who asked the
    /// log writes, in words its line can say, or nothing where it is
    /// one. A link's end is a process of this node's own account that
    /// is this node's own process, as the end of a link it dialled is;
    /// or, where no person works and sessions run as an account of
    /// their own, one that speaks for a link
    /// ([`link_end::no_links_end_because`]), as the end of a link
    /// another machine dialled does on a room. A session is neither,
    /// so what it says of who asked is never written. It errs towards
    /// no: where a person works a session runs as this node's account
    /// and may shed every mark of what it is, so the end SSH started
    /// there is believed no more than it, nor is any asker but this
    /// node's own process on a machine whose kernel proves no link's
    /// end, as a Mac. Only an
    /// asker on a room is judged, so an ask elsewhere waits on nothing
    /// for it.
    async fn no_links_end_because(&self) -> Option<String> {
        if self.client_user != Some(rustix::process::geteuid().as_raw()) {
            return Some("it is no process of this node's account".to_owned());
        }
        let own = std::process::id();
        if (self.client).is_some_and(|pid| u32::try_from(pid) == Ok(own)) {
            return None;
        }
        if !self.processes.is_unattended() {
            let why = "a person works here, where only this node's own process is believed";
            return Some(why.to_owned());
        }
        if !self.starts_apart {
            let why = "sessions here run as this node's account, so any could say it";
            return Some(why.to_owned());
        }
        let Ok((_, claims)) = self.judged().await else {
            return Some("it couldn't be judged".to_owned());
        };
        let (client, began) = (self.client, self.client_started);
        link_end::no_links_end_because(client, began, &claims, &self.processes)
    }

    /// The document `name` of the quest `quest`, as `asker` asked this
    /// node for it by a way other than its own socket: every term a
    /// document is sent on is held in [`Documents::asked`], behind
    /// this and [`Self::hypha`] alike.
    ///
    /// # Errors
    ///
    /// As [`Documents::asked`].
    pub(super) async fn document(
        &self,
        asker: String,
        quest: String,
        name: String,
    ) -> Result<Hypha, String> {
        let holding = quest.clone();
        Arc::clone(&self.documents)
            .asked(asker, quest, Some(name))
            .await
            .map(|hypha| self.held_by(&holding, hypha))
    }
}
