//! A show at the window's own socket: that the window is told as
//! its door tells it, and by whom; that what it says came of it is
//! what is answered; each refusal by its code, in words of the
//! socket's own that stay short however long the address; and that
//! a show waiting on the window holds up nothing else.

use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

use super::super::show::{Held, Window, answer, words};
use super::*;
use crate::door::{Came, Code, Refusal};

/// How long a step that should come at once is waited for.
const SOON: Duration = Duration::from_secs(20);

/// A window standing in, served under `state` in a terminal of
/// process 4100 and asked as by his own press: it says of a cell
/// what the cell's address names, and gives what it was told of
/// each ask.
fn window(state: &State) -> (Served, Receiver<(String, Option<u32>)>) {
    let (heard, asks) = mpsc::channel();
    let tell = move |asked: Asked| {
        // The door's words, which no answer here may say.
        let wont = |code| {
            let words = "as the line door says it".to_owned();
            Err(Refusal { code, words })
        };
        let came = match asked.address.as_str() {
            "GATE01" => Ok(Came::Shown),
            "MIRROR" => Ok(Came::Opening),
            "GONE03" => wont(Code::NoCell),
            "QUIET1" => wont(Code::NodeSilent),
            _ => wont(Code::TooLate),
        };
        let _ = heard.send((asked.address, asked.by));
        let _ = asked.answer.send(came);
    };
    let served = Served::open(Some(&state.0), Some(4100));
    let served = served.taking_by(tell, whose::his, crate::door::PATIENCE);
    (served, asks)
}

/// The code and the words `said` refuses by.
fn refusal(said: &Value) -> (&str, &str) {
    assert_eq!(said["shown"], Value::Null, "it was shown: {said}");
    let of = |part: &str| said["error"][part].as_str().unwrap_or_default();
    (of("code"), of("message"))
}

#[test]
fn a_show_is_said_to_the_window_with_who_asked_and_answered_as_the_window_says_came_of_it() {
    let state = State::of("sh-a");
    let (_served, asks) = window(&state);
    let mut caller = caller(&state);
    let came = |state: &str| json!({"window": key(), "terminal": 4100, "state": state});
    // The first line on its connection: no hello is owed before it.
    let shown = caller.ask(&json!({"id": 4, "ask": "show", "address": "GATE01"}));
    let wanted = json!({"id": 4, "shown": came("shown")});
    assert_eq!(shown, wanted, "a cell the window shows as it answers");
    let opening = caller.ask(&json!({"id": 5, "ask": "show", "address": "MIRROR"}));
    let wanted = json!({"id": 5, "shown": came("opening")});
    assert_eq!(opening, wanted, "a cell the window begins to open");
    // Who asked is the process the kernel names: this one.
    let by = cfg!(target_os = "linux").then(std::process::id);
    let told: Vec<_> = asks.try_iter().collect();
    let each = [("GATE01".to_owned(), by), ("MIRROR".to_owned(), by)];
    assert_eq!(told, each, "what the window was told, and by whom");
    // And what the socket answered before is answered still.
    let record = listed(&mut caller);
    assert_eq!(record["key"], key(), "its record beside a show");
}

#[test]
fn a_refusal_of_the_window_s_is_said_by_its_code_in_the_socket_s_own_words() {
    let state = State::of("sh-b");
    let (_served, _asks) = window(&state);
    let mut caller = caller(&state);
    let each = [
        ("GONE03", "no-cell", "node holds no cell at GONE03"),
        ("QUIET1", "node-silent", "node isn't answering"),
        ("LATE02", "too-slow", "no word on LATE02"),
    ];
    for (address, code, why) in each {
        let said = caller.ask(&json!({"id": 1, "ask": "show", "address": address}));
        let (coded, words) = refusal(&said);
        assert_eq!(coded, code, "how {address} was refused: {said}");
        assert!(words.contains(why), "why {address} was refused: {said}");
        let door_s = words.contains("as the line door says it");
        assert!(!door_s, "the door's words at the socket: {said}");
    }
}

