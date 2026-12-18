//! The to-dos a session on another machine says in its presence, each
//! laid as a waiting file's item is, so one raised on a cloud machine is
//! worded, ordered, counted and put off as one of this machine's is.
//!
//! A session's harness says what its quest has waiting on Joel in its
//! presence, as `toDos`, and the node hands each session's presence on
//! whole in its record (its `session` watch). Only a session on another
//! machine is read here: this machine's sessions write `mission/waiting`,
//! which the daemon reads itself, and a key that folder says is the
//! folder's ([`beside`]). A session says only what it raised for the
//! quest it has loaded, so an item that names another quest is passed
//! over, and so are those past the first [`MOST`] one presence says and
//! those past the first [`MOST_IN_ALL`] all of them say, each session's
//! first before any session's second and a key two say by the lower of
//! its places, so one session's words for its keys can't put another's
//! first to-dos out while no more sessions than that say any, and the
//! journal is told once that some are left out. An item's words
//! are held to the bounds its harness says them in ([`worded`]), since
//! they are its session's own, and one that says no title is passed
//! over, as For You lists none. What is bounded is what is laid: each
//! session's record is held cut to what is read of it here (read.rs),
//! its to-dos as the node says them, which is the node's to bound, a
//! mebibyte a presence. Both quests are that session's own word,
//! so this holds one presence to one quest at a time, the one Agents shows for it, and proves
//! nothing of a session that says another's quest as the one it has
//! loaded: only the folder's keys are safe from one.
//!
//! An item says how it will be known done, and ready, in one word each
//! (`done`, `readyBy`): `person`, `check`, or `signal:` and a signal's
//! name. They are laid as `doneWhen` and `readyWhen`. A signal is one
//! this machine gives, judged here as a file's item's is, and only one
//! of the three that are something Joel does at it: a boot, a switch
//! or a sign-in here, and only of an item that names this machine as
//! where he does it, by the name the node gives this machine in its
//! watch of the realm's machines ([`Said::named`]), or until it has,
//! the machine it says a session here is on: one that names another
//! machine, or none, waits on that machine's boot, not this one's, and
//! so does every one until this machine is named, and one that says no
//! time it was raised at, since a signal is one that came after it.
//! That reads what an item means and fences nothing: a session that
//! knows this machine's name can say it, and a time long past, which
//! every boot there was came after. A file, a device and a
//! switch to a commit are not among them: a path is its sayer's machine's, and judged here
//! each would tell a session elsewhere what this machine holds (a file
//! at a path, a device by part of its name, a commit in its core) and
//! have it stat, read and fetch at that session's word; an item
//! waiting on one says nothing this reads. A check is its session's to
//! run: its command never leaves its machine, and none is read here
//! whatever an item says, so nothing of a session elsewhere ever runs
//! on this machine.
//!
//! What is found of one is told the shell as any verdict is, and kept
//! in memory alone, apart from what is found of the folder's: it goes
//! in no file, so a done found of one never stands for a to-do of this
//! machine's that takes its key, and it is judged again as the daemon
//! starts (main.rs's `tick`). Its session isn't told what is found,
//! nor of his put-off; his done alone is handed to it (sends.rs).
//!
//! A to-do once laid stays listed while its session isn't heard saying
//! it: each is kept by key in a file of this machine's own, and only
//! the session that said one takes it back, by saying its to-dos
//! without it while it runs with that hypha loaded (kept.rs).

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use daemon_serve::watch::Held;
use serde_json::{Map, Value, json};
use terminal_kit::layout::{blanked, spaced};

use crate::acts::{Answered, Holds, Turned};
use crate::todo::{self, Signal, ToDo, signal_of};

mod holds;
mod kept;
pub mod read;

// How the journal names a to-do and its session, and how a book is
// read and written whole, for the book of risings too (rose.rs), so
// one reader counts the folder's lines with these.
pub(crate) use kept::{FILE_MOST, NAMELESS, session, text_of, to_do, written};

/// What an item says as a waiting file's item does, each laid as
/// [`worded`] holds it; nothing else it says is read. `said` counts how often its session
/// has said it anew, kept for the answer that session reads.
const AS_SAID: [&str; 12] = [
    "id",
    "title",
    "why",
    "minutes",
    "ready",
    "when",
    "at",
    "deadline",
    "steps",
    "raisedAt",
    "checkedAt",
    "said",
];

