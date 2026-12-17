//! The to-dos sessions on other machines have said, kept by key in a
//! file of this machine's own, so one stays listed while its session
//! isn't heard saying it (DM2UB0, 2026-12-17: "absence alone never ends
//! an ask").
//!
//! A session's harness says its to-dos only while that session runs
//! with their hypha loaded: one that ends, parks, loads another hypha
//! or sits on a machine out of reach says none, and the node's records
//! hold nothing of it once it is gone. Read from those alone, a to-do
//! left his list the moment its session went, with nothing said and
//! nothing done about it. So each one laid is written here as it was
//! last said, and one no session says now is laid from here, its owner
//! marked `ended` where its session's record reads so, `unheard` where
//! the node holds no record of that session or says it out of reach,
//! and not at all where that session is heard and in reach but in no
//! state to say it (parked, another hypha loaded, as many said as a
//! presence holds).
//!
//! Only the session that said a to-do takes it back: the one of its
//! owner's name and address. Where that session's presence names the
//! to-dos it still holds (`toDosHeld`, which a harness says once it
//! has read what it keeps, and says still as it parks and as it ends),
//! the to-do is judged by that alone: it leaves where it isn't named
//! and stays where it is, whether its session runs, is parked or has
//! ended, and no saying is counted. That is a state, so a session that
//! settles its to-do and ends in one writing takes it back though this
//! machine heard neither (DM2UB0 177c87e4).
//!
//! A session whose presence names none of that is from before, and is
//! judged by what it is heard to say: heard running and in reach with
//! that to-do's hypha loaded, saying fewer than a presence holds, it
//! says its to-dos without it. While it goes on running, one such saying is
//! not enough: a session says none in the moment it starts, before it
//! has read what it keeps, so the to-do leaves at the second running.
//! But a session that settles its to-do and then ends, parks or is
//! heard no more says nothing twice: one saying without the to-do,
//! followed by anything but that to-do said again, is its taking back
//! (DM2UB0 74f5e5e7), or the row of every session that closes behind
//! its last to-do would stand for good. The first saying heard under
//! a new start of its process (its presence's `began`) is that
//! moment's and counts for nothing, so a start followed by a park, an
//! end or silence takes nothing back (DM2UB0 cc52c84a). An answer that says the
//! records whole is what the node holds, heard lately or not, and is
//! no saying. One a session says that is left out for the many said in
//! all is said still: it is kept, unlisted, and nothing is made of its
//! absence.
//!
//! His done on one is kept beside it ([`Book::answered`]) and given
//! back to acts.rs as the daemon starts ([`Book::dones`]), so a row he
//! answered stays answered through every start, whether or not its
//! session is ever heard again: the to-do then stands in the file as
//! answered, and owed its session where it hasn't been handed over.
//!
//! What is kept is this machine's alone, in a file only its account
//! reads, outside the folders a session's sandbox is given. It is held
//! to what a session may say: each item read back is laid again by the
//! rules one newly said is laid by ([`relaid`]), so nothing in the file
//! names a check to run or a signal no session could have laid. A key
//! the folder of this machine holds is the folder's, and one kept that
//! no session says is let go once the folder says its key
//! ([`Book::ceded`]), so it never comes back as that to-do settles.
//!
//! No more than [`KEPT_MOST`] are kept that no session says: past that
//! the longest unsaid are let go, and the journal is told. That bound
//! is the one place absence ends one.
//!
//! The journal is told as one is first listed, as one is kept though
//! its session says it no longer, as one kept is said again, and as one
//! leaves and why, each by its id and its quest where those are plain
//! names and by its session's address where that has an address's
//! shape: never by a word of the item's.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Read as _, Write as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value, json};

use super::{MOST, MOST_IN_ALL, NAME_MOST, Sayer, ended, laid, loaded, names, shaped, text_at};
use crate::acts::{Answered, sayer};
use crate::todo::ToDo;

/// The most to-dos kept that no session says.
pub(super) const KEPT_MOST: usize = MOST_IN_ALL;

/// How many changes running a to-do's own session must say its to-dos
/// without it before it is taken back.
const SAID_WITHOUT: u8 = 2;

