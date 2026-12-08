//! What a hold's pace held back of a seat nothing said again: the
//! last finding held back of a hold is told as that hold's pace
//! ends, at the node's look or as the next finding of the hold
//! comes, the older first, saying that it was held back and how many
//! before it the log alone holds.

use std::time::Duration;

use super::says;
use super::unsaid::{hangs_up, later, presents, told, told_to};
use crate::node::worker::Holdings;

// What the pace held back was in the log alone, and the one held
// back can be the last word on its hold, as its park is (council
// 000050). The last finding held back of a hold is told as that
// hold's pace ends, at the look the node makes each minute, and says
// that it was held back. The pace is counted from the finding told,
// not from the one held back.
#[tokio::test(start_paused = true)]
async fn what_a_pace_held_back_is_told_as_the_pace_ends() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    later(1).await;
    second.leave();
    let _third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    later(3).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told_to(&shared), ["peer.lead01"], "held back in the pace");

    later(1).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01", "peer.lead02"],
        "and told five minutes from the one told"
    );
    let text = &told(&shared)[1].1;
    for part in [
        "2WRKR6 on skiff",
        "another session, 07b8, has presented in its hold",
        "This node held this back: of one hold it tells one finding in 5 min.",
    ] {
        assert!(text.contains(part), "it says {part:?}: {text}");
    }
    assert!(
        !text.contains("more of that hold"),
        "none was held back before it: {text}"
    );

    later(60).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told_to(&shared).len(), 2, "and it is told once");
}

// Of the findings a pace holds back of one hold the last is kept,
// since it says what the hold has come to, and it says how many
// before it are in the log alone. The log says the first held back
// and counts the rest of a minute, as it does the closes a held
// program makes as often as it connects (council 000050).
#[tokio::test(start_paused = true)]
async fn of_findings_held_back_the_last_is_told_and_the_rest_counted() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    second.leave();
    let third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    third.leave();
    let _fourth = presents(&shared, &holdings, ("08c9", "4WRKR8", "LEAD04"));
    assert_eq!(told_to(&shared), ["peer.lead01"], "two are held back");
    assert_eq!(
        (
            says("nobody is told so soon that 06a7"),
            says("nobody is told so soon that 07b8")
        ),
        (1, 0),
        "and the log says the first, at the pace it says a close"
    );
    tokio::time::sleep(Duration::from_secs(61)).await;
    assert_eq!(
        says(
            "1 more of the findings of seats not said again were held back by their holds' \
             pace in the minute now over, the last of 07b8"
        ),
        1,
        "and counts the rest once the minute is over"
    );

    later(4).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01", "peer.lead03"],
        "the last held back is told, and not the one before it"
    );
    let text = &told(&shared)[1].1;
    assert!(
        text.contains("1 more of that hold, held back before it, are in its log alone."),
        "it counts what the log alone holds: {text}"
    );
}

// Where the next finding of a hold comes once its pace is over and
// before the node looks, the one held back is told then, being the
// older, and the new one waits its turn.
#[tokio::test(start_paused = true)]
async fn a_finding_held_back_is_told_before_the_next_that_comes() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    second.leave();
    let third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    third.leave();
    later(5).await;
    let _fourth = presents(&shared, &holdings, ("08c9", "4WRKR8", "LEAD04"));
    assert_eq!(
        told_to(&shared),
        ["peer.lead01", "peer.lead02"],
        "the older, held back, is told first"
    );
    holdings.let_go_ended(&shared);
    later(4).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told_to(&shared).len(), 2, "the newer waits the pace out");
    later(1).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01", "peer.lead02", "peer.lead03"],
        "and is told as it ends"
    );
}