/// The most to-dos read of one session's presence, the most its harness
/// says there: those past them are passed over, so one presence lays
/// at most that many rows.
const MOST: usize = 16;

/// The most to-dos listed of all the sessions on other machines at
/// once, sixteen sessions' worth: where more are said, each session's
/// first is listed before any session's second, and of those said in
/// one place the first by key, so however many sessions a realm holds
/// they lay at most that many rows here.
const MOST_IN_ALL: usize = 256;

/// The most characters of a name or a line an item says, of why it
/// waits, and of a time; the most steps; and the most minutes, a week:
/// each as its harness holds what it says (the harness's
/// `lib/mesh/presence-to-dos.ts`), held again here since a presence is
/// its session's own word.
const NAME_MOST: usize = 200;
const WHY_MOST: usize = 400;
const TIME_MOST: usize = 64;
const STEPS_MOST: usize = 8;
const MINUTES_MOST: u64 = 7 * 24 * 60;

/// The most letters an address has, as the agents daemon holds one
/// (modules/agents/src/address.rs): one longer, or of anything but ASCII letters and
/// digits, is a session's own word and never said to the journal.
const ADDRESS_MOST: usize = 12;

/// The most sessions the journal is told of in one run of the daemon,
/// so sessions elsewhere can't fill it by saying more each.
const TOLD_MOST: usize = 64;

/// An answer of one of the two watches of the node's that are read
/// here: of its sessions, or of the realm's machines.
pub enum Heard {
    Sessions(Value),
    Machines(Value),
}

/// The node's sessions as its watch last said them, and the to-dos
/// those on other machines say.
#[derive(Default)]
pub struct Said {
    sessions: Held,
    /// The realm's machines as the node's watch last said them.
    machines: Held,
    todos: Vec<ToDo>,
    /// This machine's name, as the node last said it of the machine it
    /// says is here, or until it has, of a session here: kept once
    /// heard, so a far to-do's signals don't come and go with what the
    /// node says of its machines or with the sessions of this one.
    home: Option<String>,
    /// Whether the journal was told that more than [`MOST_IN_ALL`] are
    /// said in all, once a run of the daemon.
    told_all: bool,
    /// Whether the journal was told that an item was left out for a
    /// quest or an id that is no name, once a run of the daemon.
    told_odd: bool,
    /// The sessions the journal was told say more than [`MOST`], by
    /// address, each once a run of the daemon; one whose address has no
    /// address's shape is told of as none, once for them all.
    told: BTreeSet<String>,
    /// What is to be told the journal of them, not yet taken.
    lines: Vec<String>,
    /// Each to-do laid, kept while no session says it (kept.rs).
    kept: kept::Book,
    /// Whether the node has said its sessions whole yet: until it has,
    /// nothing is known of the session of any to-do kept.
    whole: bool,
    /// Which session has each hypha loaded, as the sessions last said
    /// it (holds.rs).
    holds: Holds,
    /// How often the to-dos were read again of the sessions held, for
    /// a case to count.
    #[cfg(test)]
    weighings: u64,
}

impl Said {
    /// What the sessions on other machines say, with those kept in the
    /// file at `path` from before listed until the node is heard.
    pub fn keeping(path: PathBuf) -> Self {
        let mut said = Self {
            kept: kept::Book::read(path),
            ..Self::default()
        };
        let _ = said.weighed(&BTreeSet::new());
        said
    }

    /// Takes an answer of either watch, and says whether the to-dos read
    /// otherwise by it: those said elsewhere, or the folder's, whose
    /// signals are judged by the realm's machines ([`Said::judges`]), so
    /// a machine that moved is a change though no far to-do reads
    /// otherwise.
    pub fn took(&mut self, heard: &Heard) -> bool {
        match heard {
            Heard::Sessions(answer) => self.heard(answer),
            Heard::Machines(answer) => {
                let before = self.machines.taken();
                self.named(answer) || self.machines.taken() != before
            }
        }
    }

