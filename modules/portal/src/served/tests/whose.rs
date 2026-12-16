//! Whose a show at the window's own socket is: one that isn't the
//! person's own press is refused before anything else of it is
//! read, the window told nothing and the journal told who asked
//! and why, while what is open stays the same asker's to read.
//!
//! Who asked is read here by an asker standing in, handed to the
//! socket as the window hands it the reading every show is read
//! by. A session runs these cases as often as a builder does, and
//! this process then carries what a session's command carries, so
//! the real reading would refuse or take each case by who ran it.
//! The reading's own cases are its crate's (../who-asked), and the
//! window's use of it is held by a portal that runs, asked by
//! processes of each kind (tests/door.rs).

use std::os::unix::net::UnixStream;
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

use who_asked::{Asker, Caller, Refused, other_end};

use super::super::pace::Pace;
use super::super::show::refused;
use super::*;
use crate::door::Came;
use crate::journal::tests::{gone, listening, next};

/// The name of a session's that an asker standing in carries.
const MARK: &str = "PI_BASH_CALL";

/// The process that started an asker standing in, where that one
/// carries the name and the asker none.
const STARTER: u32 = 900;

/// What reads who asked on a connection.
pub(super) type Whose = fn(&UnixStream) -> Asker;

/// The asker at the other end of `caller`, refused as `why` says
/// of its process where it says. It names a process only where
/// the kernel does, which a Mac's doesn't, as the real reading
/// names one.
fn asker(caller: &UnixStream, why: Option<fn(u32) -> Refused>) -> Asker {
    let process = other_end(caller);
    let refused = why.map(|why| why(process.unwrap_or_default()));
    let caller = process.map(|process| Caller {
        process,
        program: None,
    });
    Asker { caller, refused }
}

/// His own press: nothing refuses it.
pub(super) fn his(caller: &UnixStream) -> Asker {
    asker(caller, None)
}

/// A session's command, which carries a name itself.
pub(super) fn a_session_s(caller: &UnixStream) -> Asker {
    let carries = |asked| Refused::ASessionS {
        asked,
        mark: MARK,
        carrier: asked,
    };
    asker(caller, Some(carries))
}

/// What a session's command started with its names taken off.
pub(super) fn started_by_a_session_s(caller: &UnixStream) -> Asker {
    let started = |asked| Refused::ASessionS {
        asked,
        mark: MARK,
        carrier: STARTER,
    };
    asker(caller, Some(started))
}

/// One that ended, or whose environment can't be read.
pub(super) fn unread(caller: &UnixStream) -> Asker {
    asker(caller, Some(Refused::Unread))
}

/// One the kernel names no process for.
pub(super) fn unnamed(_: &UnixStream) -> Asker {
    Asker {
        caller: None,
        refused: Some(Refused::Unnamed),
    }
}

/// A window standing in, served under `state` with who asked read
/// by `whose` and what it says of itself said to `journal`: it
/// shows whatever it is told to, and gives each address it was.
pub(super) fn window(state: &State, whose: Whose, journal: Journal) -> (Served, Receiver<String>) {
    let (heard, asks) = mpsc::channel();
    let tell = move |asked: Asked| {
        let _ = heard.send(asked.address);
        let _ = asked.answer.send(Ok(Came::Shown));
    };
    let served = Served::journalled(Some(&state.0), None, journal);
    let served = served.taking_by(shows(tell), whose, door::PATIENCE);
    (served, asks)
}

/// A show of the gate, as any asker asks it.
pub(super) fn show() -> Value {
    json!({"id": 3, "ask": "show", "address": "GATE01"})
}

#[test]
fn a_show_that_isn_t_the_person_s_own_press_is_refused_and_the_window_told_nothing() {
    let each: [(&str, Whose, &str); 4] = [
        (
            "wa",
            a_session_s,
            "PI_BASH_CALL is set where this was asked from",
        ),
        (
            "wb",
            started_by_a_session_s,
            "PI_BASH_CALL is set for process 900, which started the one that asked",
        ),
        ("wc", unread, "ended or can't be read"),
        ("wd", unnamed, "the kernel names no process"),
    ];
    for (name, whose, why) in each {
        let state = State::of(name);
        let (_served, asks) = window(&state, whose, Journal::default());
        let mut caller = caller(&state);
        let said = caller.ask(&show());
        assert_eq!(said["shown"], Value::Null, "{name} was shown: {said}");
        let code = &said["error"]["code"];
        assert_eq!(*code, "not-the-persons", "how {name} was refused: {said}");
        let words = said["error"]["message"].as_str().unwrap_or_default();
        assert!(words.contains(why), "why {name} was refused: {said}");
        let letters = words.chars().count();
        assert!(letters < 240, "{name} was told {letters} letters: {said}");
        let told = asks.try_iter().count();
        assert_eq!(told, 0, "the window was told of {name}'s show");
        // What is open stays the account's to read, whoever asks.
        let record = listed(&mut caller);
        assert_eq!(record["key"], key(), "{name} read no record: {record}");
    }
}

