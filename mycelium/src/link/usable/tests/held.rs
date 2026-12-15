//! The tests of whom an answer follows where a session elsewhere
//! lists the address that signed it, and holds it or doesn't.

use super::*;
use crate::link::millis;
use crate::link::presence::heard::names::HOLDS_NAMES_OUT_OF_REACH;

/// How long a session holds its names through its machine being
/// out of reach, in milliseconds.
fn held_for() -> i64 {
    millis(HOLDS_NAMES_OUT_OF_REACH)
}

/// `presence`, of a machine this node has seen out of reach for
/// `seen` milliseconds, by its mark and by what this node saw.
fn out_of_reach_for(mut presence: Presence, seen: i64) -> Presence {
    let mut body = (*presence.body).clone();
    body["unreachableSince"] = json!(NOW - seen);
    presence.body = Arc::new(body);
    presence.unreachable_since = Some(NOW - seen);
    presence
}

/// `presence`, of a machine this node has seen out of reach as long
/// as a session there holds no name any more.
fn long_out_of_reach(presence: Presence) -> Presence {
    out_of_reach_for(presence, held_for())
}

/// Kestrel's lane, kept with 7ARV2T.
fn lane() -> Presence {
    presence("lane-1", Some("kestrel"), json!({"addresses": ["7ARV2T"]}))
}

/// Osprey's session, which asked what 7ARV2T answers.
fn asker() -> Presence {
    presence("osprey-1", Some("osprey"), json!({"addresses": ["16V6F4"]}))
}

/// Where the sessions live as a link to kestrel judges them, one that
/// reached it as a worker: kestrel's lane is kept with 7ARV2T,
/// osprey's session asked, and `other` lists what it lists.
fn kept_with_the_name(other: Presence) -> Lives {
    following(Lives::of(&[lane(), asker(), other], "kestrel", true, NOW))
}

/// Where the sessions live as that link judges them where kestrel's
/// lane only says it is reached by 7ARV2T, and is kept without it or
/// not at all, and `other` lists what it lists.
fn only_said_there(other: Presence) -> Lives {
    let said = [Reached::said("lane-1", &json!({"addresses": ["7ARV2T"]}))];
    following(Lives::of(&[asker(), other], "kestrel", true, NOW).hearing(&said))
}

/// Where the sessions of `reading` live at `now`, as that link judges
/// them by what is built of a reading and shared.
fn read_at(reading: &Reading, now: i64) -> Lives {
    following(Lives::among(known(reading, now), "kestrel", true))
}

/// Whether `lives` has the answer 7ARV2T gave osprey's session go to
/// kestrel, where nothing but its sender's address could send it.
fn follows(lives: &Lives) -> bool {
    let goes = lives.use_for(&answer(), |_| Some(json!({"from": "16V6F4"})));
    let alone = for_its_sender_alone(lives, &answer(), Some("16V6F4"));
    assert_eq!(goes, alone, "it goes there for its sender or not at all");
    goes
}

// A session that ended here and came to live on kestrel left its row
// here, which holds its address no longer: its answer follows it.
#[test]
fn an_answer_follows_an_address_the_session_that_ended_here_went_by() {
    let mut ended = presence("here-1", None, json!({"addresses": ["7ARV2T"]}));
    ended.lives = false;
    assert!(
        follows(&kept_with_the_name(ended)),
        "a row of one that lives here no more holds no address"
    );
}

// A session carried to kestrel from a machine that was stopped before
// it said the session ended is listed there for good, and that row
// keeps kestrel's word of it from being kept. A machine out of reach
// ten minutes holds no name, so the answer follows kestrel's word.
#[test]
fn an_answer_follows_its_own_session_from_a_machine_long_out_of_reach() {
    let left = presence("lane-1", Some("tern"), json!({"addresses": ["7ARV2T"]}));
    assert!(
        follows(&only_said_there(long_out_of_reach(left))),
        "the row tern left holds the address no longer"
    );
}

// The same rule lets a lane be kept with a name whose holder's
// machine is ten minutes out of reach, and what is signed with the
// name goes with it from then: the holder's own answers of the hour
// before among them, which nothing tells from the lane's.
#[test]
fn an_answer_follows_an_address_a_session_long_out_of_reach_went_by() {
    let holder = presence("tern-1", Some("tern"), json!({"addresses": ["7ARV2T"]}));
    assert!(
        follows(&kept_with_the_name(long_out_of_reach(holder))),
        "tern's session holds no name against kestrel's lane by now"
    );
}

// A session another machine says has ended holds no address either,
// though its row is kept and lists one.
#[test]
fn an_answer_follows_an_address_a_session_that_ended_elsewhere_went_by() {
    let body = json!({"addresses": ["7ARV2T"], "ended": NOW - 1_000});
    let ended = presence("osprey-2", Some("osprey"), body);
    assert!(
        follows(&kept_with_the_name(ended)),
        "osprey's session says it ended, and holds nothing"
    );
}

// A stub another node told of a session on kestrel is kestrel's
// session, held under the node that told of it: it holds the address
// on kestrel, where the answer goes.
#[test]
fn an_answer_follows_an_address_a_stub_of_the_workers_own_session_lists() {
    let body = json!({"addresses": ["7ARV2T"], "relayedFrom": "kestrel"});
    let stub = presence("lane-2", Some("osprey"), body);
    assert!(
        follows(&kept_with_the_name(stub)),
        "the session osprey told of lives on kestrel"
    );
}

// A session holds the addresses its presence is judged by, as it
// holds names: the first it lists, its own and the newest of the
// rest, sixty-four at the most. One it lists past those is no name
// of its that a worker's word is held against, and holds nothing.
#[test]
fn an_answer_follows_an_address_a_session_lists_past_those_it_is_judged_by() {
    let mut listed = vec!["16V6F5".to_owned(), "7ARV2T".to_owned()];
    listed.extend((0..64).map(|at| format!("B{at:05}")));
    let wide = presence("here-1", None, json!({"addresses": listed}));
    assert!(
        follows(&kept_with_the_name(wide)),
        "the second of sixty-six is judged by nothing, and holds nothing"
    );
}

// A file read as no presence leaves a reading whole and its session
// read as none, which holds no name and so no address: one such
// file would otherwise keep every answer from following for as long
// as it lies there.
#[test]
fn an_answer_follows_where_a_reading_read_a_file_as_no_presence() {
    let mut left_out = Reading::new(vec![lane(), asker()]);
    left_out.left_out = true;
    assert!(
        follows(&read_at(&left_out, NOW)),
        "a session read as none holds nothing"
    );
}