    /// Takes an answer of the node's watch, and says whether the to-dos
    /// read otherwise by it. A session's presence is written every few
    /// seconds, and the node says the session again each time: the
    /// answer is cut to what is read of a session here (read.rs), so
    /// one that moves nothing read, as a session said again, turning or
    /// spending does, is weighed no further, and one that moves a
    /// session is judged for only where a to-do reads otherwise. A
    /// session said again is weighed all the same where a to-do kept
    /// waits on it to say its to-dos once more (kept.rs).
    pub fn heard(&mut self, answer: &Value) -> bool {
        let changed = answer.get("changed").and_then(Value::as_array);
        let keys = changed.into_iter().flatten();
        let keys = keys.filter_map(|one| one.get("key")?.as_str());
        let spoke: BTreeSet<String> = keys.map(str::to_owned).collect();
        self.whole |= answer.get("records").is_some_and(Value::is_array);
        let moved = !self.sessions.took(&read::of(answer)).is_empty();
        let read = (moved || self.kept.awaits(&spoke)) && self.weighed(&spoke);
        // Weighed first, so a to-do whose session ended by this answer
        // is among those whose hypha is asked after.
        let held = moved && self.held_anew();
        read || held
    }

    /// Takes which session has each hypha loaded now, and says whether
    /// that moved for the hypha of a to-do whose session has ended: a
    /// session that takes such a hypha up says no to-do of it, so no
    /// to-do reads otherwise by it, and his done on that to-do is owed
    /// it all the same (acts/passed.rs).
    fn held_anew(&mut self) -> bool {
        let holds = holds::of(self.sessions.records().map(|(_, session)| session));
        let ended = |todo: &&ToDo| todo.item["owner"]["state"] == "ended";
        let hyphae = self.todos.iter().filter(ended);
        let mut hyphae = hyphae.filter_map(|todo| Some(todo.key.split_once(':')?.0));
        let moved = hyphae.any(|hypha| holds.get(hypha) != self.holds.get(hypha));
        self.holds = holds;
        moved
    }

    /// Which session has each hypha loaded, as last heard.
    pub fn holds(&self) -> &Holds {
        &self.holds
    }

    /// The addresses of the sessions on other machines that `heard`, an
    /// answer of the sessions' watch already taken, says anew or again
    /// as a change: the node hears a session elsewhere only over the
    /// link to its machine, so that machine is reached, but for one it
    /// says is out of reach or has ended, which is the change that says
    /// so and reaches nobody. Records said
    /// whole are what the node holds, heard lately or not, and say
    /// nothing of it.
    pub fn spoke(&self, heard: &Heard) -> Vec<String> {
        let Heard::Sessions(answer) = heard else {
            return Vec::new();
        };
        let changed = answer.get("changed").and_then(Value::as_array);
        let keys = changed.into_iter().flatten();
        let keys = keys.filter_map(|one| one.get("key")?.as_str());
        let far = |session: &&Value| {
            session.get("here") == Some(&Value::Bool(false))
                && text_at(session, "/state") != "unreachable"
                && !ended(session)
        };
        let sessions = keys.filter_map(|key| self.sessions.get(key)).filter(far);
        let addresses = sessions.map(|session| text_at(session, "/address"));
        let addresses = addresses.filter(|address| shaped(address));
        addresses.map(str::to_owned).collect()
    }

    /// Takes an answer of the node's watch of the realm's machines, and
    /// says whether the to-dos read otherwise by it: this machine's name
    /// is the name of the one the node says is here, the first by key
    /// that has a name should it say two, and a to-do's signals are
    /// judged only of an item that names it. An answer that names none
    /// here leaves the name as it was.
    pub fn named(&mut self, answer: &Value) -> bool {
        let _ = self.machines.took(answer);
        let here = |one: &&Value| one.get("here") == Some(&Value::Bool(true));
        let name = |one: &Value| {
            let name = one.get("name")?.as_str()?;
            Some(name.to_owned()).filter(|name| !name.is_empty())
        };
        let named = (self.machines.records().map(|(_, one)| one))
            .filter(here)
            .find_map(name);
        if named.is_none() || named == self.home {
            return false;
        }
        self.home = named;
        self.weighed(&BTreeSet::new())
    }

