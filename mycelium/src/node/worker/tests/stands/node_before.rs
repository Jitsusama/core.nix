//! A session the node before this one left in a hold that still
//! runs a program: counted as this node starts, taken up and judged
//! not presenting inside a minute of that start where nothing
//! presents in its hold, and nothing to this node where its session
//! comes back before that.

use std::fs;
use std::time::Duration;

use serde_json::{Value, json};

use super::super::presence;
use super::kept::{parks, rests};
use super::unsaid::{booked, hangs_up};
use super::{connects, says};
use crate::group::Group;
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::Store as _;
use crate::store::memory::Memory;

/// What the node of `shared` told of a session not presenting or
/// let go: the group each finding went to.
fn told(shared: &Shared<Memory>) -> Vec<String> {
    let words = ["not presenting", "hung up at"];
    let mut told = Vec::new();
    for id in &shared.store.message_ids(0) {
        let body = shared.store.message(id);
        let Some(said) = body.and_then(|body| crate::mesh::message(&body)) else {
            continue;
        };
        if words.iter().any(|one| said.text.contains(one)) {
            let to: Vec<&str> = said.groups.iter().map(Group::as_str).collect();
            told.push(to.join(" "));
        }
    }
    told.sort();
    told
}

/// Why the store of `shared` says `session` is stuck, where it says
/// so.
fn stuck(shared: &Shared<Memory>, session: &str) -> Value {
    let reading = shared.store.reading();
    (reading.stuck.iter())
        .find(|(of, _)| of.as_str() == session)
        .map_or(Value::Null, |(_, stuck)| stuck["why"].clone())
}

/// Whether the store of `shared` holds a presence of `session` that
/// lives, as one this node presents does.
fn lives(shared: &Shared<Memory>, session: &str) -> bool {
    let own = (shared.store.presences().into_iter()).find(|one| one.session == session);
    own.is_some_and(|one| one.lives)
}

/// Lets `seconds` pass on the node's clock, each timer that comes
/// due within them run in its turn.
async fn passes(seconds: u64) {
    // No time of the machine's passes: the clock is paused, and a
    // sleep on it steps from timer to timer where a jump would not.
    tokio::time::sleep(Duration::from_secs(seconds)).await;
}

