//! A session's acts, done as the shell asks for one by its row's `ask`
//! (served.rs), so the shell steers no session itself and the rows and
//! what their acts do sit in one place. Each act is a steer the realm's
//! node puts in the session's inbox, here or carried to the machine
//! running it, or a wake of one parked here. Go To stays the shell's,
//! since it moves niri's focus, which only the shell holds.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

use crate::address::asked_by;
use crate::approval;
use crate::clock;
use crate::feedback::Landings;
use crate::tell::Routes;

/// The acts that steer a session by their own name, as the node takes
/// them; Wake only wakes one parked, putting nothing in its inbox.
const STEERED: [&str; 5] = ["pause", "resume", "stop", "close", "wake"];

/// The act that parks a session: its program ends, to wake when it's
/// spoken to.
const PARK: &str = "park";

/// The asks that are a press of a row's: a session's acts, a talk, an
/// answer to what it asks and Withdraw on a review it approved. Each is
/// steered, so each may say the node the surface it was pressed on
/// (peered.rs), which [`done_by`] does.
pub const PRESSED: [&str; 9] = [
    "pause",
    "resume",
    "stop",
    "close",
    "wake",
    PARK,
    "talk",
    "answer",
    approval::WITHDRAW,
];

/// How long the node may take to answer a steer before the act is said
/// to have failed, since the shell waits on its answer to say what
/// happened, and the node answers one in milliseconds.
const PATIENCE: Duration = Duration::from_secs(5);

/// The node's ask for an act the shell asked for, or none for an ask
/// that isn't a session's act, so the daemon's other asks are answered as
/// they were, and why for an act it can't do. `now_ms` names a talk, so
/// its answer can be followed as the harness takes it.
pub fn steer_of(said: &Value, now_ms: u128) -> Option<Result<Value, String>> {
    let ask = said["ask"].as_str()?;
    let steer = if STEERED.contains(&ask) {
        json!({"act": ask, "from": "joel"})
    } else if ask == PARK {
        // A park says when it was asked and nothing more, as the node
        // takes one (its steer.rs).
        let at = clock::text_of(i64::try_from(now_ms).unwrap_or(i64::MAX));
        json!({"act": PARK, "at": at, "from": "joel"})
    } else if ask == "talk" {
        match said["text"].as_str() {
            Some(text) if !text.trim().is_empty() => {
                let mut talk =
                    json!({"text": text, "id": format!("talk-{now_ms}"), "from": "joel"});
                // Said now, the words go into the run under way after its
                // tool, as Super+S says them to the void, whose run only
                // routes his last line; any other talk waits for the turn
                // to end, as Joel asked (12 November, lib/mesh/steer.ts).
                if said["now"] == Value::Bool(true) {
                    talk["now"] = Value::Bool(true);
                }
                talk
            }
            _ => return Some(Err("a talk has words to say".to_owned())),
        }
    } else {
        return None;
    };
    // Only an address of an address's shape is sent the node: the shell
    // reads a presence itself, so what it asks by is a session's own word.
    Some(
        asked_by(ask, &said["address"])
            .map(|address| json!({"ask": "steer", "address": address, "steer": steer})),
    )
}

/// The node's ask for whatever act of a row's the shell asked for, or
/// none for an ask that is no act: his Withdraw on a review approved for
/// him, found by its landing among `landings` and steered to the session
/// `routes` reaches, never by what the shell names (approval.rs); else a
/// session's own act ([`steer_of`]).
pub fn steer_for(
    said: &Value,
    (landings, routes): (&Landings, &Routes),
    now_ms: u128,
) -> Option<Result<Value, String>> {
    approval::steer_of(said, landings, routes, now_ms).or_else(|| steer_of(said, now_ms))
}

/// The answer to an act: the node's own, `steered` with the machine it
/// was put on or the node's error, or an error saying why it wasn't
/// asked, in the form the shell reads either (Sessions.qml's steer). One
/// the node was sent but never answered is `unanswered`, not
/// `unsteered`, since the node may have put it; only an answer's Talk
/// reads it yet (TalkAnswers.js's unheard), and Sessions.qml's steered
/// still says any act not steered. Not tell.rs's `unheard`, which says
/// nothing was sent.
pub fn done(steer: Result<Value, String>, node: &Path) -> Value {
    done_by(steer, node, None)
}

