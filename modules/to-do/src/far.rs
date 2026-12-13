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
//! over, and so are those past the first [`MOST`] one presence says.
//! Both quests are that session's own word, so this holds one presence
//! to one quest at a time, the one Agents shows for it, and proves
//! nothing of a session that says another's quest as the one it has
//! loaded: only the folder's keys are safe from one.
//!
//! An item says how it will be known done, and ready, in one word each
//! (`done`, `readyBy`): `person`, `check`, or `signal:` and a signal's
//! name. They are laid as `doneWhen` and `readyWhen`. A signal is one
//! this machine gives, judged here as a file's item's is, and only one
//! of the three that are something Joel does at it: a boot, a switch
//! or a sign-in here, and only of an item that names this machine as
//! where he does it, by the name the node gives it: one that names
//! another machine, or none, waits on that machine's boot, not this
//! one's. That reads what an item means and fences nothing: a session
//! that knows this machine's name can say it. A file, a device and a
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
//! starts (main.rs's `tick`). Its session isn't told yet, nor of Joel's
//! word on it.

use std::collections::{BTreeMap, BTreeSet};

use daemon_serve::watch::Held;
use serde_json::{Map, Value, json};

use crate::todo::{self, Signal, ToDo, signal_of};

/// What an item says as a waiting file's item does, taken as it's said;
/// nothing else it says is read. `said` counts how often its session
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

/// The most letters an address has, as the agents daemon holds one
/// (modules/agents/src/address.rs): one longer, or of anything but ASCII letters and
/// digits, is a session's own word and never said to the journal.
const ADDRESS_MOST: usize = 12;

/// The most sessions the journal is told of in one run of the daemon,
/// so sessions elsewhere can't fill it by saying more each.
const TOLD_MOST: usize = 64;

/// The node's sessions as its watch last said them, and the to-dos
/// those on other machines say.
#[derive(Default)]
pub struct Said {
    sessions: Held,
    todos: Vec<ToDo>,
    /// This machine's name, as the node last said it of a session here:
    /// kept once heard, so a far to-do's signals don't come and go with
    /// the sessions of this machine.
    home: Option<String>,
    /// The sessions the journal was told say more than [`MOST`], by
    /// address, each once a run of the daemon; one whose address has no
    /// address's shape is told of as none, once for them all.
    told: BTreeSet<String>,
    /// What is to be told the journal of them, not yet taken.
    lines: Vec<String>,
}

impl Said {
    /// Takes an answer of the node's watch, and says whether the to-dos
    /// read otherwise by it. A session's presence is written every few
    /// seconds, and the node says the session again each time: one that
    /// only says sessions again is taken and weighed no further, and one
    /// that moves a session is judged for only where a to-do reads
    /// otherwise.
    pub fn heard(&mut self, answer: &Value) -> bool {
        if !self.sessions.took_moving(answer) {
            return false;
        }
        let sessions: Vec<&Value> = self.sessions.records().map(|(_, one)| one).collect();
        if let Some(name) = home_of(&sessions) {
            self.home = Some(name.to_owned());
        }
        let (todos, over) = todos(&sessions, self.home.as_deref());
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
        let changed = todos != self.todos;
        self.todos = todos;
        changed
    }

    /// What there is to tell the journal since this was last asked: a
    /// line for each session first saying more than are listed, said
    /// once a run of the daemon, of [`TOLD_MOST`] sessions at most.
    pub fn told(&mut self) -> Vec<String> {
        std::mem::take(&mut self.lines)
    }

    /// The to-dos as last heard.
    pub fn todos(&self) -> &[ToDo] {
        &self.todos
    }
}

