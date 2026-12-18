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
//! - only a document the quest's hypha names is ever opened, or a
//!   file of its attachments asked by the name their list gives
//!   ([`attached`]), so its scratch, its sessions and its memory are
//!   never sent, nor is anything reached through a link: the quest's folder,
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
//! Every term a document is sent on is judged here; the shapes of a
//! token are in [`shapes`], the README's mark in [`front`], how a name
//! is opened in [`folders`], who is answered in [`asks`], and a quest's
//! attachments, listed and read by name, in [`attached`]. Whether a
//! session's own words may leave this machine goes by its quest's
//! mark too, and the realm its README names, in [`leaves`], and
//! what that judge answered is kept by its day in [`judged`]. Which
//! quests say an ask's words is answered in [`chemosense`], on the
//! terms a read is, from a map that keeps each word a document says
//! as a small number ([`numbered`]), and how often one asker is
//! answered that is counted in [`paced`].

use std::collections::VecDeque;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use rustix::io::Errno;
use serde_json::Value;
use tokio::sync::Semaphore;

use super::hyphae::{Holding, Hyphae};
use crate::forage;
use crate::link::hyphae::tagged;
use crate::wire::{AskedBy, Document, Hypha, Kept, Open, Piece, View};

mod asks;
mod attached;
pub(super) mod cells;
mod chemosense;
pub(super) mod chosen;
mod folders;
mod front;
mod judged;
mod leaves;
mod marked;
mod numbered;
mod open;
mod paced;
mod pieces;
mod shapes;
mod words;

pub(crate) use super::hyphae::kept::stores_keeping;
pub(in crate::node) use attached::names_attached;
use folders::{file_in, folder_below, folder_in, root_at};
#[cfg(test)]
use front::lines_taken;
use front::marked_home;
pub(crate) use front::{OnDisk, kept_home, readme_says_home, text_says_home};
pub(in crate::node) use leaves::Road;
pub(crate) use leaves::says_it_is_of;
pub(crate) use marked::{Mark, mark_here};
use pieces::{At, MOST_WHOLE, Unsent};
pub(in crate::node) use shapes::shape_of;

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
const SLOW: &str = "the store of hyphae is slow to answer; ask again";

/// How long the log leaves a line unsaid once it has said it, so an
/// asker repeating one ask fills no log.
const TOLD_AGAIN: Duration = Duration::from_secs(60);