#[test]
fn his_own_press_is_shown_and_the_window_told_the_cell() {
    let state = State::of("wh");
    let (_served, asks) = window(&state, his, Journal::default());
    let said = caller(&state).ask(&show());
    assert_eq!(said["shown"]["state"], "shown", "his own press: {said}");
    let told: Vec<_> = asks.try_iter().collect();
    assert_eq!(told, ["GATE01"], "what the window was told");
}

#[test]
fn who_asked_a_show_is_judged_before_anything_it_asked_for_is_read() {
    let state = State::of("we");
    let (_served, asks) = window(&state, a_session_s, Journal::default());
    let mut caller = caller(&state);
    // Each names no one address, which a session's command is not
    // to learn: its own refusal comes first, as the page orders.
    let each = [
        json!({"id": 1, "ask": "show"}),
        json!({"id": 1, "ask": "show", "address": "../GATE01"}),
        json!({"id": 1, "ask": "show", "address": 7}),
    ];
    for ask in each {
        let said = caller.ask(&ask);
        let code = &said["error"]["code"];
        assert_eq!(*code, "not-the-persons", "{ask} was answered {said}");
    }
    let told = asks.try_iter().count();
    assert_eq!(told, 0, "the window was told of a session's show");
}

#[test]
fn a_show_refused_for_who_asked_it_is_journalled_with_who_asked_and_why() {
    // Who asked is the process the kernel names: this one, where an
    // asker standing in names any and the kernel is asked.
    let own = cfg!(target_os = "linux").then(std::process::id);
    let started = "process 900, which started it, carries PI_BASH_CALL";
    let each: [(&str, Whose, Option<u32>, &str); 4] = [
        ("ja", a_session_s, own, "it carries PI_BASH_CALL"),
        ("jb", started_by_a_session_s, own, started),
        ("jc", unread, own, "it ended or can't be read"),
        (
            "jd",
            unnamed,
            None,
            "the kernel names no process that asked",
        ),
    ];
    for (name, whose, asked_by, why) in each {
        let by = match asked_by {
            Some(process) => format!("({process}) to show"),
            None => "by a process the door didn't name to show".to_owned(),
        };
        let (heard, journal, folder) = listening(name);
        let again = Journal::login(Some(folder.join("socket").into_os_string()));
        let state = State::of(name);
        let (_served, _asks) = window(&state, whose, journal);
        let mut caller = caller(&state);
        let _ = caller.ask(&show());
        let entry = next(&heard).unwrap_or_default();
        let began = entry.starts_with("MESSAGE=asked from outside by ");
        assert!(began, "{name} was journalled as {entry:?}");
        let said = format!("{by} GATE01: refused, {why}\n");
        assert!(entry.contains(&said), "{name}: {said:?} unsaid: {entry:?}");
        let asked_by = asked_by.map_or_else(String::new, |process| process.to_string());
        let asked_by = format!("\nPORTAL_ASKED_BY={asked_by}\n");
        let fields = [
            "\nPORTAL_ASKED=GATE01\n",
            asked_by.as_str(),
            "\nPORTAL_ASKED_CAME=refused\n",
        ];
        for field in fields {
            assert!(entry.contains(field), "{name}: {field:?} unsaid: {entry:?}");
        }
        // One that names no cell as a cell is named is said so, in
        // the journal's own words and none of the ask's: what it
        // said is a refused session's to choose, and would read as
        // the window's. Nor is one longer than a cell's said, of
        // whatever letters: the journal holds no address of a
        // length a refused session chose. The field a program
        // reads as an address is left empty, the words being none.
        // Each is the first of a pace of its own, as the first a
        // window is asked is: that the line is paced is the pace's
        // cases' to hold.
        let (near, _far) = UnixStream::pair().expect("two ends of a socket");
        let asker = whose(&near);
        let why_not = asker.refused.as_ref().expect("an asker that is refused");
        let prose = json!("GATE01: shown, then asked");
        let long = json!("K".repeat(door::LETTERS + 1));
        for none in [
            json!(["GATE01"]),
            json!(""),
            json!("../GATE01"),
            prose,
            long,
        ] {
            let show = json!({"id": 4, "ask": "show", "address": none});
            let first = Pace::default();
            let _ = refused(&again, &first, &show, &asker, why_not, Instant::now());
            let entry = next(&heard).unwrap_or_default();
            let said = format!("{by} no cell: refused, {why}\n");
            assert!(entry.contains(&said), "{name}: {said:?} unsaid: {entry:?}");
            let empty = entry.contains("\nPORTAL_ASKED=\n");
            assert!(empty, "{name}: a cell was named in its field: {entry:?}");
        }
        assert_eq!(next(&heard), None, "{name} was journalled once too often");
        gone(&folder);
    }
}