/// The most lines the journal is told of to-dos coming, kept and going
/// in one run of the daemon, so sessions elsewhere can't fill it by
/// saying new ones over and over.
const LINES_MOST: usize = 512;

/// The most to-dos a presence may name as held: one naming more can't
/// say, as the harness has it.
const HELD_MOST: usize = 64;

/// The most letters of an id or a quest the journal is told, and of
/// when a process began.
const PLAIN_MOST: usize = 64;

/// The most bytes of the words a done kept was given on, well past
/// what a to-do within far.rs's bounds says.
const SAID_MOST: usize = 16 << 10;

/// The most bytes read of the file, well past what the most kept hold.
const FILE_MOST: u64 = 8 << 20;

/// One to-do as it was last said, and since when no session says it.
struct Kept {
    /// The item as it was laid, its owner's state left out.
    item: Value,
    /// Which in the order of those gone unsaid it was, none while a
    /// session says it.
    unsaid: Option<u64>,
    /// How many changes running its own session has said its to-dos
    /// without it.
    without: u8,
    /// When the process of its own session began that it was last
    /// heard to say its to-dos under, with this one or without.
    began: Option<String>,
    /// His done on it, where he gave one that still stands.
    done: Option<Answered>,
}

/// Why a to-do kept leaves the list.
enum Left {
    /// Its own session said its to-dos without it twice running.
    Twice,
    /// Its own session said its to-dos without it and then ended.
    ThenEnded,
    /// Its own session said its to-dos without it and says them no
    /// more.
    ThenQuiet,
    /// Its own session names the to-dos it holds, and not this one.
    Settled,
}

/// What the sessions' watch holds as the to-dos are weighed.
pub(super) struct Heard<'a> {
    /// Each session's record, by its key.
    pub sessions: &'a [(&'a str, &'a Value)],
    /// The keys of the sessions the answer weighed for says changed.
    pub spoke: &'a BTreeSet<String>,
    /// Whether the node has said its sessions whole yet.
    pub whole: bool,
    /// The keys of the to-dos sessions say that are left out for how
    /// many are said in all.
    pub unlisted: &'a BTreeSet<String>,
}

/// Where a to-do no session says stands.
enum Stands<'a> {
    /// Its own session runs, in reach, with its hypha loaded, and says
    /// it no longer: the record of that session's key, and when its
    /// process began where a saying of its may be counted.
    Without(&'a str, Option<&'a str>),
    /// Its own session names the to-dos it holds, and not this one.
    Settled,
    /// Its own session has ended.
    Ended,
    /// Its own session is heard and in reach, but in no state to say
    /// whether it waits, and why.
    Silent(Quiet),
    /// The node holds no record of its own session, or says it out of
    /// reach.
    Unheard,
}

/// Why a session heard and in reach says nothing of a to-do of its own.
enum Quiet {
    /// It is parked.
    Parked,
    /// It has another hypha loaded than the to-do's.
    Elsewhere,
    /// It says as many to-dos as a presence holds, and may hold more.
    Full,
}

/// Every to-do kept, by key.
#[derive(Default)]
pub(super) struct Book {
    path: Option<PathBuf>,
    kept: BTreeMap<String, Kept>,
    /// How many have gone unsaid in all, which orders them.
    turn: u64,
    /// The file's text as last written, or read.
    written: Option<String>,
    /// Whether the journal was told the file couldn't be written, until
    /// it is written again.
    unwritten: bool,
    /// The sessions whose record is waited on to say its to-dos again.
    awaited: BTreeSet<String>,
    /// How many lines the journal was told this run.
    told: usize,
    /// What is to be told the journal, not yet taken: what came and
    /// went, and what went wrong.
    pub news: Vec<String>,
    pub lines: Vec<String>,
}