    /// Reads the to-dos again of the sessions held, by this machine's
    /// name as held, telling the journal what there is to tell, and says
    /// whether they read otherwise. Until the node has named this
    /// machine its name is the machine of the first session here that
    /// names one, which is the node's word too. `spoke` is the keys of
    /// the sessions the answer weighed for says changed. Those kept
    /// that no session says are listed with those said (kept.rs).
    fn weighed(&mut self, spoke: &BTreeSet<String>) -> bool {
        #[cfg(test)]
        {
            self.weighings += 1;
        }
        let held: Vec<(&str, &Value)> = self.sessions.records().collect();
        let sessions: Vec<&Value> = held.iter().map(|(_, one)| *one).collect();
        if self.home.is_none() {
            self.home = home_of(&sessions).map(str::to_owned);
        }
        let Read {
            todos,
            over,
            more,
            odd,
            unlisted,
        } = todos(&sessions, self.home.as_deref());
        if more && !std::mem::replace(&mut self.told_all, true) {
            self.lines.push(format!(
                "sessions on other machines say more than {MOST_IN_ALL} to-dos in all, and \
                 only {MOST_IN_ALL} are listed, each session's first ones before any \
                 session's later ones"
            ));
        }
        if odd && !std::mem::replace(&mut self.told_odd, true) {
            self.lines.push(
                "a session on another machine says a to-do whose hypha or id is no name, \
                 which isn't listed, and no more of these are told of until the to-do \
                 daemon starts again"
                    .to_owned(),
            );
        }
        for address in over {
            if self.told.len() > TOLD_MOST || !self.told.insert(address.clone()) {
                continue;
            }
            self.lines.push(if self.told.len() > TOLD_MOST {
                format!(
                    "more than {TOLD_MOST} sessions on other machines have said more than \
                     {MOST} to-dos, and no more of them are told of until this starts again"
                )
            } else if address.is_empty() {
                format!(
                    "a session on another machine whose address isn't one says more than \
                     {MOST} to-dos, and those past its first {MOST} aren't listed"
                )
            } else {
                format!(
                    "the session {address} on another machine says more than {MOST} to-dos, \
                     and those past its first {MOST} aren't listed"
                )
            });
        }
        let heard = kept::Heard {
            sessions: &kept::Sessions::of(&held),
            spoke,
            whole: self.whole,
            unlisted: &unlisted,
        };
        let todos = self.kept.weighed(todos, &heard);
        let changed = todos != self.todos;
        self.todos = todos;
        changed
    }

    /// Lets go each to-do kept that no session says whose key the
    /// folder of this machine holds (`home`): the key is the folder's.
    pub fn ceded(&mut self, home: &[ToDo]) {
        let gone = self.kept.ceded(home);
        self.todos.retain(|todo| !gone.contains(&todo.key));
    }

    /// Keeps `dones`, each done of his that stands on one of these
    /// to-dos, beside its to-do, so it holds through the daemon starting
    /// again (kept.rs).
    pub fn answered(&mut self, dones: &[Answered]) {
        self.kept.answered(dones);
    }

    /// Each done of his kept from before the daemon started.
    pub fn dones(&self) -> Vec<Answered> {
        self.kept.dones()
    }

    /// Keeps `marks`, each of these to-dos whose session turned his
    /// done back, beside its to-do (kept/turned.rs).
    pub fn turned(&mut self, marks: &[Turned]) {
        self.kept.turned(marks);
    }

    /// Each such mark kept from before the daemon started.
    pub fn marks(&self) -> Vec<Turned> {
        self.kept.marks()
    }

    /// What there is to tell the journal since this was last asked: a
    /// line for each session first saying more than are listed, said
    /// once a run of the daemon, of [`TOLD_MOST`] sessions at most, and
    /// one each, once a run, where more than are listed are said in all
    /// and where an item is left out for a quest or an id that is no
    /// name; and what went wrong keeping them, or was let go for their
    /// number (kept.rs).
    pub fn told(&mut self) -> Vec<String> {
        let mut lines = std::mem::take(&mut self.lines);
        lines.append(&mut self.kept.lines);
        lines
    }

    /// What came and went of them since this was last asked, for the
    /// journal: a line as a to-do is first listed, is kept though its
    /// session says it no longer, is said again, and leaves (kept.rs).
    pub fn news(&mut self) -> Vec<String> {
        std::mem::take(&mut self.kept.news)
    }

    /// The to-dos as last heard.
    pub fn todos(&self) -> &[ToDo] {
        &self.todos
    }

    /// Whether a signal of a to-do of the folder's that names `machine`
    /// is this machine's to hear: not until the node has said the
    /// realm's machines, and then unless the name is one of theirs and
    /// not this machine's. A name that is no machine's, as a session may
    /// write "the laptop", stays this machine's to hear, as every name
    /// was before the node was asked.
    pub fn judges(&self, machine: &str) -> bool {
        let named = |one: &&Value| {
            let name = one.get("name").and_then(Value::as_str);
            name.is_some_and(|name| name.eq_ignore_ascii_case(machine))
        };
        let here = |one: &Value| one.get("here") == Some(&Value::Bool(true));
        let mut named = (self.machines.records().map(|(_, one)| one)).filter(named);
        let first = named.next();
        let heard = self.machines.records().next().is_some();
        heard && first.is_none_or(|first| here(first) || named.any(here))
    }
}

