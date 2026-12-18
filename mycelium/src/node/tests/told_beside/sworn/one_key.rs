//! That a sworn line is judged under one key: the key of the newest
//! make this node's book keeps of the worker the line names as
//! left, and no key of that name alone where the book keeps one.
//!
//! A make that booked a name is the newer word of whose machine
//! stands under it. Were a line judged under either key, what a
//! machine at a place of that name swore before the make would
//! give as the made machine's word.

use super::placed::{placed_key, sworn_placed};
use super::*;

// A key of a name alone is said only to a worker no make booked,
// so a line under it that names as left a worker the book keeps a
// make of was sworn by no machine that make booked: it gives
// nothing, released or not, and the line under the make's key
// gives.
#[tokio::test]
async fn a_line_under_the_key_of_a_name_alone_gives_nothing_where_the_book_keeps_a_make() {
    const OF_ITS_NAME: &str = "QEST-20261115-MOORED";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store, shares) = skiff_whose_tern_is_gone(dir.path());
    shares_a_quest(&shares, OF_ITS_NAME);
    shares
        .give_to_write("tern", OF_ITS_NAME)
        .expect("given to tern");
    let told = [
        sworn_placed("tern", "osprey", OF_ITS_NAME),
        sworn("tern", "osprey", LAST),
    ];
    tells_sworn(&shares, "osprey", &told);
    a_minute_until(&skiff, || shares.given_a_session("osprey", LAST)).await;
    assert!(
        !given(&shares, "osprey", OF_ITS_NAME),
        "a line under the key of tern's name alone gives osprey nothing of it"
    );
}

// The worker a session went to says so itself, and any worker could
// say so of any quest a worker beside it writes. Where the line
// names as left a worker the book keeps no make of, its word alone
// gives it nothing, nor does a hash under a key skiff never said
// that worker, nor a line sworn of a carry to another machine or of
// another quest.
#[tokio::test]
async fn no_claim_of_a_carry_from_a_worker_no_make_booked_gives_without_its_key() {
    const BARE: &str = "QEST-20261115-MOORED";
    const UNHASHED: &str = "QEST-20261115-ANCHOR";
    const ANOTHER_KEY: &str = "QEST-20261115-BEACON";
    const OSPREYS_KEY: &str = "QEST-20261115-CHARTS";
    const RENAMED: &str = "QEST-20261115-DAVITS";
    const REQUESTED: &str = "QEST-20261115-EDDIES";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _store, shares) = skiff_whose_tern_is_gone(dir.path());
    let quests = [BARE, UNHASHED, ANOTHER_KEY, OSPREYS_KEY, RENAMED, REQUESTED];
    for quest in quests {
        shares_a_quest(&shares, quest);
        shares.give_to_write("gull", quest).expect("given to gull");
    }
    let mut unhashed = sworn_placed("gull", "osprey", UNHASHED);
    unhashed["sworn"] = json!("0".repeat(64));
    // A line of a carry to kestrel, with osprey written where it
    // went, and one of another quest, with this one written in.
    let mut renamed = sworn_placed("gull", "kestrel", RENAMED);
    renamed["to"] = json!("osprey");
    let mut requested = sworn_placed("gull", "osprey", BARE);
    requested["quest"] = json!(REQUESTED);
    let told = [
        left_for("gull", "osprey", BARE),
        unhashed,
        sworn_by(&placed_key(ANOTHERS, "gull"), "gull", "osprey", ANOTHER_KEY),
        // The one key osprey holds is its own.
        sworn_by(&placed_key(SECRET, "osprey"), "gull", "osprey", OSPREYS_KEY),
        renamed,
        requested,
        sworn("tern", "osprey", LAST),
    ];
    tells_sworn(&shares, "osprey", &told);
    a_minute_until(&skiff, || shares.given_a_session("osprey", LAST)).await;
    for (quest, what) in [
        (BARE, "a carry's line that bears no hash"),
        (UNHASHED, "a line whose hash is of nothing"),
        (ANOTHER_KEY, "a line sworn under a key skiff said no worker"),
        (OSPREYS_KEY, "a line osprey hashed under its own key"),
        (RENAMED, "a line sworn of a carry to another machine"),
        (REQUESTED, "a line sworn of another quest"),
    ] {
        assert!(
            !given(&shares, "osprey", quest),
            "{what} gives osprey nothing of it"
        );
    }
}
