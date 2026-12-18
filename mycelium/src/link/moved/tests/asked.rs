//! The tests of which link a word is asked over, and of what becomes
//! of an ask its link never says is written. Kept apart from
//! `../../moved.rs` so that file stays under eight hundred lines.

use super::unjudged::said_unjudged;
use super::*;
use crate::link::starts::{Keeping, Reaching};

/// What a link left unjudged says, up to its reason.
const UNJUDGED: &str = "the link to wren is not judged at this move of this machine's own \
                        addresses, and ends only as any link does: ";

/// A link skiff's node keeps to wren in its own process, by `asks`:
/// what it is asked, and what holds it reached and kept.
fn kept_link(asks: &Asks) -> (mpsc::UnboundedReceiver<Ask>, (Reaching, Keeping)) {
    let (asked, reaching, keeping) = asks.keep("wren", (there(), false.into()));
    (asked, (reaching, keeping))
}

// How the link asked for a word ends, and what it is kept from, was
// held by nothing: each line of it could go with every test green.
#[tokio::test(start_paused = true)]
async fn a_kept_link_that_ended_is_asked_for_no_word() {
    let link = minded(true);
    let (mut asked, kept) = kept_link(&link.asks);
    let (mut carried, _carrying) = link.asks.reach("wren", there());
    drop(kept);
    link.moves(Duration::from_secs(2)).await;
    assert!(
        asked.try_recv().is_err() && carried.try_recv().is_ok(),
        "the link skiff kept is gone, so the word goes by the one wren dialled"
    );
}

#[tokio::test(start_paused = true)]
async fn the_link_kept_last_to_a_machine_is_the_one_asked() {
    let link = minded(true);
    let (mut first, _kept_first) = kept_link(&link.asks);
    let (mut last, _kept_last) = kept_link(&link.asks);
    let (mut carried, _carrying) = link.asks.reach("wren", there());
    link.moves(Duration::from_secs(2)).await;
    assert!(
        first.try_recv().is_err() && carried.try_recv().is_err() && last.try_recv().is_ok(),
        "of two links skiff keeps to wren, the word goes over the last"
    );
}

#[tokio::test(start_paused = true)]
async fn an_older_kept_link_that_ends_leaves_the_newer_one_asked() {
    let link = minded(true);
    let (_first, kept_first) = kept_link(&link.asks);
    let (mut last, _kept_last) = kept_link(&link.asks);
    let (mut carried, _carrying) = link.asks.reach("wren", there());
    drop(kept_first);
    link.moves(Duration::from_secs(2)).await;
    assert!(
        carried.try_recv().is_err() && last.try_recv().is_ok(),
        "the older link's end lets go of its own alone"
    );
}

// The line was held for one of its reasons: this one could say
// nothing, or the wrong thing, with every test green.
#[tokio::test(start_paused = true)]
async fn an_ask_kept_unwritten_says_that_it_waits() {
    let link = minded(true);
    let (mut asked, _reaching) = link.asks.reach("wren", there());
    link.moves(Duration::from_secs(2)).await;
    let Ask { answer: _held, .. } = asked.try_recv().expect("wren is asked for a word");
    tokio::time::sleep(Duration::from_secs(30)).await;
    assert_eq!(
        said_unjudged(),
        [format!(
            "{UNJUDGED}its ask waits where nothing says when it is written"
        )]
    );
}

// Where skiff kept two links to wren and the one asked for a word
// ended, the one still standing was not asked in its place: the
// word went by the link wren dialled, which can't say when it
// writes, so the standing link went unjudged.
#[tokio::test(start_paused = true)]
async fn a_kept_link_still_standing_is_asked_once_the_one_kept_after_it_ends() {
    let link = minded(true);
    let (mut first, _kept_first) = kept_link(&link.asks);
    let (_last, kept_last) = kept_link(&link.asks);
    let (mut carried, _carrying) = link.asks.reach("wren", there());
    drop(kept_last);
    link.moves(Duration::from_secs(2)).await;
    assert!(
        carried.try_recv().is_err() && first.try_recv().is_ok(),
        "the link skiff still keeps is the one asked"
    );
}

// A link whose write of the ask fails lets go of the signal there,
// and of the answer only as it ends, a moment on. That read as an
// ask kept where nothing says when it is written: said so in the
// log, and put no second time, though its link was ending.
#[tokio::test(start_paused = true)]
async fn an_ask_whose_link_lets_go_its_signal_and_then_its_answer_is_put_once_more() {
    let link = minded(true);
    let (mut asked, _reaching) = link.asks.reach("wren", there());
    link.moves(Duration::from_secs(2)).await;
    let Ask {
        answer, written, ..
    } = asked.try_recv().expect("wren is asked for a word");
    drop(written);
    tokio::time::sleep(Duration::from_secs(1)).await;
    drop(answer);
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert!(
        asked.try_recv().is_ok() && said_unjudged().is_empty(),
        "the ask was let go, so it is put once more, and nothing is said of it: {:?}",
        said_unjudged()
    );
}

// Two hand mutants of the change before these lived with every test
// green: an ask answered though its signal was let go was put again,
// and every ask of a machine went over the link the node keeps.
#[tokio::test(start_paused = true)]
async fn an_ask_answered_though_never_said_written_keeps_its_link_and_is_put_once() {
    let link = minded(true);
    let (mut asked, _reaching) = link.asks.reach("wren", there());
    link.moves(Duration::from_secs(2)).await;
    let Ask {
        answer, written, ..
    } = asked.try_recv().expect("wren is asked for a word");
    let _ = answer.send(Ok(crate::wire::Response::Sessions(Vec::new())));
    drop(written);
    tokio::time::sleep(Duration::from_secs(30)).await;
    assert!(
        asked.try_recv().is_err() && said_unjudged().is_empty(),
        "an answer is a word however it came, so wren is asked no more: {:?}",
        said_unjudged()
    );
    assert!(!link.ended().await, "and the link stands");
}

#[tokio::test(start_paused = true)]
async fn an_ask_that_is_no_word_goes_by_the_link_that_took_its_machines_asks() {
    let link = minded(true);
    let (mut kept, _kept_link) = kept_link(&link.asks);
    let (mut carried, _carrying) = link.asks.reach("wren", there());
    let person = crate::hold::end::Asker::Person;
    let mut ending = std::pin::pin!(link.asks.end("wren", "h-1", person));
    let asked = tokio::select! {
        _ = &mut ending => None,
        asked = carried.recv() => asked,
    };
    assert!(
        asked.is_some() && kept.try_recv().is_err(),
        "an end is asked of wren over the link that took its asks, not the one skiff keeps"
    );
}
