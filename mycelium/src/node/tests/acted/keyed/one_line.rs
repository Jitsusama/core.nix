//! The portal's word and an act whose row counts its runs for one
//! line of the person's (`most_a_line`): keys that go on are one
//! line.
//!
//! The portal says where the person's keys went every few seconds
//! for as long as they type, and its word bears no key, so no node
//! can tell where one line of theirs ends and the next begins. Were
//! each word a line, the session they type to would be let its
//! row's runs again every few seconds of one line. So a word that
//! follows the line kept for its cell by less than fifteen seconds
//! is more of that line and keeps what was counted for it, and a
//! word once their keys rested that long begins a line.

use super::super::most_a_line::{declares_most, spent};
use super::*;

// The person types one long line in a window joined to a session,
// and the portal says so every few seconds. The session's row lets
// one run a line. It runs once; a word five seconds on is more of
// the same typing and lets no second run. Once their keys rested
// fifteen seconds, the next word is a line of its own, and the act
// runs for it. The node's lines are aged as a sleep would age them,
// so no case waits out a real second.
#[tokio::test]
async fn keys_that_go_on_are_one_line_and_keys_after_a_rest_begin_the_next() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let (skiff, portal) = skiff_and_its_portal(&dir);
    declares_most(&skiff, 1);
    assert_eq!(
        said(&portal, &keyed(ASKER, WORKER)).await,
        kept(),
        "wanted the portal's first word taken"
    );
    let first = "the one run the line lets";
    runs_for(&skiff, act_from(WORKER, "skiff"), first).await;

    skiff.marks.slept(Duration::from_secs(5));
    assert_eq!(
        said(&portal, &keyed(ASKER, WORKER)).await,
        kept(),
        "wanted a word five seconds on taken"
    );
    assert_eq!(
        refused(&skiff, act_from(WORKER, "skiff")).await,
        spent("once", ASKER),
        "wanted keys that went on five seconds later held to the same line's one run"
    );

    skiff.marks.slept(Duration::from_secs(15));
    assert_eq!(
        said(&portal, &keyed(ASKER, WORKER)).await,
        kept(),
        "wanted a word once the keys had rested taken"
    );
    let next = "the act run for the line begun once the person's keys had rested";
    runs_for(&skiff, act_from(WORKER, "skiff"), next).await;
}
