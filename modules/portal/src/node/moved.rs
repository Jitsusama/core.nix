//! A session with no screen of pi's given one: the steer that asks
//! it, and the thread that asks the node to hand each on, so
//! nothing he types waits on a node that is slow to answer.
//!
//! Such a session is held by a host that draws nothing, and the
//! window shows its record (record/unscreened.rs). The steer is the
//! move its harness takes to plain pi: the session waits until
//! nothing of its own is out, and the pi that tends it in its hold
//! then runs it on pi's own screen. Its harness takes that move
//! only where the node vouches the person's own login asked it, so
//! the steer says it is his and the node says whether it saw so.
//! It names no words of his and so never says `typed`, and says
//! this window asks it, as every steer of his does (`his`).
//!
//! The node's answer says only that it handed the move on. What
//! became of it the session says itself, in its presence: that a
//! move waits and what holds it (`moving`), that one was called
//! off and why (`moveOff`), and no longer that it has no screen of
//! pi's (`hosted.drawsNothing`) once it runs on one. So the thread
//! watches that one session's record from when its move is handed
//! on, and says each of those as the record first says it. No
//! clock is read: a session that says nothing more is said nothing
//! more of, which is all a move its harness dropped unvouched ever
//! shows. The watch is let go once the session has pi's screen or
//! called the move off, when another session is asked for, and
//! with the thread.
//!
//! A presence keeps the last move called off until another is
//! asked, so one that stood when the record was first heard is an
//! older ask's and is never said. A move called off before that
//! first hearing reads the same, and goes unsaid.

use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;

use serde_json::{Value, json};

use super::{Node, Watched, his, steered, watching};
use crate::cells;

/// One session to be given pi's screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    /// The cell the node holds for the session.
    pub address: String,
    /// What that cell is called.
    pub by: String,
    /// The session's id, which its record is watched by.
    pub session: String,
}

/// How a session asked to take pi's screen stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    /// The node handed the move on.
    Asked,
    /// The session took the move and waits to be free: what it
    /// says holds it, where it says.
    Waits(Option<String>),
    /// The session called the move off, and why in its words.
    Off(String),
    /// The session runs on pi's own screen.
    Given,
    /// The node says nothing of the session now.
    Unsaid,
}

/// What came of asking pi's screen for the session of the cell at
/// `address`, called `by`: how it stands, or why the node didn't
/// hand the move on, in the node's words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moved {
    pub address: String,
    pub by: String,
    pub went: Result<Screen, String>,
}

/// The node's ask that has the session at `address` move to plain
/// pi, as the person's own, at `now` in seconds since 1970.
fn to_pi(address: &str, now: i64) -> Value {
    let steer = json!({"act": "move", "to": "pi", "at": cells::stamp(now), "from": "joel"});
    his(address, &steer)
}

/// What a session's record says of a move to pi's screen, or
/// nothing where it says none: one that ended or can't be reached
/// says nothing of a screen, and neither does one with no presence
/// or one that has no screen of pi's still and no move waiting.
/// `before` is when the move it had called off as it was first
/// heard was called off, which is an older ask's.
fn says(session: &Value, before: Option<&str>) -> Option<Screen> {
    let presence = &session["presence"];
    let state = session["state"].as_str().unwrap_or_default();
    if matches!(state, "ended" | "unreachable") || !presence.is_object() {
        return None;
    }
    let (moving, off) = (&presence["moving"], &presence["moveOff"]);
    if moving["to"] == "pi" {
        let holds = moving["holds"].as_str().map(str::to_owned);
        return Some(Screen::Waits(holds));
    }
    let at = off["at"].as_str();
    if off["to"] == "pi" && at.is_some() && at != before {
        let why = off["why"].as_str().unwrap_or_default().to_owned();
        return Some(Screen::Off(why));
    }
    (presence["hosted"]["drawsNothing"] != true).then_some(Screen::Given)
}

/// What is kept of the one session followed.
#[derive(Default)]
struct Followed {
    /// Whether its record has been heard yet.
    known: bool,
    /// When the move its record had called off as it was first
    /// heard was called off, where it had one.
    before: Option<String>,
    /// What was last said of it.
    last: Option<Screen>,
    /// Its watch, until it is let go.
    watched: Option<Watched>,
    /// Whether all there is to say of this move has been said.
    settled: bool,
}

