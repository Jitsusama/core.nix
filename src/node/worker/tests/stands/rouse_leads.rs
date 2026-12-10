//! Which sessions a room's node reads a leader's names and a
//! leader's word from, by how surely each still is what its
//! presence says: one that runs or parked on a machine in reach,
//! then one whose machine is out of reach, then one that ended. A
//! seat's leader goes by the names of the nearest that holds the
//! name the seat says, and of two sessions that list one address
//! the word of who leads it is the nearer one's.

use serde_json::{Value, json};

use super::super::{message, presence};
use super::rouse::{hold_of, lands, line, looked, woken_for};
use super::rouse_home::{ITS, grouped_room, led_room, wakes_none};
use crate::node::Shared;
use crate::store::Store as _;
use crate::store::memory::Memory;

/// Has session `id` present on wren as `said`, wren go out of reach
/// a minute ago, and the node judge its sessions.
fn out_of_reach(shared: &Shared<Memory>, id: &str, said: Value) {
    shared.store.start_elsewhere(id, "wren", said);
    let since = jiff::Timestamp::now().as_millisecond() - 60_000;
    (shared.store.mark_unreachable(id, "wren", since, None)).expect("a memory store keeps");
    shared.read_sessions();
}

/// News 7WRKR1 puts to the seat's address, sent a minute ago and
/// `after` milliseconds.
fn news(after: i64) -> Value {
    let sent = jiff::Timestamp::now().as_millisecond() - 60_000;
    message(sent + after, &["@3WRKR5"], "fyi")
}

// Our council on the change that let an ended session lend no name
// (000119, 10 December 2026): every leader the cases held ran, so
// nothing held that one that parked still lends its names, which
// is the common shape on a room: a leader asks its group and parks
// to wait for the answers. A leader that parked, on another
// machine or on this one, goes by each name it lists; one whose
// park says it ended goes by none, until it stands again.
#[tokio::test]
async fn a_leader_that_parked_lends_its_other_names_and_one_whose_park_ended_lends_none() {
    for here in [false, true] {
        let room = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = led_room(room.path(), Some("alt002")).await;
        let (_, wake, _) = hold_of(&shared);
        let lays = |ended: bool| {
            let mut said = presence("0a11", "7WRKR1");
            said["addresses"] = json!(["7WRKR1", "ALT002"]);
            said["state"] = json!("parked");
            if ended {
                said["ended"] = json!("2026-11-24T07:05:00Z");
            }
            if here {
                shared.store.start_here("0a11", said, false);
            } else {
                shared.store.start_elsewhere("0a11", "tern", said);
            }
            shared.read_sessions();
        };
        lays(true);
        let asked = line(1, ITS, "question");
        wakes_none(&shared, std::slice::from_ref(&asked)).await;
        lays(false);
        looked(&shared).await;
        assert_eq!(
            woken_for(&wake).as_deref(),
            asked["id"].as_str(),
            "its parked leader's question, the leader on this machine: {here}"
        );
    }
}

// The same council: a leader's last question to its group is judged
// after word of its end, as its news is, and an ended session goes
// by no name. So a seat that names its ended leader by another of
// its names sleeps on that question: the price of lending no name
// of a session whose address another may take up. It is woken
// still where the question is sent under the name the seat says.
#[tokio::test]
async fn a_leader_that_ended_goes_by_no_other_name_for_its_last_question() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_room(room.path(), Some("alt002")).await;
    let (_, wake, _) = hold_of(&shared);
    let mut ended = presence("0a11", "7WRKR1");
    ended["addresses"] = json!(["7WRKR1", "ALT002"]);
    shared.store.start_here("0a11", ended, false);
    shared.read_sessions();
    wakes_none(&shared, &[line(1, ITS, "question")]).await;
    let mut asked = line(2, ITS, "question");
    asked["from"] = json!("ALT002");
    let asked = lands(&shared, &asked).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "a question under the name the seat says leads it"
    );
}