/// [`done`] for an act asked on `surface`: the surface the shell,
/// proved the sender, says a key of the person's pressed it on
/// (peered.rs), none where it says none or wasn't proved the sender.
/// One that names a surface is asked as the node's own socket says a
/// steer, since its interface reads no surface, and is answered in the
/// interface's shape: `steered` says the `surface` too where the node
/// laid who asked on the steer's line, and not where it dropped the
/// word, read none, or told a session on another machine. Nothing is
/// refused for the word, so what asked reads from the answer whether
/// its press was marked.
pub fn done_by(steer: Result<Value, String>, node: &Path, surface: Option<&str>) -> Value {
    let asked = steer.map(|steer| match surface {
        Some(surface) => pressed(node, &steer, surface),
        None => asked(node, &steer),
    });
    match asked {
        Ok(Ok(answer)) => answer,
        Ok(Err(missed)) => json!({"error": {
            "code": if missed.sent { "unanswered" } else { "unsteered" },
            "message": format!("the node didn't answer: {}", missed.why)}}),
        Err(why) => refused(&why),
    }
}

/// The answer to an act on a machine that runs no node: why it wasn't
/// asked, where `steer` says so, since that holds whatever would have
/// carried it; else that nothing here steers it.
pub fn nodeless(steer: Result<Value, String>) -> Value {
    let none = || "this machine runs no node to steer it through".to_owned();
    refused(&steer.err().unwrap_or_else(none))
}

fn refused(why: &str) -> Value {
    json!({"error": {"code": "unsteered", "message": why}})
}

/// Why the node gave no answer, and whether the steer had been `sent` it
/// by then, so it may have been put.
struct Missed {
    sent: bool,
    why: io::Error,
}

fn unsent(why: io::Error) -> Missed {
    Missed { sent: false, why }
}

fn unanswered(why: io::Error) -> Missed {
    Missed { sent: true, why }
}

/// Asks the node at `socket` for `steer`, after the hello every client of
/// the interface opens with, and gives its answer without its id.
fn asked(socket: &Path, steer: &Value) -> Result<Value, Missed> {
    let mut stream = UnixStream::connect(socket).map_err(unsent)?;
    stream.set_read_timeout(Some(PATIENCE)).map_err(unsent)?;
    let mut ask = steer.clone();
    ask["id"] = json!(2);
    writeln!(stream, "{}\n{ask}", json!({"id": 1, "ask": "hello"})).map_err(unsent)?;
    for line in BufReader::new(stream).lines() {
        let Ok(mut answer) = serde_json::from_str::<Value>(&line.map_err(unanswered)?) else {
            continue;
        };
        if answer.get("id") != Some(&json!(2)) {
            continue;
        }
        if let Some(fields) = answer.as_object_mut() {
            fields.remove("id");
        }
        return Ok(answer);
    }
    Err(unanswered(io::Error::new(
        io::ErrorKind::UnexpectedEof,
        "it hung up before answering",
    )))
}