impl Book {
    /// The book kept at `path`, read back: nothing where there is no
    /// file yet, and nothing, said to the journal, where it can't be
    /// read or isn't one.
    pub fn read(path: PathBuf) -> Self {
        let mut book = Self::default();
        match text_of(&path) {
            Ok(None) => {}
            Ok(Some(text)) => match kept_in(&text) {
                Some((turn, kept)) => {
                    book.turn = turn;
                    book.kept = kept;
                    book.written = Some(text);
                }
                None => book.lines.push(format!(
                    "what was kept of the to-dos said on other machines isn't what the to-do \
                     daemon writes, so none is kept from before: {}",
                    path.display()
                )),
            },
            Err(error) => book.lines.push(format!(
                "what was kept of the to-dos said on other machines couldn't be read, so none \
                 is kept from before: {}: {error}",
                path.display()
            )),
        }
        let count = book.kept.len();
        if count > 0 {
            book.news.push(format!(
                "{count} to-do{} said on other machines {} kept from before the to-do daemon \
                 started",
                if count == 1 { "" } else { "s" },
                if count == 1 { "is" } else { "are" },
            ));
        }
        book.path = Some(path);
        book
    }

    /// Whether an answer that names the sessions `spoke` as changed is
    /// one a to-do's taking back waits on.
    pub fn awaits(&self, spoke: &BTreeSet<String>) -> bool {
        !self.awaited.is_disjoint(spoke)
    }

    /// The to-dos to list: those `said` now, each kept as it is said,
    /// and those kept that no session says, each as it was last said,
    /// by key. One whose own session says its to-dos without it twice
    /// running leaves.
    pub fn weighed(&mut self, said: Vec<ToDo>, heard: &Heard<'_>) -> Vec<ToDo> {
        let mut news = self.taken(&said, heard.sessions);
        let now: BTreeSet<String> = said.iter().map(|todo| todo.key.clone()).collect();
        let mut listed = said;
        let mut left = Vec::new();
        self.awaited.clear();
        for (key, kept) in &mut self.kept {
            if now.contains(key) {
                continue;
            }
            // One left out for how many are said is said still.
            if heard.unlisted.contains(key) {
                kept.without = 0;
                continue;
            }
            // Until the node has said its sessions, nothing is known of
            // any: each stands as kept, and nothing is made of it.
            if !heard.whole {
                listed.extend(relaid(&kept.item, Some("unheard")));
                continue;
            }
            let (stands, named) = stands(&kept.item, heard.sessions);
            if named {
                kept.without = 0;
            }
            let (state, why) = match stands {
                Stands::Settled => {
                    left.push((key.clone(), Left::Settled));
                    continue;
                }
                Stands::Without(session, began) => {
                    // The first heard under a start of its process is
                    // the one it makes before it has read what it keeps.
                    match began.filter(|_| heard.spoke.contains(session)) {
                        Some(began) if kept.began.as_deref() == Some(began) => {
                            kept.without = kept.without.saturating_add(1);
                        }
                        Some(began) => kept.began = Some(began.to_owned()),
                        None => {}
                    }
                    if kept.without >= SAID_WITHOUT {
                        left.push((key.clone(), Left::Twice));
                        continue;
                    }
                    self.awaited.insert(session.to_owned());
                    listed.extend(relaid(&kept.item, None));
                    continue;
                }
                // One saying without it, and then no more of its
                // to-dos: that saying was its taking back.
                Stands::Ended if kept.without > 0 => {
                    left.push((key.clone(), Left::ThenEnded));
                    continue;
                }
                Stands::Silent(_) | Stands::Unheard if kept.without > 0 => {
                    left.push((key.clone(), Left::ThenQuiet));
                    continue;
                }
                Stands::Ended => (Some("ended"), "has ended"),
                Stands::Silent(Quiet::Parked) => {
                    (None, "is parked, so nothing says whether it still waits")
                }
                Stands::Silent(Quiet::Elsewhere) => (
                    None,
                    "extends another hypha now, so nothing says whether it still waits",
                ),
                Stands::Silent(Quiet::Full) => (
                    None,
                    "says as many to-dos as one saying holds, 16, so nothing says whether it \
                     still waits",
                ),
                Stands::Unheard => (
                    Some("unheard"),
                    "isn't heard, so nothing says whether it still waits",
                ),
            };
            if kept.unsaid.is_none() {
                self.turn += 1;
                kept.unsaid = Some(self.turn);
                news.push(format!(
                    "{} is kept on the list: {}, which said it, {why}",
                    to_do(&kept.item),
                    session(&kept.item),
                ));
            }
            listed.extend(relaid(&kept.item, state));
        }
        news.extend(self.gone(left));
        let over = self.over();
        listed.retain(|todo| !over.contains(&todo.key));
        listed.sort_by(|one, other| one.key.cmp(&other.key));
        self.tell(news);
        self.write();
        listed
    }

