//! The to-dos a session on another machine says in its presence, each
//! laid as a waiting file's item is, so one raised on a cloud machine is
//! worded, ordered, counted and put off as one of this machine's is.
//!
//! A session's harness says what its quest has waiting on Joel in its
//! presence, as `toDos`, and the node hands each session's presence on
//! whole in its record (its `session` watch). Only a session on another
//! machine is read here: this machine's sessions write `mission/waiting`,
//! which the daemon reads itself, and a key that folder says is the
//! folder's ([`beside`]).
//!
//! An item says how it will be known done, and ready, in one word each
//! (`done`, `readyBy`): `person`, `check`, or `signal:` and a signal's
//! name. They are laid as `doneWhen` and `readyWhen`. A signal is one
//! this machine gives, judged here as a file's item's is: a boot, a
//! switch or a sign-in here, a device or a file here. A check is its
//! session's to run: its command never leaves its machine, and none is
//! read here whatever an item says, so nothing of a session elsewhere
//! ever runs on this machine.
//!
//! What is found of one is kept and told the shell as any verdict is.
//! Its session isn't told yet, nor of Joel's word on it.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::todo::{self, ToDo, signal_of};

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

/// Every to-do the sessions on other machines say, by key, each once:
/// where two say one key, as two sessions of one quest do, a session
/// that still runs is heard over one that ended, and otherwise the first
/// as the node lists them.
pub fn todos<'a>(sessions: impl Iterator<Item = &'a Value>) -> Vec<ToDo> {
    let mut said: BTreeMap<String, (bool, ToDo)> = BTreeMap::new();
    for session in sessions.filter(|session| session.get("here") == Some(&Value::Bool(false))) {
        let gone = ended(session);
        for todo in said_by(session, gone) {
            let stands = said.get(&todo.key).is_some_and(|(ended, _)| !ended || gone);
            if !stands {
                said.insert(todo.key.clone(), (gone, todo));
            }
        }
    }
    said.into_values().map(|(_, todo)| todo).collect()
}

/// Those of `far` that no to-do of this machine's folder is keyed as.
pub fn beside(far: &[ToDo], home: &[ToDo]) -> Vec<ToDo> {
    let held = |key: &str| home.iter().any(|todo| todo.key == key);
    far.iter()
        .filter(|todo| !held(&todo.key))
        .cloned()
        .collect()
}

/// Whether a session ended, as the node says of its record or its own
/// presence does, stamped as it ended for good.
fn ended(session: &Value) -> bool {
    session.get("state").and_then(Value::as_str) == Some("ended")
        || session
            .pointer("/presence/ended")
            .is_some_and(Value::is_string)
}

/// The to-dos one session's presence says, each owned by that session.
fn said_by(session: &Value, gone: bool) -> Vec<ToDo> {
    let Some(items) = session.pointer("/presence/toDos").and_then(Value::as_array) else {
        return Vec::new();
    };
    let text = |at: &str| session.pointer(at).and_then(Value::as_str).unwrap_or("");
    let mut owner = json!({"session": text("/presence/session"), "address": text("/address")});
    if gone {
        owner["state"] = json!("ended");
    }
    items.iter().filter_map(|item| laid(item, &owner)).collect()
}

/// One item laid as a waiting file's is, owned by `owner`; none where it
/// names no quest, or neither an id nor a title.
fn laid(item: &Value, owner: &Value) -> Option<ToDo> {
    let said = item.as_object()?;
    let text = |name: &str| {
        said.get(name)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
    };
    let quest = text("quest")?;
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
/// item says it: only Joel's word, a signal this daemon knows the name
/// of, or its own session's check, which [`todo::knowing`] reads as
/// nothing to judge. Any other word says nothing.
fn known(said: &str) -> Option<Value> {
    match said {
        "person" => Some(json!({"by": "person"})),
        "check" => Some(json!({"by": "session"})),
        _ => {
            let signal = said.strip_prefix("signal:")?;
            signal_of(signal).map(|_| json!({"signal": signal}))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::todo::{Knowing, Sandbox, Signal};

    /// A session on another machine whose presence says `items`.
    fn far(address: &str, items: &Value) -> Value {
        json!({
            "key": format!("session:s-{address}"), "address": address, "here": false,
            "machine": "harbour", "state": "running",
            "presence": {"session": format!("s-{address}"), "toDos": items},
        })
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
        let todos = todos(sessions.iter());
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
        laid["owner"] = json!({"session": "s-SKIFF1", "address": "SKIFF1"});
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
    }

    #[test]
    fn a_check_is_its_sessions_and_no_command_is_ever_read() {
        let mut item = sign_in();
        item["done"] = json!("check");
        item["readyBy"] = json!("person");
        item["doneWhen"] = json!({"check": "rm -rf ~"});
        item["owner"] = json!({"sandbox": "none", "address": "JOEL"});
        let sessions = [far("SKIFF1", &json!([item]))];
        let todo = &todos(sessions.iter())[0];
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
                &json!({"session": "s-SKIFF1", "address": "SKIFF1"}),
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
        let todo = &todos(sessions.iter())[0];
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
    fn only_a_session_on_another_machine_is_read() {
        let mut here = far("SKIFF1", &json!([sign_in()]));
        here["here"] = json!(true);
        let mut unsaid = far("SKIFF2", &json!([sign_in()]));
        unsaid.as_object_mut().unwrap().remove("here");
        let sessions = [here, unsaid];
        assert_eq!(
            todos(sessions.iter()),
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
        assert_eq!(todos(sessions.iter()), Vec::new(), "none of them is one");
    }

    #[test]
    fn a_key_said_twice_is_heard_from_the_session_that_still_runs() {
        let owner = |sessions: &[Value]| {
            let todos = todos(sessions.iter());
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
            owner(&[ended("SKIFF1")]),
            json!({"session": "s-SKIFF1", "address": "SKIFF1", "state": "ended"}),
            "and one whose session ended says so, as a file's item does"
        );
        let mut stamped = live("SKIFF1");
        stamped["presence"]["ended"] = json!("2026-12-13T19:00:00Z");
        assert_eq!(
            owner(&[stamped])["state"],
            "ended",
            "as does one whose own presence is stamped ended"
        );
    }

    #[test]
    fn a_key_this_machines_folder_says_is_the_folders() {
        let sessions = [far("SKIFF1", &json!([sign_in()]))];
        let far = todos(sessions.iter());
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