/// Every to-do the sessions on other machines say, by key, each once:
/// where two say one key, as two sessions of one quest do, a session
/// that still runs is heard over one that ended, and otherwise the first
/// by its record's key, the order [`Said`] holds them in, so whose is
/// heard never moves with the order a node says its sessions in. With
/// them, the addresses of the sessions that said more than [`MOST`],
/// each as it may be said: nothing for one that has no address's shape;
/// whether more than [`MOST_IN_ALL`] were said in all, where those kept
/// are each session's first before any session's second, a key being
/// its sayer's word, and one two say standing at the lower of the
/// places they say it in, whichever is heard; and whether an item was left out for a quest or an
/// id that is no name; and the keys of those said and left out for
/// that many, which a session still says. `home` is this machine's
/// name as the node says it.
fn todos(sessions: &[&Value], home: Option<&str>) -> Read {
    let mut said: BTreeMap<String, (bool, usize, ToDo)> = BTreeMap::new();
    let mut over = BTreeSet::new();
    let mut odd = false;
    let far = |session: &&&Value| session.get("here") == Some(&Value::Bool(false));
    for session in sessions.iter().filter(far) {
        let gone = ended(session);
        let (todos, more, unnamed) = said_by(session, gone, home);
        odd |= unnamed;
        if more {
            let address = Some(text_at(session, "/address")).filter(|one| shaped(one));
            over.insert(address.unwrap_or_default().to_owned());
        }
        for (place, todo) in todos.into_iter().enumerate() {
            let Some((ended, first, heard)) = said.get_mut(&todo.key) else {
                said.insert(todo.key.clone(), (gone, place, todo));
                continue;
            };
            *first = place.min(*first);
            if *ended && !gone {
                (*ended, *heard) = (gone, todo);
            }
        }
    }
    let more = said.len() > MOST_IN_ALL;
    let mut listed: Vec<(usize, ToDo)> = (said.into_values())
        .map(|(_, place, todo)| (place, todo))
        .collect();
    let mut unlisted = BTreeSet::new();
    if more {
        // By the place each was said in, then by key, as they stand;
        // and those kept told in the order of their keys again.
        listed.sort_by_key(|(place, _)| *place);
        let cut = listed.split_off(MOST_IN_ALL);
        unlisted = cut.into_iter().map(|(_, todo)| todo.key).collect();
        listed.sort_by(|(_, one), (_, other)| one.key.cmp(&other.key));
    }
    Read {
        todos: listed.into_iter().map(|(_, todo)| todo).collect(),
        over,
        more,
        odd,
        unlisted,
    }
}

/// What [`todos`] reads of the sessions on other machines.
struct Read {
    todos: Vec<ToDo>,
    over: BTreeSet<String>,
    more: bool,
    odd: bool,
    unlisted: BTreeSet<String>,
}

/// This machine's name as the node says it of its sessions: the machine
/// of the first session here that names one.
fn home_of<'a>(sessions: &[&'a Value]) -> Option<&'a str> {
    let here = |session: &&&Value| session.get("here") == Some(&Value::Bool(true));
    let named = |session: &&'a Value| {
        let name = session.get("machine")?.as_str()?;
        Some(name).filter(|name| !name.is_empty())
    };
    sessions.iter().filter(here).find_map(named)
}

/// The words at `at` in a session's record, or none.
fn text_at<'a>(session: &'a Value, at: &str) -> &'a str {
    session.pointer(at).and_then(Value::as_str).unwrap_or("")
}

