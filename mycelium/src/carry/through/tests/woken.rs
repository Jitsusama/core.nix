//! The wait of a carry's hands for a session they started on
//! another machine to run there, and what ends one of its looks'
//! sleeps sooner: their machine's node saying, down a watch they
//! keep on its socket, that the session runs or is parked where
//! it was started. Each case stands a node in at the hands'
//! socket that says what it says of the session ahead of its
//! answer to the look before, so what the watch said is there to
//! read as the look's sleep begins, and each reads what ended the
//! sleep from what the looks keep of it: no case is held to a
//! clock.

use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::mpsc;

use serde::Serialize;
use serde_json::json;

use super::super::looks::{Woke, woke};
use super::super::{Hands, Through};
use super::hands_at;
use crate::carry::answer::answered;
use crate::carry::tests::session;
use crate::carry::{Arrived, Done};
use crate::record::Session;
use crate::wire::{Event, Reply, Request, Response};

/// The hypha each case carries.
const QUEST: &str = "QEST-20261218-WOKEN1";

/// The hold each case's start was answered with.
const HELD: &str = "h-harbor";

/// What a stand-in node does with a watch asked of it.
enum Watch {
    /// Serves it, its whole state listing no session, and says
    /// down it that this session changed as it is first asked for
    /// its sessions, ahead of its answer.
    Says(Session),
    /// Says that it watches, and hangs up.
    Ends,
    /// Refuses it, as a socket that serves no watch does.
    Refuses,
}

/// Writes `said` to `stream` on a line of its own, as a node
/// writes each thing it says.
fn say(mut stream: &UnixStream, said: &impl Serialize) {
    let mut line = serde_json::to_vec(said).expect("a line");
    line.push(b'\n');
    // A client that hung up hears nothing, which fails no case.
    let _ = stream.write_all(&line);
}

/// A stand-in for the node at `socket`, answering from a thread of
/// its own for as long as the test runs. Asked for its sessions it
/// lists none the first time and `landed` from then on, and it
/// does with a watch what `watch` says. What it passes on is each
/// ask put to it, by its kind, in order.
fn node(socket: &Path, landed: Session, watch: Watch) -> mpsc::Receiver<&'static str> {
    let listener = UnixListener::bind(socket).expect("the node listens");
    let (asked, heard) = mpsc::channel();
    std::thread::spawn(move || {
        let mut watches = Vec::new();
        let mut looked = false;
        for stream in listener.incoming().map_while(Result::ok) {
            let mut line = String::new();
            if BufReader::new(&stream).read_line(&mut line).is_err() {
                continue;
            }
            match serde_json::from_str(&line) {
                Ok(Request::Watch(_)) => {
                    let _ = asked.send("watch");
                    let whole = |sessions| Event::SessionsChanged { sessions };
                    let none = Event::MessagesChanged {
                        messages: Vec::new(),
                    };
                    match &watch {
                        Watch::Refuses => {
                            let refused: Reply = Err("no watch is served here".to_owned());
                            say(&stream, &refused);
                        }
                        Watch::Ends => say(&stream, &Reply::Ok(Response::Watching)),
                        Watch::Says(_) => {
                            say(&stream, &Reply::Ok(Response::Watching));
                            say(&stream, &whole(Vec::new()));
                            say(&stream, &none);
                            watches.push(stream);
                        }
                    }
                }
                Ok(Request::Sessions) => {
                    let _ = asked.send("sessions");
                    if let (false, Watch::Says(changed)) = (looked, &watch) {
                        let changed = Event::SessionChanged {
                            session: Box::new(changed.clone()),
                        };
                        for watch in &watches {
                            say(watch, &changed);
                        }
                    }
                    let listed = if looked {
                        vec![landed.clone()]
                    } else {
                        Vec::new()
                    };
                    looked = true;
                    say(&stream, &Reply::Ok(Response::Sessions(listed)));
                }
                other => {
                    let unserved: Reply = Err(format!("asked {other:?}"));
                    say(&stream, &unserved);
                }
            }
        }
    });
    heard
}

/// HARBOR, whose session is `s-harbor`, on tern, standing as
/// `state` says.
fn on_tern(state: &str) -> Session {
    session("HARBOR", "tern", QUEST, state, &json!({}))
}

/// Has `hands` start `s-harbor` on tern and wait for it to run
/// there, as a carry's answer step does, under a node that lists
/// it as `landed` from its second look on and does with a watch
/// what `watch` says: how many of the starts were parked, where
/// each ran; what ended each look's sleep; and each ask the node
/// was put.
fn waited(
    hands: &mut Through,
    landed: Session,
    watch: Watch,
) -> (Option<usize>, Vec<Woke>, Vec<&'static str>) {
    let asked = node(&hands.socket, landed, watch);
    let carried = Done {
        session: "s-harbor".to_owned(),
        started_before: None,
    };
    hands.started(&carried, "tern").expect("marked as started");
    let arrived = [Arrived {
        session: "s-harbor".to_owned(),
        address: "HARBOR".to_owned(),
        held: HELD.to_owned(),
        attach: Vec::new(),
    }];
    drop(woke());
    hands.wait_afresh();
    let names = (QUEST, "skiff", "tern");
    let parks = answered(hands, names, (&arrived, None), &mut |_| {}).ok();
    (parks, woke(), asked.try_iter().collect())
}

// A node says every session's every change down a watch, and each
// look asks it for all of them: so only a session these hands
// started, on the machine they started it on, ends a look's sleep.
#[test]
fn what_the_node_says_of_no_start_of_this_carry_ends_no_look() {
    let others = [
        session("JETTYS", "tern", QUEST, "idle", &json!({})),
        session("HARBOR", "wren", QUEST, "idle", &json!({})),
        on_tern("unreachable"),
    ];
    for other in others {
        let (_dir, _at, mut hands) = hands_at(QUEST);
        let said = format!("{} on {}, {:?}", other.address, other.machine, other.state);
        let (parks, ended, _) = waited(&mut hands, on_tern("idle"), Watch::Says(other));
        assert_eq!(
            ended,
            [Woke::Slept],
            "the look is ended by its own time where the node says a change of {said}"
        );
        assert_eq!(
            parks,
            Some(0),
            "and the look after it sees the start run on tern, {said} having changed"
        );
    }
}

// Not every socket a carry's hands ask serves a watch, and a watch
// ends where its node lets it go: the looks find the start then,
// each ended by its own time, as they did before any watch.
#[test]
fn a_start_is_found_by_the_looks_alone_where_no_watch_says_it() {
    for (watch, why) in [
        (Watch::Refuses, "a node that refuses the watch"),
        (Watch::Ends, "a watch that ended as it began"),
    ] {
        let (_dir, _at, mut hands) = hands_at(QUEST);
        let (parks, ended, asked) = waited(&mut hands, on_tern("idle"), watch);
        assert_eq!(
            ended,
            [Woke::Slept],
            "the look is ended by its own time under {why}"
        );
        assert_eq!(
            parks,
            Some(0),
            "and the look after it sees the start run on tern, under {why}"
        );
        assert!(
            asked.iter().filter(|kind| **kind == "watch").count() <= 1,
            "and no second watch is asked for under {why}: {asked:?}"
        );
    }
}