    /// Takes out each to-do that `left`, and gives what the journal is
    /// told of each: which it was, whose, and why it went.
    fn gone(&mut self, left: Vec<(String, Left)>) -> Vec<String> {
        let mut news = Vec::new();
        for (key, why) in left {
            let Some(kept) = self.kept.remove(&key) else {
                continue;
            };
            let why = match why {
                Left::Twice => {
                    "runs with its hypha loaded and has twice said its to-dos without it"
                }
                Left::ThenEnded => "said its to-dos without it and has ended since",
                Left::ThenQuiet => "said its to-dos without it and isn't heard saying them since",
                Left::Settled => "says which to-dos it still holds, and this is not one of them",
            };
            news.push(format!(
                "{} left the list: {}, which said it, {why}",
                to_do(&kept.item),
                session(&kept.item),
            ));
        }
        news
    }

    /// Keeps each to-do `said` now as it is said, and gives what the
    /// journal is told of each first listed and each said again.
    fn taken(&mut self, said: &[ToDo], sessions: &[(&str, &Value)]) -> Vec<String> {
        let mut news = Vec::new();
        for todo in said {
            let mut item = todo.item.clone();
            let began = own(&item, sessions).and_then(|(_, session)| began(session));
            let began = began.map(str::to_owned);
            if let Some(owner) = item.get_mut("owner").and_then(Value::as_object_mut) {
                owner.remove("state");
            }
            if let Some(kept) = self.kept.get_mut(&todo.key) {
                if kept.unsaid.take().is_some() {
                    news.push(format!(
                        "{} is said again by {} on another machine",
                        to_do(&item),
                        session(&item)
                    ));
                }
                kept.without = 0;
                kept.began = began;
                kept.item = item;
            } else {
                news.push(format!(
                    "{}, said by {} on another machine, is listed",
                    to_do(&item),
                    session(&item)
                ));
                let kept = Kept {
                    item,
                    unsaid: None,
                    without: 0,
                    began,
                    done: None,
                };
                self.kept.insert(todo.key.clone(), kept);
            }
        }
        news
    }

    /// Lets go the longest unsaid of those no session says past
    /// [`KEPT_MOST`], telling the journal how many, and says their keys.
    fn over(&mut self) -> BTreeSet<String> {
        let mut unsaid: Vec<(u64, String)> = (self.kept.iter())
            .filter_map(|(key, kept)| Some((kept.unsaid?, key.clone())))
            .collect();
        let Some(over) = unsaid.len().checked_sub(KEPT_MOST).filter(|over| *over > 0) else {
            return BTreeSet::new();
        };
        unsaid.sort();
        let gone: BTreeSet<String> = unsaid.into_iter().take(over).map(|(_, key)| key).collect();
        for key in &gone {
            self.kept.remove(key);
        }
        self.lines.push(format!(
            "{over} to-do{} that no session on another machine says {} let go, the longest \
             unsaid first, since no more than {KEPT_MOST} such are kept",
            if over == 1 { "" } else { "s" },
            if over == 1 { "was" } else { "were" },
        ));
        gone
    }

    /// Lets go each one kept that no session says whose key the folder
    /// of this machine holds (`home`), and says their keys: the key is
    /// the folder's, and its to-do settling must not bring back one a
    /// session said before.
    pub fn ceded(&mut self, home: &[ToDo]) -> BTreeSet<String> {
        let held = |key: &String| home.iter().any(|todo| &todo.key == key);
        let gone: BTreeSet<String> = (self.kept.iter())
            .filter(|(key, kept)| kept.unsaid.is_some() && held(key))
            .map(|(key, _)| key.clone())
            .collect();
        let mut news = Vec::new();
        for key in &gone {
            if let Some(kept) = self.kept.remove(key) {
                news.push(format!(
                    "{} left the list of those said on other machines: its key is a to-do of \
                     this machine's folder now",
                    to_do(&kept.item)
                ));
            }
        }
        if !gone.is_empty() {
            self.tell(news);
            self.write();
        }
        gone
    }