/// Whether `address` has an address's shape: ASCII letters and digits,
/// [`ADDRESS_MOST`] at most.
pub(crate) fn shaped(address: &str) -> bool {
    (1..=ADDRESS_MOST).contains(&address.len())
        && address.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// Those of `far` that no to-do of this machine's folder is keyed as.
pub fn beside(far: &[ToDo], home: &[ToDo]) -> Vec<ToDo> {
    let held = |key: &str| home.iter().any(|todo| todo.key == key);
    far.iter()
        .filter(|todo| !held(&todo.key))
        .cloned()
        .collect()
}

/// Whether a session ended for good: its presence is stamped as it
/// ended, or the node says it ended and its presence doesn't say it
/// parked. A parked session reads as ended in the node's record too,
/// and it only sleeps: a message or a key wakes it.
fn ended(session: &Value) -> bool {
    let text = |at: &str| session.pointer(at).and_then(Value::as_str);
    text("/presence/ended").is_some()
        || (text("/state") == Some("ended") && text("/presence/state") != Some("parked"))
}

/// Who says an item: its session as the item's owner, the quest that
/// session has loaded, and this machine's name as the node says it.
struct Sayer<'a> {
    owner: Value,
    quest: &'a str,
    home: Option<&'a str>,
}

/// The first [`MOST`] to-dos one session's presence says, each owned by
/// that session, whether it says more, and whether one of them is left
/// out for a quest or an id that is no name. Its quest is the one its
/// presence says it has loaded, as the agents daemon reads it: its
/// questInfo's id where that is words, an empty one being no quest,
/// else the older `quest`.
fn said_by(session: &Value, gone: bool, home: Option<&str>) -> (Vec<ToDo>, bool, bool) {
    let Some(items) = session.pointer("/presence/toDos").and_then(Value::as_array) else {
        return (Vec::new(), false, false);
    };
    // Its session's own words too, so each is taken as an item's names
    // are, whole or as none: a cut id would be another session's, and an
    // address that has no address's shape is said as none.
    let text = |at: &str| Some(text_at(session, at)).filter(|one| names(one, NAME_MOST));
    let text = |at: &str| text(at).unwrap_or_default();
    let address = Some(text_at(session, "/address")).filter(|one| shaped(one));
    let mut owner = json!({"session": text("/presence/session"),
        "address": address.unwrap_or_default()});
    if !text("/machine").is_empty() {
        owner["machine"] = json!(text("/machine"));
    }
    if gone {
        owner["state"] = json!("ended");
    }
    let quest = loaded(session);
    let sayer = Sayer { owner, quest, home };
    let todos = (items.iter().take(MOST))
        .filter_map(|item| laid(item, &sayer))
        .collect();
    let odd = items.iter().take(MOST).any(unnamed);
    (todos, items.len() > MOST, odd)
}

/// The quest a session's presence says it has loaded, as the agents
/// daemon reads it: its questInfo's id where that is words, else the
/// older `quest`, and nothing where it says neither.
fn loaded(session: &Value) -> &str {
    let words = |at: &str| session.pointer(at).and_then(Value::as_str);
    words("/presence/questInfo/id")
        .or_else(|| words("/presence/quest"))
        .unwrap_or_default()
}

/// Whether an item says a quest or an id that is no name ([`names`]),
/// an id of a kind none is among them: such a one is left out, and the
/// journal is told once that one was.
fn unnamed(item: &Value) -> bool {
    let no_name = |said: &Value| match said {
        Value::String(text) => !names(text, NAME_MOST),
        Value::Null | Value::Number(_) => false,
        _ => true,
    };
    let quest = item.get("quest").and_then(Value::as_str);
    quest.is_some_and(|quest| !names(quest, NAME_MOST)) || item.get("id").is_some_and(no_name)
}

/// One item laid as a waiting file's is, owned by its sayer's session;
/// none where it names another quest than that session has loaded, or
/// says no title, or a quest or an id that is no name ([`names`]). What
/// it says is laid as [`worded`] holds it. Its signals are laid only
/// where it names this machine as where Joel acts on it and says when
/// it was raised: a signal is one that came after that, and with no
/// time said any boot or sign-in this machine ever had would count.
fn laid(item: &Value, sayer: &Sayer<'_>) -> Option<ToDo> {
    let said = item.as_object()?;
    let text = |name: &str| {
        said.get(name)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty() && names(text, NAME_MOST))
    };
    let quest = text("quest").filter(|quest| *quest == sayer.quest)?;
    // An id it says that can't be one names nothing: the item isn't
    // known by its title in that id's place.
    let id = said.get("id").filter(|id| !id.is_null());
    if id.is_some_and(|id| worded("id", id).is_none()) {
        return None;
    }
    let owner = &sayer.owner;
    let at_home = text("machine")
        .zip(sayer.home)
        .is_some_and(|(named, home)| named.eq_ignore_ascii_case(home));
    let mut whole: Map<String, Value> = AS_SAID
        .iter()
        .filter_map(|name| Some(((*name).to_owned(), worded(name, said.get(*name)?)?)))
        .collect();
    let words = |name: &str| whole.get(name).and_then(Value::as_str);
    if words("title").is_none_or(|title| spaced(title).is_empty()) {
        return None;
    }
    let dated = words("raisedAt").and_then(todo::seconds).is_some();
    let known = |word: &str| known(word, at_home && dated);
    whole.insert("v".to_owned(), json!(2));
    whole.insert("owner".to_owned(), owner.clone());
    if let Some(machine) = text("machine") {
        whole.insert("where".to_owned(), json!({"machine": machine}));
    }
    if let Some(done) = text("done").and_then(known) {
        whole.insert("doneWhen".to_owned(), done);
    }
    if let Some(ready) = text("readyBy").and_then(known) {
        whole.insert("readyWhen".to_owned(), ready);
    }
    todo::of(&Value::Object(whole), quest)
}