/// Has session 05f6 present in hold 5e551011 to the node before
/// this one, and that node end with the session still connected.
fn connected_before(shared: &Shared<Memory>) {
    let before = Holdings::default();
    let answer = connects(shared, &before, Some(500)).be(presence("05f6", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    shared.store.start_node_again();
}

/// Has session 05f6 present in hold 5e551011 to the node before
/// this one and hang up while that hold lives, and that node end
/// before it judged the close. The node before runs on a thread
/// that has no clock of this test's, so the look it would time for
/// its own judgement is armed nowhere and judges nothing here.
pub(super) fn closed_before(shared: &Shared<Memory>, lead: Option<&str>) {
    std::thread::scope(|scope| {
        let before = scope.spawn(|| hangs_up(shared, &Holdings::default(), lead));
        before.join().expect("the node before saw the close");
    });
    shared.store.start_node_again();
}

/// Lays in the store of `shared` a presence of `session`, of this
/// machine's, as a node that ended in this boot kept it for the
/// hold `held`, with `more` said over that.
fn left(shared: &Shared<Memory>, session: &str, held: &str, more: &[(&str, Value)]) {
    let mut said = presence(
        session,
        &format!("LEFT{}", &session[..2]).to_ascii_uppercase(),
    );
    let wake = shared.held.join(format!("{held}.wake"));
    said["wake"] = json!(wake.to_str().expect("a path in plain words"));
    said["byNode"] = json!(true);
    said["owner"] = json!({"pid": 1, "bootId": crate::store::folders::boot_id()});
    for (field, value) in more {
        said[*field] = value.clone();
    }
    shared.store.start_here(session, said, false);
}

// On 16 December 2026 a session's connection closed with its hold's
// program standing at a pipe nobody wrote, and 46 seconds later the
// machine's node began again for a new build, a second and a half
// after the judgement was due and unmade: the close was kept in the
// memory of the node that saw it alone, so the stall ran 110 seconds
// and nobody heard. A node that starts counts the presence the one
// before kept for a hold that still runs a program from its own
// first look, and takes it up where nothing presents: the session
// is judged inside a minute of the node's start, its record says
// so, and its web is told once.
#[tokio::test(start_paused = true)]
async fn a_close_the_node_before_saw_is_judged_inside_a_minute_of_this_nodes_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    booked(&shared);
    closed_before(&shared, Some("lead01"));
    let after = Holdings::default();
    after.let_go_ended(&shared);
    passes(44).await;
    let early = told(&shared);
    assert!(early.is_empty(), "a start has 45 s to present: {early:?}");
    assert_eq!(stuck(&shared, "05f6"), Value::Null, "and nothing is said");

    passes(2).await;
    assert_eq!(
        stuck(&shared, "05f6"),
        "not-presenting",
        "the node that started forgot the close: its record says nothing 46 s on"
    );
    let said = told(&shared);
    for cell in ["peer.lead01", "peer.oar001", "peer.own001"] {
        assert!(
            said.iter().any(|to| to == cell),
            "{cell} is told inside a minute of the node's start: {said:?}"
        );
    }
    assert!(lives(&shared, "05f6"), "and it stands, as one that closed");

    passes(600).await;
    after.let_go_ended(&shared);
    assert_eq!(told(&shared).len(), said.len(), "each is told once");
    assert!(lives(&shared, "05f6"), "the judgement ends nothing");
}

// The node before saw no close at all where the session was still
// connected as it ended. A session whose program then never comes
// back to the node that started, its hold running on, was held by
// no connection and counted by nothing. It is taken up the same
// way, by what the node before wrote of it alone: a presence the
// node kept as its own, of this boot, that says no end and no park,
// for a hold that lies here and runs. And what the node before left
// is looked for as this node starts, and not after.
#[tokio::test(start_paused = true)]
async fn a_session_connected_as_the_node_before_ended_is_judged_where_it_never_comes_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    booked(&shared);
    connected_before(&shared);
    left(&shared, "0aa1", "5e551011", &[("byNode", Value::Null)]);
    left(
        &shared,
        "0bb2",
        "5e551011",
        &[("ended", json!("2026-12-16T11:00:00Z"))],
    );
    left(&shared, "0cc3", "5e551011", &[("state", json!("parked"))]);
    left(&shared, "0dd4", "0ff0ff00", &[]);
    if crate::store::folders::boot_id().is_some() {
        let earlier = json!({"pid": 1, "bootId": "an-earlier-boot"});
        left(&shared, "0ee5", "5e551011", &[("owner", earlier)]);
    }
    let after = Holdings::default();
    after.let_go_ended(&shared);
    left(&shared, "0ff6", "5e551011", &[]);
    after.let_go_ended(&shared);

    passes(46).await;
    assert_eq!(
        stuck(&shared, "05f6"),
        "not-presenting",
        "nothing held the session the node before left connected: nothing is said 46 s on"
    );
    assert!(
        told(&shared).iter().any(|to| to == "peer.oar001"),
        "and the starter of its hold is told"
    );
    for (session, why) in [
        ("0aa1", "one no node kept as its own"),
        ("0bb2", "one that said its end"),
        ("0cc3", "a park no mark names"),
        ("0dd4", "one whose hold lies here no more"),
        ("0ee5", "one of an earlier boot"),
        ("0ff6", "one laid after the node started"),
    ] {
        assert!(!lives(&shared, session), "{why} is not taken up");
        assert_eq!(stuck(&shared, session), Value::Null, "nor judged: {why}");
    }
}

// A node begins again under every session of its machine, and each
// comes back to it within seconds. Until one does the node that
// started writes nothing of it, so it reads as it did, ended, and
// the lines it is owed wait on it as they did. Where its session
// presents inside the wait, or another does in its hold, before
// this node's first look or after, nothing is taken up or judged
// and nobody is told.
#[tokio::test(start_paused = true)]
async fn what_presents_in_a_hold_inside_the_wait_draws_nothing() {
    for way in ["its own after", "another before", "another after"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = super::super::reads::worker_machine(dir.path(), None);
        booked(&shared);
        connected_before(&shared);
        let after = Holdings::default();
        let said = says("left by the node before this one, stands again");
        let presents = |session: &str, address: &str| {
            let answer = connects(&shared, &after, Some(500)).be(presence(session, address));
            assert!(answer.is_ok(), "{session} presents, {way}: {answer:?}");
        };
        if way == "another before" {
            presents("06a7", "4WRKR6");
        }
        after.let_go_ended(&shared);
        assert!(!lives(&shared, "05f6"), "nothing is written of it, {way}");
        passes(10).await;
        match way {
            "its own after" => presents("05f6", "3WRKR5"),
            "another after" => presents("06a7", "4WRKR6"),
            _ => {}
        }
        passes(600).await;
        after.let_go_ended(&shared);
        assert_eq!(told(&shared), Vec::<String>::new(), "nobody is told, {way}");
        assert_eq!(
            stuck(&shared, "05f6"),
            Value::Null,
            "nothing is said, {way}"
        );
        let own = way == "its own after";
        assert_eq!(lives(&shared, "05f6"), own, "it is as it presented, {way}");
        assert_eq!(
            says("left by the node before this one, stands again"),
            said,
            "and none is taken up, {way}"
        );
    }
}

