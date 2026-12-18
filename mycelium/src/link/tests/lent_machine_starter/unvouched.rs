//! What bears out no starter, and what lays no list: held as they
//! stood before a starter's own machine vouched for a lent machine's
//! word, and as they stand with it.

use super::vouched::{HELD, far_said, hears_kestrel, kestrel_lists, lane_started, listed};
use super::*;

/// The starter `skiff` keeps of tern's lane once tern has said it,
/// with the rows `skiff` held before and `living` as tern's sessions.
async fn kept_of_the_lane(skiff: &Memory, living: &[&str], rows: usize) -> Value {
    let (_skiff_end, _far_reading, mut far_writing) = hears_tern_lent(skiff);
    tern_says(&mut far_writing, living, &[lane_started()]).await;
    until(skiff, |store| store.presences().len() == rows + 1).await;
    starter_kept(skiff, "lane")
}

// A list bears out the one hold it names on the one machine it names:
// the starter's machine listing another of the lent machine's holds,
// or this hold on another machine, leaves the word unkept.
#[tokio::test]
async fn a_list_of_another_hold_or_another_machine_bears_out_no_starter() {
    let skiff = Memory::default();
    let others = json!([
        {"machine": "tern", "held": "bb000009"},
        {"machine": "wren", "held": HELD},
    ]);
    kestrel_lists(&skiff, &others);

    assert_eq!(
        kept_of_the_lane(&skiff, &["lane"], 1).await,
        Value::Null,
        "kestrel lists neither tern's hold of the lane"
    );
}

// A lent machine bears out no word of its own: a row it sent that
// goes by the address and lists its own hold is its word again, and
// the address shows on another machine.
#[tokio::test]
async fn a_list_the_lent_machine_sent_itself_bears_out_no_starter() {
    let skiff = Memory::default();
    kestrel_shows_the_address(&skiff);
    let own = json!({"session": "own", "addresses": ["OAR001"], "groups": [],
                     "startedOnAs": [{"machine": "tern", "held": HELD}]});
    skiff
        .put_presence("own", "tern", &own)
        .expect("tern's presence is kept");

    assert_eq!(
        kept_of_the_lane(&skiff, &["lane", "own"], 2).await,
        Value::Null,
        "tern's own row lists the hold, and kestrel shows the address"
    );
}

// A session of this machine's own is named by no lent machine,
// whatever another machine that goes by its address lists: it would
// be told of a lane this machine's book never counted for it.
#[tokio::test]
async fn a_starter_this_machine_shows_is_borne_out_by_no_list() {
    let skiff = Memory::default();
    skiff.start_here(
        "home",
        json!({"session": "home", "addresses": ["OAR001"], "groups": []}),
        true,
    );
    kestrel_lists(&skiff, &json!([{"machine": "tern", "held": HELD}]));

    assert_eq!(
        kept_of_the_lane(&skiff, &["lane"], 2).await,
        Value::Null,
        "this machine's own session goes by the address"
    );
}

// A machine's book speaks of its own sessions' cells, so a stub it
// relays of another machine's session lays no list, whatever the
// frame says beside it.
#[tokio::test]
async fn a_stub_lays_no_list_of_holds_its_cell_started_elsewhere() {
    let skiff = Memory::default();
    let (_skiff_end, _far_reading, mut far_writing) = hears_kestrel(&skiff).await;
    let beside = json!({"started_on": [{"machine": "tern", "held": HELD}]});

    let stub = far_said(&beside, &json!({"relayedFrom": "wren"}));
    says(&mut far_writing, &[stub]).await;

    until(&skiff, |store| store.presences().len() == 1).await;
    assert_eq!(
        listed(&skiff),
        Value::Null,
        "a stub is no session of kestrel's"
    );
}