/// Asks the node at `socket` for `steer` as its own socket says one,
/// naming the `surface` that asks it, and gives its answer as the
/// interface would: `steered` with the machine and the surface the node
/// laid, or the node's refusal under the interface's code for one. An
/// answer in any other shape may still have been told, so it is one
/// never answered.
fn pressed(socket: &Path, steer: &Value, surface: &str) -> Result<Value, Missed> {
    let mut stream = UnixStream::connect(socket).map_err(unsent)?;
    stream.set_read_timeout(Some(PATIENCE)).map_err(unsent)?;
    let ask = json!({"Steer": {"address": steer["address"], "steer": steer["steer"],
        "surface": surface}});
    writeln!(stream, "{ask}").map_err(unsent)?;
    let mut line = String::new();
    let read = BufReader::new(stream)
        .read_line(&mut line)
        .map_err(unanswered)?;
    if read == 0 {
        return Err(unanswered(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "it hung up before answering",
        )));
    }
    let reply: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
    if let Some(why) = reply["Err"].as_str() {
        return Ok(json!({"error": {"code": "refused", "message": why}}));
    }
    let told = &reply["Ok"]["Steered"];
    let Some(machine) = told["machine"].as_str() else {
        return Err(unanswered(io::Error::new(
            io::ErrorKind::InvalidData,
            "what it said back couldn't be read",
        )));
    };
    let mut steered = json!({"machine": machine});
    if let Some(laid) = told["surface"].as_str() {
        steered["surface"] = json!(laid);
    }
    Ok(json!({"steered": steered}))
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixListener;
    use std::path::PathBuf;
    use std::thread;

    use super::*;

    #[test]
    fn each_act_is_the_steer_the_node_takes() {
        for act in STEERED {
            let asked = steer_of(&json!({"ask": act, "address": "p9r1ki"}), 7);
            assert_eq!(
                asked,
                Some(Ok(json!({"ask": "steer", "address": "P9R1KI",
                    "steer": {"act": act, "from": "joel"}}))),
                "{act} steers the session by its address, as Joel"
            );
        }
        assert_eq!(
            steer_of(
                &json!({"ask": "talk", "address": "P9R1KI", "text": "what now?"}),
                7
            ),
            Some(Ok(json!({"ask": "steer", "address": "P9R1KI",
                "steer": {"text": "what now?", "id": "talk-7", "from": "joel"}}))),
            "a talk says its words under an id of its own"
        );
    }

    #[test]
    fn a_talk_said_now_goes_into_the_turn_and_nothing_else_does() {
        let talk = |now: Value| {
            let mut said = json!({"ask": "talk", "address": "VOID01", "text": "and this"});
            if !now.is_null() {
                said["now"] = now;
            }
            steer_of(&said, 7)
                .and_then(Result::ok)
                .map(|asked| asked["steer"].clone())
        };
        assert_eq!(
            talk(json!(true)),
            Some(json!({"text": "and this", "id": "talk-7", "from": "joel", "now": true})),
            "a talk said now goes into the run under way"
        );
        for unsaid in [json!(false), json!("true"), json!(1), Value::Null] {
            assert_eq!(
                talk(unsaid.clone()),
                Some(json!({"text": "and this", "id": "talk-7", "from": "joel"})),
                "a talk with now as {unsaid} waits for the turn to end"
            );
        }
        assert_eq!(
            steer_of(&json!({"ask": "pause", "address": "P", "now": true}), 7),
            Some(Ok(json!({"ask": "steer", "address": "P",
                "steer": {"act": "pause", "from": "joel"}}))),
            "only words are said now, never an act"
        );
    }

    #[test]
    fn a_park_says_when_it_was_asked_and_nothing_more() {
        assert_eq!(
            steer_of(
                &json!({"ask": "park", "address": "NAPPER"}),
                1_797_249_600_000
            ),
            Some(Ok(json!({"ask": "steer", "address": "NAPPER",
                "steer": {"act": "park", "at": "2026-12-14T12:00:00.000Z", "from": "joel"}}))),
            "the node takes a park that says act, at and from alone"
        );
    }

    #[test]
    fn every_act_steered_by_its_name_is_a_press() {
        for act in STEERED {
            assert!(
                PRESSED.contains(&act),
                "{act} is steered, so its press may say its surface"
            );
        }
    }

    #[test]
    fn an_act_it_cant_do_says_why_and_any_other_ask_isnt_its() {
        assert!(
            matches!(
                steer_of(&json!({"ask": "talk", "address": "P", "text": " "}), 7),
                Some(Err(_))
            ),
            "a talk of nothing isn't sent"
        );
        assert!(
            matches!(steer_of(&json!({"ask": "pause"}), 7), Some(Err(_))),
            "an act for no session isn't sent"
        );
        // The long s capitalises to S: sent on, it would steer SKIFF.
        for odd in ["\u{17f}kiff", "SKI\nFF", "ABCDEFGHIJKLM"] {
            assert!(
                matches!(
                    steer_of(&json!({"ask": "pause", "address": odd}), 7),
                    Some(Err(_))
                ),
                "nor one for {odd:?}, which is no address"
            );
        }
        assert_eq!(
            steer_of(&json!({"ask": "sharing", "sharing": true}), 7),
            None,
            "the daemon's other asks are answered as they were"
        );
        assert_eq!(
            steer_of(
                &json!({"ask": "carry", "quest": "QEST-20261115-HARBOR", "to": "skiff",
                    "address": "P"}),
                7
            ),
            None,
            "a carry is the shell's to ask the node, so asked of the daemon it steers nothing"
        );
    }

    #[test]
    fn an_act_is_answered_as_the_node_answers_it() {
        let socket = std::env::temp_dir().join(format!("agents-acts-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("a socket to stand in for the node");
        let node = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("the act asks the node");
            let mut answering = stream.try_clone().expect("a stream to answer on");
            let mut asks = BufReader::new(stream).lines();
            let hello = asks.next().expect("a hello").expect("a line");
            writeln!(answering, r#"{{"id": 1, "hello": {{}}}}"#).expect("the hello answered");
            let ask = asks.next().expect("a steer").expect("a line");
            writeln!(
                answering,
                r#"{{"id": 2, "steered": {{"machine": "skiff"}}}}"#
            )
            .expect("the steer answered");
            (hello, ask)
        });
        let steer =
            steer_of(&json!({"ask": "wake", "address": "NAPPER"}), 7).expect("wake is an act");
        let answer = done(steer, &socket);
        let (hello, ask) = node.join().expect("the node stood in");
        let _ = std::fs::remove_file(&socket);
        assert_eq!(
            answer,
            json!({"steered": {"machine": "skiff"}}),
            "the node's answer, without its id"
        );
        assert!(hello.contains(r#""hello""#), "it opens with hello: {hello}");
        let ask: Value = serde_json::from_str(&ask).expect("the steer is JSON");
        assert_eq!(
            (&ask["ask"], &ask["address"], &ask["steer"]["act"]),
            (&json!("steer"), &json!("NAPPER"), &json!("wake")),
            "it asks the node to wake the session: {ask}"
        );
    }

    /// A node standing in for one steer said as its socket says one: it
    /// reads a line, answers `reply` and gives the line it read.
    fn wire_node(name: &str, reply: &'static str) -> (PathBuf, thread::JoinHandle<String>) {
        let named = format!("agents-acts-{name}-{}.sock", std::process::id());
        let socket = std::env::temp_dir().join(named);
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("a socket to stand in for the node");
        let node = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("the act asks the node");
            let mut answering = stream.try_clone().expect("a stream to answer on");
            let mut asks = BufReader::new(stream).lines();
            let ask = asks.next().expect("a steer").expect("a line");
            writeln!(answering, "{reply}").expect("the steer answered");
            ask
        });
        (socket, node)
    }

    /// What a pause the launcher pressed is answered where the node
    /// answers `reply`, with the line the node was asked by.
    fn pressed(name: &str, reply: &'static str) -> (Value, Value) {
        let (socket, node) = wire_node(name, reply);
        let steer =
            steer_of(&json!({"ask": "pause", "address": "p9r1ki"}), 7).expect("pause is an act");
        let answer = done_by(steer, &socket, Some("launcher"));
        let ask = node.join().expect("the node stood in");
        let _ = std::fs::remove_file(&socket);
        (answer, serde_json::from_str(&ask).unwrap_or(Value::Null))
    }

    #[test]
    fn an_act_pressed_on_a_surface_names_it_and_says_what_the_node_laid() {
        let (answer, ask) = pressed(
            "laid",
            r#"{"Ok":{"Steered":{"machine":"skiff","surface":"launcher"}}}"#,
        );
        assert_eq!(
            ask,
            json!({"Steer": {"address": "P9R1KI", "surface": "launcher",
                "steer": {"act": "pause", "from": "joel"}}}),
            "the node is asked as its socket says a steer, naming the surface"
        );
        assert_eq!(
            answer,
            json!({"steered": {"machine": "skiff", "surface": "launcher"}}),
            "the answer says the surface the node laid on the steer's line"
        );
    }

    #[test]
    fn a_pressed_act_says_no_surface_the_node_didnt_lay() {
        let (answer, _) = pressed("unlaid", r#"{"Ok":{"Steered":{"machine":"skiff"}}}"#);
        assert_eq!(
            answer,
            json!({"steered": {"machine": "skiff"}}),
            "a node that dropped the word, or reads none, is answered as steered alone"
        );
        let (answer, _) = pressed(
            "odd",
            r#"{"Ok":{"Steered":{"machine":"skiff","surface":7}}}"#,
        );
        assert_eq!(
            answer,
            json!({"steered": {"machine": "skiff"}}),
            "a surface said as no word is passed on as none"
        );
    }

    #[test]
    fn a_pressed_act_the_node_refuses_is_refused_in_the_nodes_words() {
        let (answer, _) = pressed("refused", r#"{"Err":"no session goes by P9R1KI"}"#);
        assert_eq!(
            answer,
            json!({"error": {"code": "refused", "message": "no session goes by P9R1KI"}}),
            "as the node's interface refuses a steer, so the shell words it as it did"
        );
    }

    #[test]
    fn a_pressed_act_answered_in_no_shape_read_here_may_have_gone() {
        for (name, reply) in [
            ("empty", "{}"),
            ("unread", "not json"),
            ("other", r#"{"Ok":7}"#),
        ] {
            let (answer, _) = pressed(name, reply);
            assert_eq!(
                answer["error"]["code"],
                json!("unanswered"),
                "the node took {reply:?}'s steer, so it isn't said not done: {answer}"
            );
        }
    }

    #[test]
    fn an_act_with_no_node_says_it_wasnt_done() {
        let gone = std::env::temp_dir().join("agents-acts-no-node.sock");
        let answer = done(Ok(json!({"ask": "steer"})), &gone);
        assert!(
            answer["error"]["message"]
                .as_str()
                .is_some_and(|why| why.starts_with("the node didn't answer")),
            "it says the node didn't answer: {answer}"
        );
        assert_eq!(
            answer["error"]["code"],
            json!("unsteered"),
            "one never sent is said not done"
        );
    }

    #[test]
    fn a_pressed_act_with_no_node_says_it_wasnt_done() {
        let gone = std::env::temp_dir().join("agents-acts-pressed-no-node.sock");
        let steer =
            steer_of(&json!({"ask": "pause", "address": "p9r1ki"}), 7).expect("pause is an act");
        let answer = done_by(steer, &gone, Some("launcher"));
        assert_eq!(
            answer["error"]["code"],
            json!("unsteered"),
            "a press never sent is said not done: {answer}"
        );
    }

    #[test]
    fn a_pressed_act_sent_to_a_node_that_hung_up_is_unanswered() {
        let socket = std::env::temp_dir().join(format!(
            "agents-acts-pressed-mute-{}.sock",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("a socket to stand in for the node");
        let node = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("the press asks the node");
            // It takes the steer, then hangs up without a word.
            let mut asks = BufReader::new(stream).lines();
            asks.next().expect("a steer").expect("a line")
        });
        let steer =
            steer_of(&json!({"ask": "pause", "address": "p9r1ki"}), 7).expect("pause is an act");
        let answer = done_by(steer, &socket, Some("launcher"));
        let ask = node.join().expect("the node stood in");
        let _ = std::fs::remove_file(&socket);
        assert!(ask.contains("P9R1KI"), "the node was sent the steer: {ask}");
        assert_eq!(
            answer["error"]["code"],
            json!("unanswered"),
            "a press sent but never answered may have gone: {answer}"
        );
        assert!(
            answer["error"]["message"]
                .as_str()
                .is_some_and(|why| why.contains("it hung up before answering")),
            "it says the node hung up, as an act's answer does: {answer}"
        );
    }

    #[test]
    fn an_act_sent_to_a_node_that_hung_up_is_unanswered() {
        let socket =
            std::env::temp_dir().join(format!("agents-acts-mute-{}.sock", std::process::id()));
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("a socket to stand in for the node");
        let node = thread::spawn(move || {
            let (stream, _) = listener.accept().expect("the act asks the node");
            let mut asks = BufReader::new(stream).lines();
            let _hello = asks.next().expect("a hello").expect("a line");
            // It takes the steer, then hangs up without a word.
            asks.next().expect("a steer").expect("a line")
        });
        let answer = done(Ok(json!({"ask": "steer", "address": "MUTE"})), &socket);
        let ask = node.join().expect("the node stood in");
        let _ = std::fs::remove_file(&socket);
        assert!(ask.contains("MUTE"), "the node was sent the steer: {ask}");
        assert_eq!(
            answer["error"]["code"],
            json!("unanswered"),
            "one sent but never answered may have gone: {answer}"
        );
    }
}