    /// Keeps `dones`, each done of his that stands on a to-do a session
    /// elsewhere said, beside the to-do it is on: the one under its key
    /// that its session said. One kept before that is his word no more
    /// is kept no longer.
    pub fn answered(&mut self, dones: &[Answered]) {
        let mut moved = false;
        for (key, kept) in &mut self.kept {
            let of = sayer(&kept.item).of;
            let its = |done: &&Answered| &done.key == key && done.of == of;
            let done = dones.iter().find(its).cloned();
            moved |= done != kept.done;
            kept.done = done;
        }
        if moved {
            self.write();
        }
    }

    /// Each done of his kept beside a to-do, to be his word again as
    /// the daemon starts.
    pub fn dones(&self) -> Vec<Answered> {
        let dones = self.kept.values().filter_map(|kept| kept.done.clone());
        dones.collect()
    }

    /// Tells the journal `news`, up to [`LINES_MOST`] lines a run, and
    /// then once that no more are told.
    fn tell(&mut self, news: Vec<String>) {
        for line in news {
            if self.told < LINES_MOST {
                self.news.push(line);
            } else if self.told == LINES_MOST {
                self.lines.push(format!(
                    "more than {LINES_MOST} lines were told of to-dos said on other machines \
                     coming and going, and no more are until the to-do daemon starts again"
                ));
            }
            self.told = self.told.saturating_add(1);
        }
    }

    /// Writes the book where it reads otherwise than the file, telling
    /// the journal once while it can't be written: what is kept then
    /// stands in memory, and is written at the next change.
    fn write(&mut self) {
        let Some(path) = &self.path else {
            return;
        };
        let kept: Map<String, Value> = (self.kept.iter())
            .map(|(key, kept)| {
                let mut one = json!({"item": kept.item, "unsaid": kept.unsaid});
                if let Some(began) = &kept.began {
                    one["began"] = json!(began);
                }
                if let Some(done) = &kept.done {
                    one["done"] = json!({"of": done.of, "raised": done.raised,
                        "said": done.said, "at": done.at, "owed": done.owed,
                        "rests": done.rests});
                }
                (key.clone(), one)
            })
            .collect();
        let text = json!({"v": 1, "turn": self.turn, "kept": kept}).to_string();
        if self.written.as_ref() == Some(&text) {
            return;
        }
        match written(path, &text) {
            Ok(()) => {
                self.written = Some(text);
                self.unwritten = false;
            }
            Err(error) => {
                if !std::mem::replace(&mut self.unwritten, true) {
                    self.lines.push(format!(
                        "what is kept of the to-dos said on other machines couldn't be \
                         written, so it stands in memory alone until it can: {}: {error}",
                        path.display()
                    ));
                }
            }
        }
    }
}

/// The record of the session that said the to-do `item`, by its key:
/// the one on another machine of its owner's name and address.
fn own<'a>(item: &Value, sessions: &[(&'a str, &'a Value)]) -> Option<(&'a str, &'a Value)> {
    let owner = |name: &str| item["owner"][name].as_str().unwrap_or_default();
    let (name, address) = (owner("session"), owner("address"));
    if name.is_empty() {
        return None;
    }
    let its = |session: &Value| {
        let goes_by = Some(text_at(session, "/address")).filter(|one| shaped(one));
        session.get("here") == Some(&Value::Bool(false))
            && text_at(session, "/presence/session") == name
            && goes_by.unwrap_or_default() == address
    };
    sessions.iter().find(|(_, session)| its(session)).copied()
}

/// When the process of `session` began, as its presence says it: none
/// where it says none, or more than a time holds.
fn began(session: &Value) -> Option<&str> {
    Some(text_at(session, "/presence/began"))
        .filter(|began| !began.is_empty() && began.len() <= PLAIN_MOST)
}

