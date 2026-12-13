//! Which sessions a lane sprouted beside shows as its own, by what
//! each presence says of itself: one busy by its flag is counted as
//! any that lives is, one parked is passed over wherever it is
//! listed and whatever its flag says, and one out of reach proves no
//! lane and is counted beside none.

use super::beside::skiff_beside_machines;
use super::ended::{asks_socket, sprout_on_tern, sprouted_as};
use super::*;

/// What a cell that sprouts a lane on tern is answered where tern's
/// link tells `sessions` in the lane's hold, each by its address and
/// the words its presence says beside the hold's. The store here
/// lists its sessions by their ids, each `lane-` and its address, so
/// they are read in their addresses' order, however they are laid.
pub(super) async fn answered_saying(sessions: &[(&str, Value)]) -> Value {
    answered_past(sessions, &[]).await
}

/// As [`answered_saying`], where tern's link has since marked each
/// of `gone` out of reach, as a link that drops leaves the sessions
/// it carried.
async fn answered_past(sessions: &[(&str, Value)], gone: &[&str]) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _given, _book) = skiff_beside_machines(dir.path());
    let _ends = machine.asks.ending_as("tern", "7a7a7a7a", None);
    for (address, says) in sessions {
        let session = format!("lane-{address}");
        let mut said = presence(&session, address);
        said[crate::mesh::HELD_AS] = json!("7a7a7a7a");
        for (word, value) in says.as_object().expect("words by their names") {
            said[word] = value.clone();
        }
        machine.store.start_elsewhere(&session, "tern", said);
    }
    for address in gone {
        machine
            .store
            .mark_unreachable(&format!("lane-{address}"), "tern", 1, None, i64::MAX)
            .expect("a memory store keeps");
    }
    machine.read_sessions();
    asks_socket(&machine, &sprout_on_tern()).await
}

/// A presence's words for a session busy by its flag, its state a
/// word that is neither `busy` nor `parked`, as a harness says one at
/// work.
fn busy_by_its_flag() -> Value {
    json!({"busy": true, "state": "working"})
}

// A keeper's row of 10 December 2026: the cases beside lay a busy
// session by its state's word alone, and a presence says busy by a
// flag too, whatever its state. One so said, alone in the lane's
// hold, is answered as any one alone is. This holds that it is
// counted, not how it is read: one read idle is answered the same.
#[tokio::test]
async fn a_sprout_beside_is_answered_the_address_of_a_session_busy_by_its_flag_alone() {
    assert_eq!(
        answered_saying(&[("F7A7A7", busy_by_its_flag())]).await,
        sprouted_as(Some("F7A7A7")),
        "the address of the session its flag says busy"
    );
}

// The same row: a count by the state's word, busy or idle, would
// pass over the one whose state is neither and answer the idle
// one's address. Both are counted, so neither is answered, whether
// the flag's one is listed before the idle one or after it.
#[tokio::test]
async fn a_sprout_beside_is_answered_no_address_where_one_busy_by_its_flag_and_one_idle_say_its_hold()
 {
    for flagged in ["F7A7A7", "Z7A7A7"] {
        assert_eq!(
            answered_saying(&[
                (flagged, busy_by_its_flag()),
                ("I7A7A7", json!({"state": "idle"})),
            ])
            .await,
            sprouted_as(None),
            "neither address, the flag's one being {flagged}"
        );
    }
}

// The same row: the case beside names its parked session after the
// idle one, so an answer that took whichever is listed first would
// pass it. Listed before the idle one, the parked one is passed over
// still.
#[tokio::test]
async fn a_sprout_beside_is_answered_its_address_though_a_parked_session_is_listed_before_it() {
    assert_eq!(
        answered_saying(&[
            ("A7A7A7", json!({"state": "parked"})),
            ("I7A7A7", json!({"state": "idle"})),
        ])
        .await,
        sprouted_as(Some("I7A7A7")),
        "the idle session's address, the parked one before it passed over"
    );
}

// A stand-in keeper's row on the cases above: none parts a busy
// reading from another by what is answered. This one does: a
// presence that says parked is read as ended though its flag says
// busy still, so it isn't counted beside the lane's own. Were the
// flag believed over the state, two would be counted and none
// answered.
#[tokio::test]
async fn a_sprout_beside_is_answered_its_address_though_a_parked_session_says_busy_by_its_flag() {
    assert_eq!(
        answered_saying(&[
            ("A7A7A7", json!({"busy": true, "state": "parked"})),
            ("I7A7A7", json!({"state": "idle"})),
        ])
        .await,
        sprouted_as(Some("I7A7A7")),
        "the idle session's address, the parked one's flag believed by nothing"
    );
}

// A stand-in keeper's row on the cases above: each lays its parked
// session on one side of the idle one. With one on each side, the
// idle one is neither the first listed nor the last, and it is
// answered still.
#[tokio::test]
async fn a_sprout_beside_is_answered_its_address_with_a_parked_session_on_each_side_of_it() {
    assert_eq!(
        answered_saying(&[
            ("A7A7A7", json!({"state": "parked"})),
            ("I7A7A7", json!({"state": "idle"})),
            ("Z7A7A7", json!({"state": "parked"})),
        ])
        .await,
        sprouted_as(Some("I7A7A7")),
        "the idle session's address, a parked one before it and one after"
    );
}

// A row of this head's writer on the same cases: none held a session
// out of reach. One a link marked so when it dropped says idle still
// in its own words, and lives; it is counted beside no lane's own,
// so the idle one within reach is answered. Were it counted, two
// would be and none answered.
#[tokio::test]
async fn a_sprout_beside_is_answered_its_address_though_a_session_out_of_reach_says_its_hold() {
    for gone in ["A7A7A7", "Z7A7A7"] {
        assert_eq!(
            answered_past(
                &[
                    (gone, json!({"state": "idle"})),
                    ("I7A7A7", json!({"state": "idle"})),
                ],
                &[gone],
            )
            .await,
            sprouted_as(Some("I7A7A7")),
            "the address of the one within reach, {gone} being out of it"
        );
    }
}

// The same row: one out of reach, alone in the lane's hold, proves
// no lane that lives, so its asker waits its five minutes and is
// refused as where no session is present at all.
#[tokio::test(start_paused = true)]
async fn a_sprout_beside_is_refused_where_its_holds_one_session_is_out_of_reach() {
    let began = tokio::time::Instant::now();
    let answered = answered_past(&[("T7A7A7", json!({"state": "idle"}))], &["T7A7A7"]).await;
    assert_eq!(
        answered,
        json!({"Err": "it started on tern as 7a7a7a7a, but no session of it was present \
                        within 300 seconds: it may yet be, so asking again under its name \
                        waits again, and `mycelium holds 7a7a7a7a end` ends it"}),
        "refused as where none is present, and no sooner"
    );
    assert_eq!(
        began.elapsed(),
        Duration::from_secs(300),
        "having waited its whole time for one that lives"
    );
}