impl Followed {
    /// What to say of the session's record as the node now says
    /// it, `session`, or that it says none: only what differs from
    /// what was last said, and nothing once the move has settled,
    /// which lets the watch go.
    fn hears(&mut self, session: Option<&Value>) -> Option<Screen> {
        if self.settled {
            return None;
        }
        let said = match session {
            None => Screen::Unsaid,
            Some(session) => {
                if !self.known {
                    let off = session["presence"]["moveOff"]["at"].as_str();
                    (self.known, self.before) = (true, off.map(str::to_owned));
                }
                says(session, self.before.as_deref())?
            }
        };
        if self.last.as_ref() == Some(&said) {
            return None;
        }
        self.last = Some(said.clone());
        if matches!(said, Screen::Given | Screen::Off(_)) {
            self.settled = true;
            drop(self.watched.take());
        }
        Some(said)
    }
}

/// What two threads keep between them, whatever one that fell
/// while it held this left there.
fn kept<Kept>(shared: &Mutex<Kept>) -> MutexGuard<'_, Kept> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Watches the record of the session `moved` names and has `heard`
/// told what it says of its move, and gives what is kept of it.
/// Where nothing listens at the node's socket, that the node says
/// nothing of it.
fn follows<Heard>(node: &Node, moved: Move, heard: &Arc<Mutex<Heard>>) -> Arc<Mutex<Followed>>
where
    Heard: Fn(Moved) + Send + 'static,
{
    let followed = Arc::<Mutex<Followed>>::default();
    let (keeps, tells) = (Arc::clone(&followed), Arc::clone(heard));
    let Move {
        address,
        by,
        session,
    } = moved;
    let unsaid = Moved {
        address: address.clone(),
        by: by.clone(),
        went: Ok(Screen::Unsaid),
    };
    let watched = watching(node, &session, move |record| {
        // What is kept is let go before the window is told.
        let said = kept(&keeps).hears(record.as_ref());
        if let Some(screen) = said {
            let (address, by) = (address.clone(), by.clone());
            let went = Ok(screen);
            kept(&tells)(Moved { address, by, went });
        }
    });
    match watched {
        // A session that settled as its record was first heard has
        // nothing more to say, and its watch is dropped here.
        Ok(watched) => {
            let mut keeps = kept(&followed);
            if !keeps.settled {
                keeps.watched = Some(watched);
            }
        }
        Err(_) => kept(heard)(unsaid),
    }
    followed
}