// The tests' other keeper's row on the change that ranked a
// leader's word: of two sessions that ended listing one address,
// each naming a leader, the word read is that of the one the node
// reads last, the greater id, as of two that stand.
#[tokio::test]
async fn news_of_one_of_two_ended_sessions_that_each_named_a_leader_is_the_leaders_the_later_named()
{
    for (first, later, wakes) in [("OTHER1", "3WRKR5", true), ("3WRKR5", "OTHER1", false)] {
        let room = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_room(room.path()).await;
        let (_, wake, _) = hold_of(&shared);
        for (id, leader) in [("0a11", first), ("0b22", later)] {
            let mut led = presence(id, "7WRKR1");
            led["orchestratedBy"] = json!(leader);
            shared.store.start_here(id, led, false);
        }
        shared.read_sessions();
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            wakes.then_some(told),
            "news where the later of the two ended ones said {later} led it"
        );
    }
}

// The same council: a session whose machine went out of reach may
// run there still, and a dropped link puts no seat to sleep on a
// question that landed already. Where no session in reach goes by
// the name a seat says leads it, one out of reach that does lends
// each name it lists.
#[tokio::test]
async fn a_leader_out_of_reach_lends_its_other_names_where_none_in_reach_goes_by_the_one_said() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = led_room(room.path(), Some("alt002")).await;
    let (_, wake, _) = hold_of(&shared);
    let mut far = presence("0a11", "7WRKR1");
    far["addresses"] = json!(["7WRKR1", "ALT002"]);
    out_of_reach(&shared, "0a11", far);
    let asked = lands(&shared, &line(1, ITS, "question")).await;
    assert_eq!(
        woken_for(&wake),
        Some(asked),
        "led by another address of a leader out of reach"
    );
}

// And what a session out of reach says of who leads it is read
// over the word of one that ended listing its address, whichever
// the node reads first: the ended one left the address.
#[tokio::test]
async fn news_of_a_session_out_of_reach_is_its_leaders_though_an_ended_one_beside_it_named_another()
{
    for ended_as in ["0e99", "0011"] {
        let room = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_room(room.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut ended = presence(ended_as, "7WRKR1");
        ended["orchestratedBy"] = json!("OTHER1");
        shared.store.start_here(ended_as, ended, false);
        let mut led = presence("0a11", "7WRKR1");
        led["orchestratedBy"] = json!("3WRKR5");
        out_of_reach(&shared, "0a11", led);
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news of the session out of reach, read beside the ended {ended_as}"
        );
    }
}

// Our council on the change that ranked a leader's word (000121, 10
// December 2026): each case laid two sessions at one address, so
// the second was weighed against the first and nothing read the
// rank kept beside a word that had replaced another. An address
// used again across boots leaves more than one ended session
// round the one that stands: read before it and after it, each
// naming another, they leave its word of who leads it standing.
#[tokio::test]
async fn news_of_a_session_is_its_leaders_though_ended_ones_read_before_and_after_it_named_another()
{
    let room = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = grouped_room(room.path()).await;
    let (_, wake, _) = hold_of(&shared);
    for ended_as in ["0011", "0e99"] {
        let mut ended = presence(ended_as, "7WRKR1");
        ended["orchestratedBy"] = json!("OTHER1");
        shared.store.start_here(ended_as, ended, false);
    }
    let mut led = presence("0a11", "7WRKR1");
    led["orchestratedBy"] = json!("3WRKR5");
    shared.store.start_elsewhere("0a11", "tern", led);
    shared.read_sessions();
    let told = lands(&shared, &news(0)).await;
    assert_eq!(
        woken_for(&wake),
        Some(told),
        "news of the session that stands between two that ended"
    );
}

// The same council: every session that stood in those cases ran,
// and a worker that sends its news and parks is an ordinary sender
// on a room. A session that parked stands as one that runs does:
// its word is read over that of one that ended listing its
// address, whichever the node reads first.
#[tokio::test]
async fn news_of_a_session_that_parked_is_its_leaders_though_an_ended_one_beside_it_named_another()
{
    for ended_as in ["0e99", "0011"] {
        let room = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = grouped_room(room.path()).await;
        let (_, wake, _) = hold_of(&shared);
        let mut ended = presence(ended_as, "7WRKR1");
        ended["orchestratedBy"] = json!("OTHER1");
        shared.store.start_here(ended_as, ended, false);
        let mut led = presence("0a11", "7WRKR1");
        led["orchestratedBy"] = json!("3WRKR5");
        led["state"] = json!("parked");
        shared.store.start_elsewhere("0a11", "tern", led);
        shared.read_sessions();
        let told = lands(&shared, &news(0)).await;
        assert_eq!(
            woken_for(&wake),
            Some(told),
            "news of the session that parked, read beside the ended {ended_as}"
        );
    }
}