// The word is taken back as it is for a close the node saw: at once
// as the session presents in its hold, or another does, with no
// look, and at the look made as that hold parks or ends. The node
// never saw this session hang up, so of one let go so it tells
// nobody a time it hung up at.
#[tokio::test(start_paused = true)]
async fn the_word_of_one_taken_up_is_taken_back_as_its_hold_presents_parks_or_ends() {
    for way in ["presents", "presents another", "parks", "ends"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = super::super::reads::worker_machine(dir.path(), None);
        let hold = shared.held.join("5e551011.json");
        booked(&shared);
        connected_before(&shared);
        let after = Holdings::default();
        after.let_go_ended(&shared);
        passes(46).await;
        assert_eq!(
            stuck(&shared, "05f6"),
            "not-presenting",
            "the node that started judged nothing, so no word is there to take back"
        );
        let judged = told(&shared);

        match way {
            "presents" => {
                let back = connects(&shared, &after, Some(500));
                let answer = back.be(presence("05f6", "3WRKR5"));
                assert!(answer.is_ok(), "it presents again: {answer:?}");
            }
            "presents another" => {
                let other = connects(&shared, &after, Some(500));
                let answer = other.be(presence("06a7", "4WRKR6"));
                assert!(answer.is_ok(), "another presents there: {answer:?}");
            }
            "parks" => {
                rests(&hold, true);
                after.let_go_ended(&shared);
            }
            _ => {
                fs::remove_file(&hold).expect("the hold's record is taken away");
                after.let_go_ended(&shared);
            }
        }
        assert_eq!(
            stuck(&shared, "05f6"),
            Value::Null,
            "the word goes as its hold {way}"
        );
        assert_eq!(
            lives(&shared, "05f6"),
            way == "presents",
            "and its presence stands only where it presents: its hold {way}"
        );
        assert_eq!(told(&shared), judged, "nobody is told more: its hold {way}");
    }
}

// A presence whose writer has not ended yet is another's still: the
// node before, on its way out. And a reading that came up short
// says nothing of what it left out. Either is looked at again at
// the node's next look, and the wait is counted from the look that
// first reads the presence as one left.
#[tokio::test(start_paused = true)]
async fn one_whose_writer_still_ends_or_that_went_unread_is_counted_from_a_later_look() {
    for unread in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = super::super::reads::worker_machine(dir.path(), None);
        booked(&shared);
        connected_before(&shared);
        let own = (shared.store.presences().into_iter()).find(|one| one.session == "05f6");
        let body = Value::clone(&own.expect("the node before kept it").body);
        if unread {
            shared.store.refuse_presences(&["05f6"]);
        } else {
            shared.store.start_here("05f6", body.clone(), true);
        }
        let after = Holdings::default();
        after.let_go_ended(&shared);
        if unread {
            shared.store.refuse_presences(&[]);
        } else {
            shared.store.start_here("05f6", body, false);
        }
        passes(30).await;
        after.let_go_ended(&shared);
        passes(44).await;
        assert_eq!(stuck(&shared, "05f6"), Value::Null, "counted from then");
        passes(2).await;
        assert_eq!(stuck(&shared, "05f6"), "not-presenting", "and judged");
    }
}

// A parked session's presence is taken up by the mark the node
// before made beside its hold, and that node's close of it went
// with its memory: woken under the node that started, by a line
// sent it or a key in its window, a program that stood at a
// question was counted by nothing. Its count begins at the look
// that first finds its hold woken, as it does under the node that
// saw it park.
#[tokio::test(start_paused = true)]
async fn a_park_the_node_before_kept_is_judged_once_woken_where_nothing_presents() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let hold = shared.held.join("5e551011.json");
    booked(&shared);
    parks(&shared, &Holdings::default(), &hold);
    shared.store.start_node_again();
    let after = Holdings::default();
    after.let_go_ended(&shared);
    passes(600).await;
    after.let_go_ended(&shared);
    assert_eq!(stuck(&shared, "05f6"), Value::Null, "parked, it waits");

    rests(&hold, false);
    after.let_go_ended(&shared);
    passes(44).await;
    assert_eq!(stuck(&shared, "05f6"), Value::Null, "woken, it has 45 s");
    passes(2).await;
    assert_eq!(
        stuck(&shared, "05f6"),
        "not-presenting",
        "the node that started kept no close of the park: nothing is said 46 s past its waking"
    );
    assert!(
        told(&shared).iter().any(|to| to == "peer.oar001"),
        "and the starter of its hold is told"
    );
}