/// The most lines the log is remembered to have said.
const TOLD_MOST: usize = 64;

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
    /// Which words each document says, for a chemosense, and the one
    /// turn its asks are answered in.
    words: Mutex<chemosense::Map>,
    matching: Arc<Semaphore>,
    /// How often each asker was answered one.
    paces: Mutex<paced::Paces>,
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
            words: Mutex::default(),
            matching: Arc::new(Semaphore::new(1)),
            paces: Mutex::default(),
            said: Mutex::default(),
            named: Mutex::default(),
        }
    }

    /// Those of the quests in `store` ([`Self::of`]), kept by a node
    /// of `realm`: every reading of that store from here on keeps
    /// home what names another realm ([`front::kept_in`]).
    pub(super) fn in_realm(store: Option<PathBuf>, hyphae: &Arc<Hyphae>, realm: &str) -> Arc<Self> {
        if let Some(store) = &store {
            front::kept_in(store, realm);
        }
        Arc::new(Self::of(store, Arc::clone(hyphae)))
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
        self.asked_for_one((asker, None), quest, name, None).await
    }

    /// [`Self::asked`], where the asker is the end of a link that says
    /// `named` asked, whom the log names beside it
    /// ([`Self::told_named`]); an ask told to ask again is said of
    /// the end alone. With `at`, the piece of the document that begins
    /// there is asked for ([`pieces::sent`]), in a turn of its own as
    /// any read is.
    ///
    /// # Errors
    ///
    /// As [`Self::asked`].
    async fn asked_for_one(
        self: Arc<Self>,
        (asker, named): (String, Option<AskedBy>),
        quest: String,
        name: Option<String>,
        at: Option<At>,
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
            reader.answered((&by, named.as_ref()), &quest, name.as_deref(), at.as_ref())
        };
        let reading = tokio::task::spawn_blocking(read);
        let Ok(read) = tokio::time::timeout(self.patience, reading).await else {
            self.told(format!(
                "mycelium: {asker} asked for {what} the store of hyphae was slow to give, and \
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
        self.answered((asker, None), quest, Some(name), None)
    }

    /// [`Self::got`] for the piece of the document that begins `begins`
    /// bytes in, asked with `hash`.
    ///
    /// # Errors
    ///
    /// As [`Self::got`], and when no piece is sent ([`Unsent`]).
    #[cfg(test)]
    pub(super) fn got_piece(
        &self,
        (quest, name): (&str, &str),
        begins: u64,
        hash: Option<&str>,
    ) -> Result<Hypha, String> {
        let hash = hash.map(str::to_owned);
        let at = At { begins, hash };
        self.answered(("tern", None), quest, Some(name), Some(&at))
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
        self.answered((asker, None), quest, None, None)
    }

    /// [`Self::got`] where a document is named, else [`Self::record`],
    /// the log naming beside `asker` whom a link's end says asked;
    /// with `at`, the piece of the document that begins there, which
    /// the log says with where it began.
    fn answered(
        &self,
        (asker, named): (&str, Option<&AskedBy>),
        quest: &str,
        name: Option<&str>,
        at: Option<&At>,
    ) -> Result<Hypha, String> {
        let answered = self.read(quest, name, at);
        // The log names a quest answered by the id its record says,
        // whichever word it was asked for by.
        let held = answered.as_ref().ok().and_then(Sent::id);
        let (word, quest) = (quest, held.as_deref().unwrap_or(quest));
        let most = if at.is_some() { MOST_WHOLE } else { MOST_SENT };
        let (what, alone, name) = (asked_for(name), name.is_none(), name.unwrap_or_default());
        // What an asker names is said only once the node is known to
        // hold it: a quest as its index holds it, a document as its
        // hypha names it. A shape is the node's own word for what
        // it found, never what it found.
        let which = match &answered {
            Err(Missing::Quest) => "a hypha this node doesn't hold",
            // The store may fold case, so the id is as the asker spelt
            // it and no word of the store's.
            Err(Missing::Index) if alone => "the record of a hypha its index doesn't hold",
            Err(Missing::Index) => "a document of a hypha its index doesn't hold",
            Err(Missing::Many(found, _)) => {
                &format!("a hypha by a tag that {found} of the ids held here end in")
            }
            Err(Missing::Document) => &format!("a document {quest} doesn't name"),
            Err(Missing::Text | Missing::Attached) => {
                &format!("{quest}'s {name}, which isn't text")
            }
            Err(Missing::Store(error)) => {
                &format!("{what} while the store of hyphae can't be read: {error}")
            }
            Ok(Sent::Record(_)) => &format!("{quest}'s record, which was sent"),
            Ok(Sent::Open(_, open)) if open.home => {
                &format!("{quest}'s open view, sent less its documents, which it keeps home")
            }
            Ok(Sent::Open(_, _)) => &format!("{quest}'s open view, which was sent"),
            Ok(Sent::Whole(_, _)) => &format!("{quest}'s {name}, which was sent"),
            Ok(Sent::Home(_)) => &format!("a document of {quest}, which keeps its documents home"),
            Err(Missing::Piece(why)) => &format!(
                "{quest}'s {name}, of which no piece was sent: {}",
                why.logged()
            ),
            Ok(Sent::Piece(_, piece)) => &format!(
                "{quest}'s {name}, of which the piece from byte {} was sent",
                piece.begins
            ),
            Ok(Sent::Long(_)) => &format!("{quest}'s {name}, kept since it is past {most} bytes"),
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
            .map_err(|missing| match &missing {
                Missing::Piece(why) => format!("{}: {}", why.of(word, name), missing.said()),
                Missing::Many(_, named) => named.clone(),
                _ => missing.said().to_owned(),
            })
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
    /// a get of the kind looks at it. With `at`, the piece of the
    /// document that begins there. A quest named by its tag is read
    /// as the one the index holds whose id ends in it
    /// ([`Hyphae::named`]), from the folder of that id.
    fn read(&self, quest: &str, name: Option<&str>, at: Option<&At>) -> Result<Sent, Missing> {
        let store = self.store.as_deref().ok_or(Missing::Quest)?;
        if !forage::is_quest_id(quest) {
            return Err(Missing::Quest);
        }
        self.hyphae.ready(Instant::now());
        let record = match self.hyphae.named(quest) {
            Holding::Held(record) => Some(record.value()),
            Holding::Many(found, named) => return Err(Missing::Many(found, named)),
            Holding::Unheld | Holding::LeftOut => None,
        };
        let held = record.as_ref();
        let held = held.and_then(|record| tagged::id_answered(quest, record));
        let quest = held.unwrap_or(quest).to_owned();
        match (name, at) {
            (Some(name), Some(at)) => pieces::sent(store, record, &quest, name, at),
            _ => sent(store, record, &quest, name),
        }
    }
}

/// What an ask names: a document, or with none named its quest's
/// record, in the log's words.
fn asked_for(name: Option<&str>) -> &'static str {
    match name.map(View::named) {
        Some(Some(View::Open)) => "a hypha's open view",
        Some(Some(View::Cell)) => "the view of a cell",
        Some(Some(View::Cells)) => "the view of a machine's cells",
        Some(None) => "a document",
        None => "a hypha's record",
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
    /// One piece of the document, as asked for; beside no record
    /// where it is not the first.
    Piece(Value, Piece),
    /// The document is past [`MOST_SENT`], or past [`MOST_WHOLE`]
    /// where a piece of it was asked for.
    Long(Value),
    /// The document holds something shaped like a token, and which
    /// shape, in the node's own words.
    Token(Value, &'static str),
}

impl Sent {
    /// The id its quest's record says, where it is beside one.
    fn id(&self) -> Option<String> {
        let (Self::Record(record)
        | Self::Open(record, _)
        | Self::Whole(record, _)
        | Self::Home(record)
        | Self::Piece(record, _)
        | Self::Long(record)
        | Self::Token(record, _)) = self;
        record.get("id")?.as_str().map(str::to_owned)
    }

    /// It as the wire says it.
    fn answer(self) -> Hypha {
        let (record, document) = match self {
            Self::Record(record) => (record, None),
            Self::Open(record, open) => (record, Some(Document::Open(open))),
            Self::Whole(record, text) => (record, Some(Document::Said(text))),
            Self::Home(record) => (record, Some(Document::Kept(Kept::Home))),
            Self::Piece(record, piece) => (record, Some(Document::Piece(piece))),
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
        let home = marked_home(store, readme)?;
        return Ok(open::view(&folder, home, record));
    }
    if marked_home(store, readme)? {
        return Ok(Sent::Home(record));
    }
    Ok(match text_asked(&folder, &record, name, MOST_SENT)? {
        Text::Said(text) => Sent::Whole(record, text),
        Text::Long => Sent::Long(record),
        Text::Token(shape) => Sent::Token(record, shape),
    })
}

/// That `record`, a quest's hypha, names the document `name`: only a
/// document it names is ever opened.
fn named_in(record: &Value, name: &str) -> Result<(), Missing> {
    let is_it = |document: &Value| document["name"].as_str() == Some(name);
    let listed = record["documents"].as_array();
    if listed.is_some_and(|documents| documents.iter().any(is_it)) {
        Ok(())
    } else {
        Err(Missing::Document)
    }
}

/// What a document a quest's hypha names holds, read within the terms
/// every document is sent on.
enum Text {
    /// Its text, whole.
    Said(String),
    /// It is past the most that was read of it.
    Long,
    /// It holds something shaped like a token, and which shape.
    Token(&'static str),
}

/// What an ask for `name` of the quest in `folder` is read as, to
/// `most` bytes at the most: the list of the quest's attachments where
/// it is that list's name, a file of them where it names one as their
/// list does, and else a document, which the quest's hypha `record`
/// must name. An attachment is read on a document's terms; one that
/// isn't text says so of itself.
fn text_asked(folder: &fs::File, record: &Value, name: &str, most: u64) -> Result<Text, Missing> {
    if name == attached::LISTED {
        return attached::listed(folder, most);
    }
    if !attached::names_one(name) {
        named_in(record, name)?;
        return text_within(folder, name, most);
    }
    text_within(folder, name, most).map_err(|missing| match missing {
        Missing::Text => Missing::Attached,
        other => other,
    })
}

/// What the document `name`, which its quest's hypha names, holds in
/// the quest's `folder`: opened from the folder holding it and never
/// through a link, read to [`MOST_SENT`] at most, and kept where its
/// name or its text holds something shaped like a token.
fn text_of(folder: &fs::File, name: &str) -> Result<Text, Missing> {
    text_within(folder, name, MOST_SENT)
}

/// [`text_of`], read to `most` bytes at the most: every term but the
/// length is judged of the text whole, however long it may be. Each
/// folder the name passes through is opened from the one holding it,
/// and a name any part of which says a secret is kept unopened.
fn text_within(folder: &fs::File, name: &str, most: u64) -> Result<Text, Missing> {
    let (within, file) = name
        .rsplit_once('/')
        .map_or((None, name), |(within, file)| (Some(within), file));
    if name.split('/').any(crate::carry::secrets::names_a_secret) {
        return Ok(Text::Token("its name says it holds a secret"));
    }
    let within = match within {
        Some(within) => &folder_below(folder, within)?.ok_or(Missing::Document)?,
        None => folder,
    };
    let document = file_in(within, file)?.ok_or(Missing::Document)?;
    let mut bytes = Vec::new();
    document.take(most + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).is_ok_and(|read| read > most) {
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
    /// The one quest meant: it was asked for by a tag more than one
    /// quest's id ends in: how many, and what its asker is told,
    /// which names them.
    Many(usize, String),
    /// The document: the quest's hypha names none by that name, or it
    /// went since the hypha was read.
    Document,
    /// Its text: it isn't text.
    Text,
    /// An attachment's text: it isn't text, and none that isn't is
    /// sent.
    Attached,
    /// The store: it is there and can't be read now.
    Store(Errno),
    /// The piece asked for: the document is there and no piece of it
    /// is sent, and why.
    Piece(Unsent),
}

impl Missing {
    /// What the asker is told.
    const fn said(&self) -> &'static str {
        match self {
            Self::Quest => "this node holds no such hypha",
            Self::Index => "this node's store holds that hypha and its index doesn't; ask again",
            // Said in the words that name them ([`Hyphae::named`]).
            Self::Many(..) => "more than one hypha's id ends in that tag",
            Self::Document => "the hypha's record names no such document",
            Self::Text => "the document isn't text",
            Self::Attached => {
                "the attachment isn't text, and no ask sends one that isn't: tell your \
                 orchestrator, as a finding"
            }
            Self::Store(_) => "the store of hyphae can't be read now; ask again",
            // Said after why, which names the document ([`Unsent::of`]).
            Self::Piece(_) => crate::wire::FROM_ITS_START,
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
