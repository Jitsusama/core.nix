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

/// Tern's session, which lists 7ARV2T, on a machine this node has
/// seen out of reach a second short of ten minutes, and whose mark
/// says twice as long, as a node that started again reads it.
fn seen_a_second_short() -> Presence {
    let seen = NOW - held_for() + 1_000;
    let body = json!({"addresses": ["7ARV2T"], "unreachableSeen": seen});
    let mut holder = presence("tern-1", Some("tern"), body);
    holder.unreachable_since = Some(NOW - 2 * UNREACHED_STILL_COUNTS);
    holder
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

// A worker's lane kept with a name before any session held it lists
// the name still once a session here comes to hold it. What that
// session answers is its own: it gave the lane nothing up, so its
// answer follows it to no worker.
#[test]
fn an_answer_follows_no_address_a_session_here_holds() {
    let holder = presence("here-1", None, json!({"addresses": ["7ARV2T"]}));
    assert!(
        !follows(&kept_with_the_name(holder)),
        "the session that lives here signed it, and kestrel's lane is another"
    );
}

// A session parked here holds its address as one living does: it is
// woken by what is sent to it, and its process runs no more.
#[test]
fn an_answer_follows_no_address_a_session_parked_here_holds() {
    let body = json!({"addresses": ["7ARV2T"], "state": "parked"});
    let mut parked = presence("here-1", None, body);
    parked.lives = false;
    assert!(
        !follows(&kept_with_the_name(parked)),
        "the session parked here holds the address, and kestrel's lane is another"
    );
}

// Nor where the session that holds the address lives on a third
// machine, whose presences this node holds.
#[test]
fn an_answer_follows_no_address_a_session_on_a_third_machine_holds() {
    let holder = presence("osprey-2", Some("osprey"), json!({"addresses": ["7ARV2T"]}));
    assert!(
        !follows(&kept_with_the_name(holder)),
        "osprey's session signed it, and kestrel's lane is another"
    );
}

// A session holds its address through its machine's first ten
// minutes out of reach, as it holds a name, whether kestrel's lane
// is kept with the address or only says it.
#[test]
fn an_answer_follows_no_address_held_on_a_machine_out_of_reach_under_ten_minutes() {
    let holder = presence("tern-1", Some("tern"), json!({"addresses": ["7ARV2T"]}));
    let cut_off = out_of_reach_for(holder, held_for() - 1);
    assert!(
        !follows(&kept_with_the_name(cut_off.clone())),
        "tern's session holds the address a millisecond short of ten minutes"
    );
    assert!(
        !follows(&only_said_there(cut_off)),
        "and where kestrel's lane only says it"
    );
}

// What every link shares of a reading is built anew the moment a
// holder's machine has been seen out of reach ten minutes, by what
// this node saw and not by the mark, which a node that starts again
// sets back to when its links dropped.
#[test]
fn a_holder_holds_until_this_node_has_seen_its_machine_out_of_reach_ten_minutes() {
    let reading = Reading::new(vec![lane(), asker(), seen_a_second_short()]);
    assert!(
        !follows(&read_at(&reading, NOW + 999)),
        "seen out of reach a millisecond short of ten minutes, it holds"
    );
    assert!(
        follows(&read_at(&reading, NOW + 1_000)),
        "and from the ten minutes on it holds no more, the reading unchanged"
    );
}

// The mark of a machine out of reach and what this node saw of it
// part where a node starts again: by the mark tern's session counts
// nowhere, so nothing but its hold keeps an answer from a lane that
// only says the address, until this node has seen ten minutes.
#[test]
fn an_answer_follows_no_address_a_worker_only_says_while_its_holder_holds() {
    let said = [Reached::said("lane-1", &json!({"addresses": ["7ARV2T"]}))];
    let at = |now: i64| {
        let sessions = [asker(), seen_a_second_short()];
        following(Lives::of(&sessions, "kestrel", true, now).hearing(&said))
    };
    assert!(
        !follows(&at(NOW)),
        "tern's session holds the address, though by the mark it counts nowhere"
    );
    assert!(
        follows(&at(NOW + 1_000)),
        "and holds it no more once seen out of reach ten minutes"
    );
}

// A stub another node told of a session on a third machine holds the
// address there, as that session's own presence would.
#[test]
fn an_answer_follows_no_address_a_stub_of_a_session_on_a_third_machine_lists() {
    let body = json!({"addresses": ["7ARV2T"], "relayedFrom": "tern"});
    let stub = presence("tern-1", Some("osprey"), body);
    assert!(
        !follows(&kept_with_the_name(stub)),
        "the session osprey told of holds the address on tern"
    );
}

// A reading that came up short says nothing of the session it left
// out, which may be the one that holds the address: no answer
// follows by it, to a lane kept with the address or to one that
// only says it.
#[test]
fn an_answer_follows_no_address_while_a_reading_may_have_left_its_holder_out() {
    let whole = Reading::new(vec![lane(), asker()]);
    assert!(
        follows(&read_at(&whole, NOW)),
        "a whole reading names no holder"
    );
    let mut short = Reading::new(vec![lane(), asker()]);
    short.whole = false;
    assert!(
        !follows(&read_at(&short, NOW)),
        "a reading that came up short may have left the holder out"
    );
    let mut unnamed = Reading::new(vec![asker()]);
    unnamed.whole = false;
    let said = [Reached::said("lane-1", &json!({"addresses": ["7ARV2T"]}))];
    let only_said = Lives::among(known(&unnamed, NOW), "kestrel", true).hearing(&said);
    assert!(
        !follows(&following(only_said)),
        "and so where kestrel's lane only says the address"
    );
}