#[test]
fn a_show_that_names_no_one_address_is_refused_and_the_window_told_nothing() {
    let state = State::of("sh-c");
    let (_served, asks) = window(&state);
    let mut caller = caller(&state);
    let none = json!({"id": 2, "ask": "show"});
    let named = |address: Value| json!({"id": 2, "ask": "show", "address": address});
    let bad = [json!("../GATE01"), json!(""), json!("GATE01 MIRROR")];
    let other = [json!(7), json!(["GATE01"]), Value::Null];
    let asked = bad.into_iter().chain(other).map(named);
    for ask in asked.chain([none]) {
        let said = caller.ask(&ask);
        let (code, words) = refusal(&said);
        assert_eq!(code, "bad-address", "{ask} was answered {said}");
        let how = words.contains("of at most 64 letters, figures, - and _");
        assert!(how, "{ask} wasn't told what an address is: {said}");
    }
    let told = asks.try_iter().count();
    assert_eq!(told, 0, "an ask that names no cell reached the window");
}

#[test]
fn a_refusal_s_words_stay_short_however_long_the_address_and_say_its_start() {
    let long = "K7QF2M".repeat(60);
    let start = &long[..24];
    for code in [Code::NoCell, Code::NodeSilent, Code::TooLate] {
        let words = words(code, &long);
        let letters = words.chars().count();
        assert!(letters < 240, "{code:?} said {letters} letters: {words}");
        assert!(words.contains(start), "{code:?} named no cell: {words}");
        let whole = words.contains(&long[..25]);
        assert!(!whole, "{code:?} said more of it than its start: {words}");
    }
    let short = words(Code::NoCell, "GATE01");
    assert!(short.contains(" GATE01;"), "a short one cut: {short}");
    // One as long as the most said is said whole, with no mark of
    // a cut after it.
    let most = words(Code::NoCell, start);
    assert!(most.contains(&format!(" {start};")), "cut: {most}");
}

#[test]
fn the_wait_a_refusal_names_in_words_is_the_wait_its_window_is_given() {
    let named = words(Code::TooLate, "GATE01");
    assert!(named.contains("in five seconds"), "its words: {named}");
    let given = crate::door::PATIENCE;
    assert_eq!(given, Duration::from_secs(5), "the door's wait moved");
}

#[test]
fn a_show_the_window_is_slow_to_answer_holds_up_no_other_ask_of_its_caller_s() {
    let state = State::of("sh-d");
    let (keep, kept) = mpsc::channel();
    let tell = move |asked: Asked| drop(keep.send(asked));
    let served = Served::open(Some(&state.0), None);
    let _served = served.taking_by(tell, whose::his, crate::door::PATIENCE);
    let mut caller = caller(&state);
    caller.send(&json!({"id": 1, "ask": "show", "address": "MIRROR"}));
    let asked = kept.recv_timeout(SOON).expect("the window is told");
    // The window has said nothing yet, and its caller asks on.
    let mut before = Vec::new();
    let list = json!({"id": 2, "ask": "list", "kind": "window"});
    let listed = caller.ask_hearing(&list, |said| before.push(said.clone()));
    assert_eq!(listed["records"][0]["key"], key(), "asked meanwhile");
    assert_eq!(before, Vec::<Value>::new(), "said before the list");
    asked.answer.send(Ok(Came::Shown)).expect("it still waits");
    let shown = caller.heard();
    assert_eq!(shown["id"], 1, "the show's own answer: {shown}");
    let state = &shown["shown"]["state"];
    assert_eq!(*state, "shown", "what came of it: {shown}");
}

#[test]
fn a_window_that_says_nothing_in_time_is_said_as_too_slow_and_shows_nothing_for_it_after() {
    let (keep, kept) = mpsc::channel();
    let tell = move |asked: Asked| drop(keep.send(asked));
    let window = Window {
        terminal: None,
        patience: Duration::from_millis(50),
    };
    let began = Instant::now();
    let said = json!({"ask": "show", "address": "MIRROR"});
    let answer = answer(&said, None, window, &Held::default(), &tell);
    let waited = began.elapsed() >= window.patience;
    assert!(waited, "it gave the window no time: {answer}");
    let (code, words) = refusal(&answer);
    assert_eq!(code, "too-slow", "a window that said nothing: {answer}");
    let no_word = words.contains("no word on MIRROR");
    assert!(no_word, "it wasn't said as no word on the cell: {answer}");
    // The window hears when it was asked, so one that hears it late
    // knows its caller was told and shows nothing.
    let asked = kept.try_recv().expect("the window was told");
    assert!(asked.at >= began, "when it was asked: before it was");
    let gone = asked.answer.send(Ok(Came::Shown)).is_err();
    assert!(gone, "an answer come too late was still waited for");
}