/// One of [`AS_SAID`]'s fields as it is laid, held to what its harness
/// says there, or nothing where it is of another kind or past its
/// bound: a line of words is cut to its most, a name or a time that is
/// none ([`names`]) and a count past its most say nothing, and only the
/// first [`STEPS_MOST`] steps that are words are kept.
fn worded(name: &str, said: &Value) -> Option<Value> {
    let within = |most: usize| {
        let fits = |text: &&str| names(text, most);
        said.as_str().filter(fits).map(|_| said.clone())
    };
    let line = |most: usize| said.as_str().map(|text| json!(lined(text, most)));
    match name {
        "id" if said.is_number() => Some(said.clone()),
        "id" => within(NAME_MOST),
        "title" | "when" => line(NAME_MOST),
        "why" => line(WHY_MOST),
        "at" | "deadline" | "raisedAt" | "checkedAt" => within(TIME_MOST),
        "minutes" => {
            (said.as_u64().filter(|minutes| *minutes <= MINUTES_MOST)).map(|_| said.clone())
        }
        "said" => said.as_u64().map(|_| said.clone()),
        "ready" => said.as_bool().map(Value::Bool),
        "steps" => said.as_array().map(|steps| {
            let words = steps.iter().filter_map(Value::as_str).take(STEPS_MOST);
            words.map(|step| json!(lined(step, NAME_MOST))).collect()
        }),
        _ => None,
    }
}

/// Whether `text` may name a thing: `most` characters at most, and none
/// among them that the terminal kit keeps from a terminal, a control
/// character, a line separator, a mark that turns a line's direction
/// or one that draws nothing (its `blanked`), since a name is taken
/// whole or not at all and one goes into a to-do's key. What the kit
/// lets by passes, a soft hyphen, a joiner and a variation selector,
/// so two keys can still be drawn alike by those.
fn names(text: &str, most: usize) -> bool {
    text.chars().nth(most).is_none() && matches!(blanked(text), Cow::Borrowed(_))
}

/// `text` as one line of `most` characters at most: cut between
/// characters, and then each character the terminal kit keeps from a
/// terminal a space, a line break among them. Cut first, so no more
/// than `most` are read however much is said, and what a cut leaves
/// of a flag's tags is judged as it stands.
fn lined(text: &str, most: usize) -> String {
    let cut: String = text.chars().take(most).collect();
    blanked(&cut).into_owned()
}

/// How an item's one word says it will be known, as a waiting file's
/// item says it: only Joel's word, a boot, a switch or a sign-in here,
/// or its own session's check, which [`todo::knowing`] reads as nothing
/// to judge. Any other word says nothing, a file, a device and a switch
/// to a commit among them, which would say what this machine holds; and
/// a signal says nothing unless the item is `at_home`, naming this
/// machine as where he acts.
fn known(said: &str, at_home: bool) -> Option<Value> {
    match said {
        "person" => Some(json!({"by": "person"})),
        "check" => Some(json!({"by": "session"})),
        _ => {
            let signal = said.strip_prefix("signal:").filter(|_| at_home)?;
            match signal_of(signal)? {
                Signal::Boot | Signal::Switch(None) | Signal::Signin(_) => {
                    Some(json!({"signal": signal}))
                }
                Signal::Switch(Some(_)) | Signal::Device(_) | Signal::File(_) => None,
            }
        }
    }
}

#[cfg(test)]
mod tests;
