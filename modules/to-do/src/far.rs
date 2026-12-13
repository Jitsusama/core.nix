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
//!
//! An item says how it will be known done, and ready, in one word each
//! (`done`, `readyBy`): `person`, `check`, or `signal:` and a signal's
//! name. They are laid as `doneWhen` and `readyWhen`. A signal is one
//! this machine gives, judged here as a file's item's is, and only one
//! of the three that are something Joel does at it: a boot, a switch
//! or a sign-in here, and only of an item that names this machine as
//! where he does it, by the name the node gives it: one that names
//! another machine, or none, waits on that machine's boot, not this
//! one's. A file, a device and a switch to a commit are
//! not among them: a path is its sayer's machine's, and judged here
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
/// says there: those past them are passed over, so a presence can't
/// have this machine weigh a list without end at each tick.
const MOST: usize = 16;

/// The node's sessions as its watch last said them, and the to-dos
/// those on other machines say.
#[derive(Default)]
pub struct Said {
    sessions: Held,
    todos: Vec<ToDo>,
    /// The addresses of the sessions saying more than [`MOST`].
    over: BTreeSet<String>,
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
        let (todos, over) = todos(&sessions);
        for address in over.difference(&self.over) {
            self.lines.push(format!(
                "the session {address} on another machine says more than {MOST} to-dos, and \
                 those past its first {MOST} aren't listed"
            ));
        }
        self.over = over;
        let changed = todos != self.todos;
        self.todos = todos;
        changed
    }

    /// What there is to tell the journal since this was last asked: a
    /// line for each session newly saying more than are listed, said
    /// once while it does.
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
/// them, the addresses of the sessions that said more than [`MOST`].
fn todos(sessions: &[&Value]) -> (Vec<ToDo>, BTreeSet<String>) {
    let here = |session: &&&Value| session.get("here") == Some(&Value::Bool(true));
    // This machine's name as the node says it, of any session here.
    let home = (sessions.iter().filter(here))
        .find_map(|session| session.get("machine")?.as_str())
        .filter(|name| !name.is_empty());
    let mut said: BTreeMap<String, (bool, ToDo)> = BTreeMap::new();
    let mut over = BTreeSet::new();
    let far = |session: &&&Value| session.get("here") == Some(&Value::Bool(false));
    for session in sessions.iter().filter(far) {
        let gone = ended(session);
        let (todos, more) = said_by(session, gone, home);
        if more {
            over.insert(text_at(session, "/address").to_owned());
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
/// questInfo's id, else the older `quest`.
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
    let loaded = text("/presence/questInfo/id");
    let quest = if loaded.is_empty() {
        text("/presence/quest")
    } else {
        loaded
    };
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
mod tests {
    use super::*;
    use crate::todo::{Knowing, Sandbox};

    /// A session on another machine whose presence says `items`.
    fn far(address: &str, items: &Value) -> Value {
        json!({
            "key": format!("session:s-{address}"), "address": address, "here": false,
            "machine": "harbour", "state": "running",
            "presence": {"session": format!("s-{address}"), "quest": "QEST-1-REEF",
                "toDos": items},
        })
    }

    /// A session on this machine, which the node names laptop.
    fn home() -> Value {
        json!({"key": "session:s-HOME01", "address": "HOME01", "here": true,
            "machine": "laptop", "state": "running", "presence": {"session": "s-HOME01"}})
    }

    /// The to-dos `sessions` say, heard beside a session of this machine's.
    fn listed(sessions: &[Value]) -> Vec<ToDo> {
        let home = home();
        let mut heard: Vec<&Value> = sessions.iter().collect();
        heard.push(&home);
        todos(&heard).0
    }

    fn sign_in() -> Value {
        json!({
            "quest": "QEST-1-REEF", "id": "sign-in", "title": "Sign in", "why": "Only you can",
            "minutes": 2, "ready": false, "when": "tonight", "at": "2026-12-14T01:00:00Z",
            "deadline": "2026-12-15T01:00:00Z", "steps": ["Open it", "Sign in"],
            "raisedAt": "2026-12-13T18:00:00Z", "checkedAt": "2026-12-13T18:05:00Z",
            "machine": "laptop", "said": 3, "done": "signal:signin:google",
            "readyBy": "signal:boot",
        })
    }

    #[test]
    fn a_far_sessions_to_do_is_laid_as_a_waiting_files_item() {
        let sessions = [far("SKIFF1", &json!([sign_in()]))];
        let todos = listed(&sessions);
        assert_eq!(todos.len(), 1, "the one it says: {todos:?}");
        let todo = &todos[0];
        assert_eq!(
            (
                todo.key.as_str(),
                todo.file.as_str(),
                todo.raised,
                todo.ready
            ),
            (
                "QEST-1-REEF:sign-in",
                "QEST-1-REEF",
                Some(1_797_184_800),
                false
            ),
            "keyed, filed and dated as a file's item of its quest is"
        );
        let mut laid = sign_in();
        for flat in ["machine", "done", "readyBy"] {
            laid.as_object_mut().unwrap().remove(flat);
        }
        laid["v"] = json!(2);
        laid["owner"] = json!({"session": "s-SKIFF1", "address": "SKIFF1", "machine": "harbour"});
        laid["where"] = json!({"machine": "laptop"});
        laid["doneWhen"] = json!({"signal": "signin:google"});
        laid["readyWhen"] = json!({"signal": "boot"});
        assert_eq!(
            todo.item, laid,
            "each field under the name a file's item says it by, its owner the session heard"
        );
        assert_eq!(
            (&todo.done_when, &todo.ready_when, todo.judged()),
            (
                &Some(Knowing::Signal(Signal::Signin("google".to_owned()))),
                &Some(Knowing::Signal(Signal::Boot)),
                true
            ),
            "and its signals are this machine's to hear"
        );
        let mut nowhere = far("SKIFF1", &json!([sign_in()]));
        nowhere.as_object_mut().unwrap().remove("machine");
        assert_eq!(
            listed(&[nowhere])[0].item["owner"],
            json!({"session": "s-SKIFF1", "address": "SKIFF1"}),
            "and one whose record names no machine says none for its owner"
        );
    }

    #[test]
    fn a_check_is_its_sessions_and_no_command_is_ever_read() {
        let mut item = sign_in();
        item["done"] = json!("check");
        item["readyBy"] = json!("person");
        item["doneWhen"] = json!({"check": "rm -rf ~"});
        item["owner"] = json!({"sandbox": "none", "address": "JOEL"});
        let sessions = [far("SKIFF1", &json!([item]))];
        let todo = &listed(&sessions)[0];
        assert_eq!(
            (&todo.item["doneWhen"], &todo.item["readyWhen"]),
            (&json!({"by": "session"}), &json!({"by": "person"})),
            "a check is said as its session's, with no command, whatever else the item says"
        );
        assert_eq!(
            (
                &todo.item["owner"],
                todo.sandbox,
                &todo.done_when,
                todo.judged()
            ),
            (
                &json!({"session": "s-SKIFF1", "address": "SKIFF1", "machine": "harbour"}),
                Sandbox::Unsaid,
                &None,
                false
            ),
            "and an owner the item names for itself isn't taken, so nothing of it runs here"
        );
    }

    #[test]
    fn a_word_that_says_nothing_known_is_left_out() {
        let mut item = sign_in();
        item["done"] = json!("signal:thunder");
        item["readyBy"] = json!("whenever");
        item["doneWhen"] = json!({"check": "rm -rf ~"});
        item["readyWhen"] = json!({"signal": "boot"});
        let sessions = [far("SKIFF1", &json!([item]))];
        let todo = &listed(&sessions)[0];
        assert_eq!(
            (
                todo.item.get("doneWhen"),
                todo.item.get("readyWhen"),
                todo.judged()
            ),
            (None, None, false),
            "neither is said as anything, least of all as what the item lays there itself"
        );
    }

    #[test]
    fn a_signal_that_would_say_what_this_machine_holds_is_left_out() {
        let laid_as = |word: &str| {
            let mut item = sign_in();
            (item["done"], item["readyBy"]) = (json!(word), json!(word));
            let sessions = [far("SKIFF1", &json!([item]))];
            let todo = &listed(&sessions)[0];
            (
                todo.item.get("doneWhen").cloned(),
                todo.item.get("readyWhen").cloned(),
                todo.judged(),
            )
        };
        for word in [
            "signal:file:/etc/passwd",
            "signal:device:Yubi",
            "signal:switch:0d99773",
        ] {
            assert_eq!(
                laid_as(word),
                (None, None, false),
                "{word} is watched for, read or fetched by nothing here"
            );
        }
        for signal in ["boot", "switch", "signin:google"] {
            let known = Some(json!({"signal": signal}));
            assert_eq!(
                laid_as(&format!("signal:{signal}")),
                (known.clone(), known, true),
                "{signal} is something Joel does at this machine, and is judged here"
            );
        }
    }

    #[test]
    fn a_signal_is_laid_only_of_an_item_that_names_this_machine() {
        let judged = |machine: Option<&str>, heard: fn(&[Value]) -> Vec<ToDo>| {
            let mut item = sign_in();
            match machine {
                Some(name) => item["machine"] = json!(name),
                None => drop(item.as_object_mut().unwrap().remove("machine")),
            }
            let sessions = [far("SKIFF1", &json!([item]))];
            let todo = &heard(&sessions)[0];
            (todo.item.get("doneWhen").is_some(), todo.judged())
        };
        let alone = |sessions: &[Value]| todos(&sessions.iter().collect::<Vec<_>>()).0;
        assert_eq!(
            [Some("laptop"), Some("LapTop")].map(|name| judged(name, listed)),
            [(true, true); 2],
            "one naming this machine, in any case, waits on what this machine gives"
        );
        assert_eq!(
            [Some("harbour"), Some("lap"), None].map(|name| judged(name, listed)),
            [(false, false); 3],
            "one naming its own machine, another or none waits on no boot or sign-in here"
        );
        assert_eq!(
            judged(Some("laptop"), alone),
            (false, false),
            "nor does any while the node names no session of this machine's"
        );
    }

    #[test]
    fn an_item_of_another_quest_than_its_session_has_loaded_is_passed_over() {
        let mut other = sign_in();
        other["quest"] = json!("QEST-2-SHOAL");
        let mut session = far("SKIFF1", &json!([other, sign_in()]));
        let keys = |session: &Value| -> Vec<String> {
            let said = listed(std::slice::from_ref(session));
            said.into_iter().map(|todo| todo.key).collect()
        };
        assert_eq!(
            keys(&session),
            ["QEST-1-REEF:sign-in"],
            "only the one of the quest its presence says it has loaded"
        );
        session["presence"]["questInfo"] = json!({"id": "QEST-2-SHOAL"});
        assert_eq!(
            keys(&session),
            ["QEST-2-SHOAL:sign-in"],
            "which is its questInfo's where it says one"
        );
        for said in ["questInfo", "quest"] {
            session["presence"].as_object_mut().unwrap().remove(said);
        }
        assert_eq!(
            keys(&session),
            Vec::<String>::new(),
            "and one that says no quest has none taken"
        );
    }

    #[test]
    fn only_the_first_sixteen_one_presence_says_are_listed_and_the_journal_told_once() {
        let items = |count: usize| -> Value {
            let numbered = |at: usize| {
                let mut item = sign_in();
                item["id"] = json!(format!("item-{at:02}"));
                item
            };
            (0..count).map(numbered).collect()
        };
        let session = far("SKIFF1", &items(17));
        let mut said = Said::default();
        assert!(said.heard(&whole(&session)), "its to-dos are judged");
        let keys: Vec<&str> = said.todos().iter().map(|todo| todo.key.as_str()).collect();
        assert_eq!(
            (keys.len(), keys.first(), keys.last()),
            (
                16,
                Some(&"QEST-1-REEF:item-00"),
                Some(&"QEST-1-REEF:item-15")
            ),
            "the first sixteen as it says them, and not the seventeenth"
        );
        let line = "the session SKIFF1 on another machine says more than 16 to-dos, and those \
                    past its first 16 aren't listed";
        assert_eq!(said.told(), [line], "the journal is told of it");
        let mut again = session["presence"].clone();
        again["toDos"][16]["title"] = json!("Moved");
        let _ = said.heard(&change(&session, &json!({"presence": again})));
        assert_eq!(said.told(), Vec::<String>::new(), "once while it says more");
        let fewer = json!({"session": "s-SKIFF1", "quest": "QEST-1-REEF", "toDos": items(16)});
        let _ = said.heard(&change(&session, &json!({"presence": fewer})));
        assert_eq!(
            said.told(),
            Vec::<String>::new(),
            "nothing of one that says sixteen"
        );
        let _ = said.heard(&whole(&session));
        assert_eq!(said.told(), [line], "and again once it says more anew");
    }

    #[test]
    fn only_a_session_on_another_machine_is_read() {
        let mut here = far("SKIFF1", &json!([sign_in()]));
        here["here"] = json!(true);
        let mut unsaid = far("SKIFF2", &json!([sign_in()]));
        unsaid.as_object_mut().unwrap().remove("here");
        let sessions = [here, unsaid];
        assert_eq!(
            listed(&sessions),
            Vec::new(),
            "this machine's are its folder's to say"
        );
    }

    #[test]
    fn what_cant_be_a_to_do_is_left_out() {
        let mut questless = sign_in();
        questless.as_object_mut().unwrap().remove("quest");
        let mut nameless = sign_in();
        for name in ["id", "title"] {
            nameless.as_object_mut().unwrap().remove(name);
        }
        let sessions = [
            far("SKIFF1", &json!([questless, nameless, "words", 7])),
            far("SKIFF2", &json!({"not": "a list"})),
        ];
        assert_eq!(listed(&sessions), Vec::new(), "none of them is one");
    }

    #[test]
    fn a_key_said_twice_is_heard_from_the_session_that_still_runs() {
        let owner = |sessions: &[Value]| {
            let todos = listed(sessions);
            assert_eq!(todos.len(), 1, "one key is one to-do: {todos:?}");
            todos[0].item["owner"].clone()
        };
        let live = |address: &str| far(address, &json!([sign_in()]));
        let ended = |address: &str| {
            let mut session = live(address);
            session["state"] = json!("ended");
            session
        };
        assert_eq!(
            owner(&[ended("SKIFF1"), live("SKIFF2")])["address"],
            "SKIFF2",
            "the one that runs, though it's heard second"
        );
        assert_eq!(
            owner(&[live("SKIFF1"), ended("SKIFF2")])["address"],
            "SKIFF1",
            "and though it's heard first"
        );
        assert_eq!(
            owner(&[live("SKIFF1"), live("SKIFF2")])["address"],
            "SKIFF1",
            "of two that run, the first"
        );
        assert_eq!(
            owner(&[ended("SKIFF1"), ended("SKIFF2")])["address"],
            "SKIFF1",
            "and of two that ended, the first"
        );
        assert_eq!(
            owner(&[ended("SKIFF1")]),
            json!({"session": "s-SKIFF1", "address": "SKIFF1", "machine": "harbour",
                "state": "ended"}),
            "and one whose session ended says so, as a file's item does"
        );
        let mut stamped = live("SKIFF1");
        stamped["presence"]["ended"] = json!("2026-12-13T19:00:00Z");
        assert_eq!(
            owner(&[stamped])["state"],
            "ended",
            "as does one whose own presence is stamped ended"
        );
        // The node says a parked session ended too; its presence says it parked.
        let mut parked = ended("SKIFF1");
        parked["presence"]["state"] = json!("parked");
        assert_eq!(
            owner(&[parked.clone()]).get("state"),
            None,
            "one that parked only sleeps, and isn't said to have ended"
        );
        parked["presence"]["ended"] = json!("2026-12-13T19:00:00Z");
        assert_eq!(
            owner(&[parked])["state"],
            "ended",
            "until its presence is stamped ended"
        );
    }

    /// What a node's watch says of `session`: whole, or as a change of
    /// the fields of `more` alone.
    fn whole(session: &Value) -> Value {
        json!({"id": 2, "records": [session]})
    }

    fn change(session: &Value, more: &Value) -> Value {
        let mut changed = more.clone();
        changed["key"] = session["key"].clone();
        json!({"id": 2, "changed": [changed]})
    }

    #[test]
    fn a_session_said_again_wakes_no_judging_and_one_whose_to_do_moved_does() {
        let mut session = far("SKIFF1", &json!([sign_in()]));
        session["presence"]["at"] = json!("2026-12-13T19:00:00Z");
        session["at"] = session["presence"]["at"].clone();
        let mut said = Said::default();
        assert!(said.heard(&whole(&session)), "a to-do newly said is judged");
        assert_eq!(said.todos().len(), 1, "and held: {:?}", said.todos());
        let mut again = session["presence"].clone();
        again["at"] = json!("2026-12-13T19:00:04Z");
        let more = json!({"heard": 2, "at": again["at"], "presence": again});
        assert!(
            !said.heard(&change(&session, &more)),
            "a presence written again, saying what it said, wakes no judging"
        );
        let mut working = again.clone();
        working["workingOn"] = json!("something else");
        assert!(
            !said.heard(&change(&session, &json!({"presence": working}))),
            "nor does a session that moved with its to-dos as they were"
        );
        let mut retitled = again;
        retitled["toDos"][0]["title"] = json!("Sign in again");
        assert!(
            said.heard(&change(&session, &json!({"presence": retitled}))),
            "a to-do that reads otherwise is judged"
        );
        assert_eq!(
            said.todos()[0].item["title"],
            "Sign in again",
            "as it reads now"
        );
        let gone = json!({"id": 2, "gone": [session["key"]]});
        assert!(said.heard(&gone), "and so is one whose session went");
        assert_eq!(said.todos(), Vec::new(), "which takes its to-dos with it");
    }

    #[test]
    fn a_key_this_machines_folder_says_is_the_folders() {
        let sessions = [far("SKIFF1", &json!([sign_in()]))];
        let far = listed(&sessions);
        let home = todo::in_file(
            r#"{"quest": "QEST-1-REEF", "items": [{"id": "sign-in", "title": "Here"}]}"#,
        );
        assert_eq!(beside(&far, &home), Vec::new(), "said once, by the folder");
        assert_eq!(
            beside(&far, &[]),
            far,
            "and beside a folder that doesn't say it, it stands"
        );
    }
}