/// Whether `session` names the to-do `item` among those it still
/// holds: none where its presence names none it holds, as one from a
/// harness before the naming, one that hasn't read what it keeps, or
/// one that holds more than it may name.
fn holds(session: &Value, item: &Value) -> Option<bool> {
    let held = session.pointer("/presence/toDosHeld")?.as_array()?;
    if held.len() > HELD_MOST {
        return None;
    }
    let key = format!("{}:{}", item["quest"].as_str()?, item["id"].as_str()?);
    Some(held.iter().any(|one| one.as_str() == Some(&key)))
}

/// Where the to-do `item`, which no session says now, stands by what
/// the node holds of the session that said it, and whether that
/// session names it as one it still holds.
fn stands<'a>(item: &Value, sessions: &[(&'a str, &'a Value)]) -> (Stands<'a>, bool) {
    let Some((key, session)) = own(item, sessions) else {
        return (Stands::Unheard, false);
    };
    let holds = holds(session, item);
    let named = holds == Some(true);
    if holds == Some(false) {
        return (Stands::Settled, named);
    }
    if ended(session) {
        return (Stands::Ended, named);
    }
    if text_at(session, "/state") == "unreachable" {
        return (Stands::Unheard, named);
    }
    if text_at(session, "/state") == "ended" || text_at(session, "/presence/state") == "parked" {
        return (Stands::Silent(Quiet::Parked), named);
    }
    if Some(loaded(session)) != item["quest"].as_str() {
        return (Stands::Silent(Quiet::Elsewhere), named);
    }
    let says = session.pointer("/presence/toDos").and_then(Value::as_array);
    if says.is_some_and(|says| says.len() >= MOST) {
        return (Stands::Silent(Quiet::Full), named);
    }
    // Named as held, it is kept by that state, and no saying counts.
    (
        Stands::Without(key, began(session).filter(|_| !named)),
        named,
    )
}

/// A kept item laid again as one newly said is, its owner in `state`:
/// what it says of how it will be known is put back into the one word
/// a session says it in, and it is laid as naming this machine where
/// it names any, as it did when it was laid first. None where it is no
/// item a session could have said.
fn relaid(item: &Value, state: Option<&str>) -> Option<ToDo> {
    let mut said = item.as_object()?.clone();
    let word = |when: &str| {
        let how = item.get(when)?;
        match how.get("by").and_then(Value::as_str) {
            Some("person") => Some("person".to_owned()),
            Some("session") => Some("check".to_owned()),
            _ => Some(format!("signal:{}", how.get("signal")?.as_str()?)),
        }
    };
    for (flat, when) in [("done", "doneWhen"), ("readyBy", "readyWhen")] {
        said.remove(flat);
        if let Some(word) = word(when) {
            said.insert(flat.to_owned(), json!(word));
        }
    }
    let machine = item.pointer("/where/machine").and_then(Value::as_str);
    said.remove("machine");
    if let Some(machine) = machine {
        said.insert("machine".to_owned(), json!(machine));
    }
    let quest = item.get("quest")?.as_str()?;
    let sayer = Sayer {
        owner: owner_of(item.get("owner"), state),
        quest,
        home: machine,
    };
    laid(&Value::Object(said), &sayer)
}

/// A kept item's owner as a session's is laid: its name and machine
/// where they are names, its address where it has an address's shape,
/// and `state`.
fn owner_of(owner: Option<&Value>, state: Option<&str>) -> Value {
    let word = |name: &str| {
        let said = owner.and_then(|owner| owner.get(name)?.as_str());
        said.filter(|one| names(one, NAME_MOST)).unwrap_or_default()
    };
    let address = Some(word("address")).filter(|one| shaped(one));
    let mut said = json!({"session": word("session"), "address": address.unwrap_or_default()});
    if !word("machine").is_empty() {
        said["machine"] = json!(word("machine"));
    }
    if let Some(state) = state {
        said["state"] = json!(state);
    }
    said
}

