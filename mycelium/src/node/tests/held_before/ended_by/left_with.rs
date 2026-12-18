//! A starter's end of a lane this node brought back from a carry
//! that failed, where the carry's line named its starter.
//!
//! A carry's line keeps the cell that asked a start relayed here, so
//! a lane whose carry fails comes back in a hold the book keeps with
//! that cell as the starter its session left with, where it once
//! kept the hold as a session that left with none. These hold the
//! node to ending such a hold, asked by the id of the hold the lane
//! began in, for the cell its book names and for no other.

use super::super::super::*;
use super::{LANE, stands_now_in};
use super::{asked_as_a_links_end, booked, end_asked, ended, gone, relayed_from_tern};

// The hold a lane comes back in keeps its starter by the book's own
// word, so the machine that relayed the lane's first start ends it
// for that cell alone: any other cell it names is answered that the
// hold is no bringing back of a session with no starter, and nothing
// ends.
#[tokio::test]
async fn a_lane_brought_back_with_its_starter_is_ended_by_its_first_hold_for_that_cell_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = asked_as_a_links_end(dir.path());
    relayed_from_tern(&skiff, "a1");
    booked(&skiff, "n1", &json!({"left_started_by": "KESTRL"}));
    let back = stands_now_in(&skiff, dir.path(), ("a1", "n1"), &json!({"ran": "none"}));

    let herons = end_asked(&skiff, "a1", "tern", "HERON1").await;
    assert_eq!(
        herons["Err"],
        json!(format!(
            "skiff kept that a1 held {}, now in n1, which its book keeps as no bringing \
             back of its own, so no starter of a1 ends it. Ask {} by a question to end \
             itself",
            LANE.1, LANE.1
        )),
        "a cell the book doesn't name the starter the lane left with"
    );
    assert!(!gone(&back), "and the hold stands");

    let kestrels = end_asked(&skiff, "a1", "tern", "KESTRL").await;
    assert!(
        ended(&kestrels, "a1"),
        "the starter it left with ends it by the hold it began in: {kestrels}"
    );
    assert!(gone(&back), "and the hold it came back in is ended");
}