/// Every to-do the sessions on other machines say, by key, each once:
/// where two say one key, as two sessions of one quest do, a session
/// that still runs is heard over one that ended, and otherwise the first
/// by its record's key, the order [`Said`] holds them in, so whose is
/// heard never moves with the order a node says its sessions in. With
/// them, the addresses of the sessions that said more than [`MOST`],
/// each as it may be said: nothing for one that has no address's shape.
/// `home` is this machine's name as the node says it.
fn todos(sessions: &[&Value], home: Option<&str>) -> (Vec<ToDo>, BTreeSet<String>) {
    let mut said: BTreeMap<String, (bool, ToDo)> = BTreeMap::new();
    let mut over = BTreeSet::new();
    let far = |session: &&&Value| session.get("here") == Some(&Value::Bool(false));
    for session in sessions.iter().filter(far) {
        let gone = ended(session);
        let (todos, more) = said_by(session, gone, home);
        if more {
            let address = Some(text_at(session, "/address")).filter(|one| shaped(one));
            over.insert(address.unwrap_or_default().to_owned());
        }
        for todo in todos {
            let stands = said.get(&todo.key).is_some_and(|(ended, _)| !ended || gone);
            if !stands {
                said.insert(todo.key.clone(), (gone, todo));
            }
        }
    }
    (said.into_values().map(|(_, todo)| todo).collect(), over)
}

/// The words at `at` in a session's record, or none.
fn text_at<'a>(session: &'a Value, at: &str) -> &'a str {
    session.pointer(at).and_then(Value::as_str).unwrap_or("")
}

/// This machine's name as the node says it: the machine of the first
/// session here that names one.
fn home_of<'a>(sessions: &[&'a Value]) -> Option<&'a str> {
    let here = |session: &&&Value| session.get("here") == Some(&Value::Bool(true));
    let named = |session: &&'a Value| {
        let name = session.get("machine")?.as_str()?;
        Some(name).filter(|name| !name.is_empty())
    };
    sessions.iter().filter(here).find_map(named)
}

/// Whether `address` has an address's shape: ASCII letters and digits,
/// [`ADDRESS_MOST`] at most.
fn shaped(address: &str) -> bool {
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
/// that session, and whether it says more. Its quest is the one its
/// presence says it has loaded, as the agents daemon reads it: its
/// questInfo's id where that is words, an empty one being no quest,
/// else the older `quest`.
fn said_by(session: &Value, gone: bool, home: Option<&str>) -> (Vec<ToDo>, bool) {
    let Some(items) = session.pointer("/presence/toDos").and_then(Value::as_array) else {
        return (Vec::new(), false);
    };
    let text = |at: &str| text_at(session, at);
    let mut owner = json!({"session": text("/presence/session"), "address": text("/address")});
    if !text("/machine").is_empty() {
        owner["machine"] = json!(text("/machine"));
    }
    if gone {
        owner["state"] = json!("ended");
    }
    let words = |at: &str| session.pointer(at).and_then(Value::as_str);
    let quest = words("/presence/questInfo/id")
        .or_else(|| words("/presence/quest"))
        .unwrap_or_default();
    let sayer = Sayer { owner, quest, home };
    let todos = (items.iter().take(MOST))
        .filter_map(|item| laid(item, &sayer))
        .collect();
    (todos, items.len() > MOST)
}

/// One item laid as a waiting file's is, owned by its sayer's session;
/// none where it names another quest than that session has loaded, or
/// neither an id nor a title. Its signals are laid only where it names
/// this machine as where Joel acts on it.
fn laid(item: &Value, sayer: &Sayer<'_>) -> Option<ToDo> {
    let said = item.as_object()?;
    let text = |name: &str| {
        said.get(name)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
    };
    let quest = text("quest").filter(|quest| *quest == sayer.quest)?;
    let owner = &sayer.owner;
    let at_home = text("machine")
        .zip(sayer.home)
        .is_some_and(|(named, home)| named.eq_ignore_ascii_case(home));
    let known = |word: &str| known(word, at_home);
    let mut whole: Map<String, Value> = AS_SAID
        .iter()
        .filter_map(|name| Some(((*name).to_owned(), said.get(*name)?.clone())))
        .collect();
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