/// Starts the thread that asks the node to give each session sent
/// it pi's screen, in the order sent, and says how each went: first
/// what the node made of the ask, and then, of the session last
/// asked for, each thing its record says of the move.
pub fn moving<Heard>(node: Node, heard: Heard) -> Sender<Move>
where
    Heard: Fn(Moved) + Send + 'static,
{
    let (asked, all) = mpsc::channel::<Move>();
    // The watch's own thread tells the window too.
    let heard = Arc::new(Mutex::new(heard));
    thread::spawn(move || {
        let mut followed = Arc::<Mutex<Followed>>::default();
        for moved in all {
            // One session is followed: the one last asked for.
            drop(kept(&followed).watched.take());
            let went = steered(&node, &to_pi(&moved.address, cells::now()));
            let handed = went.is_ok();
            let (address, by) = (moved.address.clone(), moved.by.clone());
            let went = went.map(|()| Screen::Asked);
            kept(&heard)(Moved { address, by, went });
            if handed {
                followed = follows(&node, moved, &heard);
            }
        }
        drop(kept(&followed).watched.take());
    });
    asked
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::Duration;

    use super::*;

    /// A session a host holds with no screen of pi's, as its node
    /// says it, with `more` said in its presence besides.
    fn unscreened(more: &Value) -> Value {
        let mut session = json!({"here": true, "state": "idle", "held": "h1",
            "presence": {"hosted": {"host": "h1", "conversation": "c1", "drawsNothing": true}}});
        for (key, said) in more.as_object().into_iter().flatten() {
            session["presence"][key] = said.clone();
        }
        session
    }

    /// The same session once it runs on pi's own screen.
    fn screened() -> Value {
        json!({"here": true, "state": "idle", "held": "h1", "presence": {"strip": {}}})
    }

    #[test]
    fn the_ask_is_a_move_to_plain_pi_said_as_his_with_no_words_and_never_typed() {
        let asked = to_pi("gate01", 1_796_731_200);
        let steer = json!({"act": "move", "to": "pi", "at": "2026-12-08T12:00:00.000Z",
            "from": "joel"});
        let whole = json!({"id": 2, "ask": "steer", "address": "GATE01", "steer": steer,
            "surface": "portal"});
        assert_eq!(
            asked, whole,
            "as the node takes a move of his from his window"
        );
    }

    #[test]
    fn a_move_no_node_took_comes_back_saying_so_and_whose_it_was() {
        let nowhere = Node {
            socket: PathBuf::from("/nonexistent/portal-test.sock"),
            realm: None,
        };
        let (tell, told) = mpsc::channel();
        let moves = moving(nowhere, move |went| {
            let _ = tell.send(went);
        });
        for by in ["Gate on a Room", "Rooms Link"] {
            let asked = Move {
                address: "GATE01".to_owned(),
                by: by.to_owned(),
                session: "s1".to_owned(),
            };
            moves.send(asked).expect("the thread stands");
        }
        for by in ["Gate on a Room", "Rooms Link"] {
            let went = told.recv_timeout(Duration::from_secs(30));
            let unanswered = Moved {
                address: "GATE01".to_owned(),
                by: by.to_owned(),
                went: Err("the node didn't answer".to_owned()),
            };
            assert_eq!(went, Ok(unanswered), "in the order he asked them");
        }
    }

    #[test]
    fn a_record_says_a_move_that_waits_one_called_off_and_pi_s_screen_and_nothing_else() {
        let none = json!({});
        assert_eq!(says(&unscreened(&none), None), None, "no move yet");
        let held = json!({"moving": {"to": "pi", "since": "2026-12-08T12:00:00.000Z",
            "holds": "a run under way"}});
        let waits = Screen::Waits(Some("a run under way".to_owned()));
        assert_eq!(says(&unscreened(&held), None), Some(waits), "held");
        let free = json!({"moving": {"to": "pi", "since": "2026-12-08T12:00:00.000Z"}});
        let unheld = Some(Screen::Waits(None));
        assert_eq!(says(&unscreened(&free), None), unheld, "held by nothing");
        let off = json!({"moveOff": {"to": "pi", "since": "2026-12-08T12:00:00.000Z",
            "at": "2026-12-08T12:45:00.000Z", "why": "it waited 45 minutes"}});
        let called = Some(Screen::Off("it waited 45 minutes".to_owned()));
        assert_eq!(says(&unscreened(&off), None), called, "called off");
        // One called off when the record was first heard is older.
        let then = Some("2026-12-08T12:45:00.000Z");
        assert_eq!(says(&unscreened(&off), then), None, "an older ask's");
        // A move to a host is no move to pi's screen.
        let hosted = json!({"moving": {"to": "host", "since": "2026-12-08T12:00:00.000Z"},
            "moveOff": {"to": "host", "since": "2026-12-08T11:00:00.000Z",
                "at": "2026-12-08T11:45:00.000Z", "why": "it waited 45 minutes"}});
        assert_eq!(says(&unscreened(&hosted), None), None, "a move to a host");
        assert_eq!(says(&screened(), None), Some(Screen::Given), "on pi's");
        // A session that ended, one out of reach and one that says
        // no presence say nothing of a screen.
        for state in ["ended", "unreachable"] {
            let mut gone = screened();
            gone["state"] = json!(state);
            assert_eq!(says(&gone, None), None, "one {state}");
        }
        let silent = json!({"here": true, "state": "idle"});
        assert_eq!(says(&silent, None), None, "one with no presence");
    }

    #[test]
    fn a_session_followed_is_said_as_it_changes_and_no_more_once_it_settled() {
        let mut followed = Followed::default();
        // It stood called off for an older ask as it was first
        // heard, which is never said.
        let older = json!({"moveOff": {"to": "pi", "since": "2026-12-08T10:00:00.000Z",
            "at": "2026-12-08T10:45:00.000Z", "why": "it waited 45 minutes"}});
        assert_eq!(followed.hears(Some(&unscreened(&older))), None, "older");
        let held = json!({"moving": {"to": "pi", "since": "2026-12-08T12:00:00.000Z",
            "holds": "a run under way"}});
        let waits = Screen::Waits(Some("a run under way".to_owned()));
        let record = unscreened(&held);
        assert_eq!(followed.hears(Some(&record)), Some(waits), "it waits");
        assert_eq!(followed.hears(Some(&record)), None, "said once");
        // The node holding nothing of it for a while is said once,
        // and settles nothing.
        assert_eq!(followed.hears(None), Some(Screen::Unsaid), "unsaid");
        assert_eq!(followed.hears(None), None, "unsaid once");
        assert!(!followed.settled, "a silent node settled the move");
        let given = Some(Screen::Given);
        assert_eq!(followed.hears(Some(&screened())), given, "pi's screen");
        assert!(followed.settled, "pi's screen didn't settle the move");
        assert_eq!(followed.hears(Some(&record)), None, "after it settled");
        // One called off since it was first heard settles it too.
        let mut followed = Followed::default();
        assert_eq!(followed.hears(Some(&unscreened(&older))), None, "older");
        let off = json!({"moveOff": {"to": "pi", "since": "2026-12-08T12:00:00.000Z",
            "at": "2026-12-08T12:45:00.000Z", "why": "its person resumed it"}});
        let called = Some(Screen::Off("its person resumed it".to_owned()));
        assert_eq!(followed.hears(Some(&unscreened(&off))), called, "off");
        assert!(followed.settled, "a move called off didn't settle");
    }
}
