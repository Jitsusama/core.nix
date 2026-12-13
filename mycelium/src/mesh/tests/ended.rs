//! A presence whose body says its session ended, as the last word a
//! link tells of a park its node says ended does: no `state`, and when
//! it ended as `ended`. Read by its state alone, a word that names none
//! is a session running, so such a word reads as ended, of another
//! machine's session or this one's, and one whose `ended` is null names
//! no end.

use serde_json::{Value, json};

use crate::mesh::session;
use crate::record::{Session, State};
use crate::store::Presence;

/// The lane's presence saying `body`: tern's as a link keeps one, or
/// this machine's own where `machine` is `None`.
fn of(machine: Option<&str>, body: Value) -> Presence {
    Presence {
        session: "lane".to_owned(),
        body: body.into(),
        elsewhere: machine.map(str::to_owned),
        lives: true,
        unreachable_since: None,
    }
}

/// How skiff reads the lane saying `body` on `machine`.
fn read(machine: Option<&str>, body: Value) -> Session {
    session(&of(machine, body), "skiff").expect("a presence reads")
}

// The link reads a word as saying it ended only where its `ended`
// isn't null, so a reader that took a null for an end would list a
// living session as gone.
#[test]
fn a_word_whose_end_is_null_reads_by_its_state() {
    let living = json!({
        "session": "lane", "addresses": ["LANE01"], "at": "2026-12-13T10:17:42Z",
        "state": "idle", "ended": null,
    });
    assert_eq!(
        read(Some("tern"), living).state,
        State::Idle,
        "a null end is no end"
    );
}

// A link tells a park its node says ended as a last word naming when
// it ended and no state, so read by its state alone it would list an
// ended session as one running.
#[test]
fn another_machines_word_that_says_it_ended_reads_as_ended() {
    let ended = json!({
        "session": "lane", "addresses": ["LANE01"], "at": "2026-12-13T10:17:42Z",
        "ended": "2026-12-13T10:17:45Z",
    });
    assert_eq!(
        read(Some("tern"), ended).state,
        State::Ended,
        "an ended session runs nowhere"
    );
}

// A harness's last word of its own session says `ended` too, and a
// file of it may stand here a while after its process is gone.
#[test]
fn this_machines_word_that_says_it_ended_reads_as_ended() {
    let ended = json!({
        "session": "lane", "addresses": ["LANE01"], "at": "2026-12-13T10:17:42Z",
        "state": "idle", "ended": "2026-12-13T10:17:45Z",
    });
    assert_eq!(
        read(None, ended).state,
        State::Ended,
        "its last word is its end"
    );
}

// How many terminals are joined to an ended session's holder is not
// known, and the count dropping is what closes a window on it.
#[test]
fn an_ended_word_gives_no_count_of_who_joined_it() {
    let said = |ended: Value| {
        json!({
            "session": "lane", "addresses": ["LANE01"], "at": "2026-12-13T10:17:42Z",
            "heldAs": "5e551011", "joinedAs": {"joined": 2}, "ended": ended,
        })
    };
    let living = read(Some("tern"), said(Value::Null));
    assert_eq!(living.joined, Some(2), "a living one's count is read");
    let ended = read(Some("tern"), said(json!("2026-12-13T10:17:45Z")));
    assert_eq!(ended.joined, None, "an ended one's count was given");
}