/// Whether `text` is a plain name the journal may be told: letters,
/// digits and the marks an id is made with, [`PLAIN_MOST`] at most.
fn plain(text: &str) -> bool {
    (1..=PLAIN_MOST).contains(&text.len())
        && (text.bytes()).all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
}

/// A to-do as the journal names it: by its id and its hypha's, each
/// only where it is a plain name.
fn to_do(item: &Value) -> String {
    let id = match &item["id"] {
        Value::String(id) if plain(id) => format!("the to-do {id}"),
        Value::Number(id) => format!("the to-do {id}"),
        _ => "a to-do whose id is no plain name".to_owned(),
    };
    let quest = item["quest"].as_str().filter(|quest| plain(quest));
    format!(
        "{id} of {}",
        quest.unwrap_or("a hypha whose id is no plain name")
    )
}

/// The session that said an item as the journal names it: by its
/// address, where that has an address's shape.
fn session(item: &Value) -> String {
    match item["owner"]["address"].as_str().filter(|one| shaped(one)) {
        Some(address) => format!("the session {address}"),
        None => "a session that goes by no address".to_owned(),
    }
}

/// The file's text, none where there is no file; an error where it
/// can't be read, is no file, or is past [`FILE_MOST`].
fn text_of(path: &Path) -> io::Result<Option<String>> {
    let file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut text = String::new();
    file.take(FILE_MOST + 1).read_to_string(&mut text)?;
    if text.len() as u64 > FILE_MOST {
        return Err(io::Error::other("it is larger than any the daemon writes"));
    }
    Ok(Some(text))
}

/// What a book's text keeps: how many have gone unsaid in all, and each
/// item that is one a session could have said, under the key it is
/// laid by, as it is laid again. None where the text is no book.
fn kept_in(text: &str) -> Option<(u64, BTreeMap<String, Kept>)> {
    let book: Value = serde_json::from_str(text).ok()?;
    if book.get("v") != Some(&json!(1)) {
        return None;
    }
    let turn = book.get("turn")?.as_u64()?;
    let mut kept = BTreeMap::new();
    for (key, one) in book.get("kept")?.as_object()? {
        let Some(todo) = one.get("item").and_then(|item| relaid(item, None)) else {
            continue;
        };
        if &todo.key != key || kept.len() >= MOST_IN_ALL + KEPT_MOST {
            continue;
        }
        let unsaid = one.get("unsaid").and_then(Value::as_u64);
        let began = one.get("began").and_then(Value::as_str);
        let began = began.filter(|began| began.len() <= PLAIN_MOST);
        let done = one
            .get("done")
            .and_then(|done| done_in(done, key, &todo.item));
        let one = Kept {
            item: todo.item,
            unsaid: unsaid.map(|unsaid| unsaid.min(turn)),
            without: 0,
            began: began.map(str::to_owned),
            done,
        };
        kept.insert(key.clone(), one);
    }
    Some((turn, kept))
}

/// His done as the book kept it beside the to-do `item` under `key`:
/// none where it isn't one, where it names another sayer than the
/// item's own, or where its words are longer than any a to-do says.
fn done_in(done: &Value, key: &str, item: &Value) -> Option<Answered> {
    let of = done.get("of")?.as_str()?;
    let said = done.get("said")?.as_str()?;
    if of != sayer(item).of || said.len() > SAID_MOST {
        return None;
    }
    let flag = |name: &str| done.get(name).and_then(Value::as_bool).unwrap_or(false);
    Some(Answered {
        key: key.to_owned(),
        of: of.to_owned(),
        raised: done.get("raised")?.as_u64()?,
        said: said.to_owned(),
        at: done.get("at")?.as_u64()?,
        owed: flag("owed"),
        rests: flag("rests"),
    })
}

/// Writes `text` to `path` for this account alone, through a file made
/// anew beside it and a rename, so no reader sees half and nothing left
/// under the name it writes by is written through.
fn written(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut writing = path.as_os_str().to_owned();
    writing.push(".writing");
    match fs::remove_file(&writing) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&writing)?;
    file.write_all(text.as_bytes())?;
    fs::rename(&writing, path)
}
