//! A fed run handed a link that machine dialled, whose process
//! says no word that it takes a piece of the run's input while its
//! connection stands: the node waits for each word as long as a
//! link may be silent, then lets the run go at the link and tells
//! its asker why; and what the log says of a word said too soon.

use super::*;
use crate::link::SILENT_AFTER;

/// What stops a fed run asked of tern whose link said no word in
/// time that it takes a piece: `stopped` says how far the input
/// had gone, and `piece` which piece the word was for.
fn untaken(stopped: &str, piece: &str) -> String {
    format!(
        "the run was stopped {stopped}: for 180 seconds tern's end of the link, which stood, \
         said no word that it takes {piece}: {}",
        crate::acts::TELLS
    )
}

/// What stops one none of whose input went.
fn unfed() -> String {
    untaken("before any of its input was sent", "a piece of it")
}

/// Holds that the next line `link` hears lets the run handed it as
/// `ask` go.
async fn the_link_is_told_to_let_go(link: &mut Link, ask: u64) {
    let told = link.heard().await;
    assert!(
        matches!(serde_json::from_str(&told), Ok(ToLink::Unrun { unrun }) if unrun == ask),
        "the link is told to let the run go, so nothing tern started runs on unfed: {told}"
    );
}

// The link's process answered that tern runs it and then says no
// word for its input. Its connection stands, so nothing else ends
// the run or its asker's wait.
#[tokio::test(start_paused = true)]
async fn a_fed_run_whose_link_never_says_it_takes_a_piece_is_let_go_and_its_asker_told_why() {
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, feeding()).await;
    let (_feeder, pieces) = crate::run::fed::pieces();
    let (ask, mut said) = fed_running(&asks, &mut link, pieces).await;
    let ended = tokio::time::timeout(SILENT_AFTER + PATIENCE, said.recv()).await;
    assert_eq!(
        ended,
        Ok(Some(Ran::Failed(unfed()))),
        "the run's asker hears, as its end, that tern's link said no word for its input"
    );
    the_link_is_told_to_let_go(&mut link, ask).await;
}

// A run that read a piece may have acted on it, which its asker is
// told: what it asked may be half done.
#[tokio::test(start_paused = true)]
async fn a_fed_run_whose_link_takes_a_piece_and_says_no_word_more_is_let_go_and_told_so() {
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, feeding()).await;
    let (feeder, pieces) = crate::run::fed::pieces();
    let (ask, mut said) = fed_running(&asks, &mut link, pieces).await;
    link.say(&FromLink::Fed { fed: ask }).await;
    let given = feeder.send(Some(b"abc".to_vec())).await;
    given.expect("the node keeps its asker's piece");
    assert_eq!(
        link.heard().await,
        a_piece_of(ask, "YWJj"),
        "the first piece crosses for the link's word"
    );
    let ended = tokio::time::timeout(SILENT_AFTER + PATIENCE, said.recv()).await;
    let stopped = "before its input ended, and may have acted on what it read till then";
    assert_eq!(
        ended,
        Ok(Some(Ran::Failed(untaken(
            stopped,
            "the next piece of that input"
        )))),
        "the run's asker hears, as its end, that tern's link said no word for the next piece"
    );
    the_link_is_told_to_let_go(&mut link, ask).await;
}

// A word said before the link answered its run is paid no piece,
// so a link that says its one word too soon has a run that waits
// out its time unfed. The log says which word was dropped, once a
// run, or nothing would say why that run ended so.
#[tokio::test]
async fn a_word_that_a_piece_is_taken_said_before_its_run_is_answered_is_said_in_the_log_once() {
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, feeding()).await;
    let (_feeder, pieces) = crate::run::fed::pieces();
    let (ask, asking) = fed_handed(&asks, &mut link, pieces).await;
    link.say(&FromLink::Fed { fed: ask }).await;
    link.say(&FromLink::Fed { fed: ask }).await;
    // The node reads the link's lines in order, so once the answer
    // reached its asker both words were read.
    let _said = answered_running(&mut link, ask, asking).await;
    assert_eq!(
        crate::lines::said_holding("before it answered that run"),
        [
            "tern's end of the link said it takes a piece of a fed run's input before it \
             answered that run, so that word is dropped and no piece is sent for it: the \
             run's wait for the next such word ends in 180 seconds if none comes"
        ],
        "the log says the word dropped, once for the run though it was said twice"
    );
}

// A link that never answers the run says no word for its input
// either, and the wait for a word has nothing to stop: an ask is
// waited on for less time than a word is, so the run's asker is
// answered first that tern didn't answer, and the run is let go at
// the link then.
#[tokio::test(start_paused = true)]
async fn a_fed_run_its_link_never_answers_is_let_go_there_as_its_asker_is_answered() {
    let asks = Asks::default();
    let mut link = Link::carrying(&asks, feeding()).await;
    let (_feeder, pieces) = crate::run::fed::pieces();
    let (ask, asking) = fed_handed(&asks, &mut link, pieces).await;
    let Ok(Ok(answered)) = tokio::time::timeout(SILENT_AFTER, asking).await else {
        panic!("the asker of a fed run its link never answered is answered inside 180 seconds");
    };
    assert_eq!(
        answered.map(drop),
        Err("tern didn't answer within 30s".to_owned()),
        "the run's asker is answered that tern didn't answer, before a wait for a word ends"
    );
    the_link_is_told_to_let_go(&mut link, ask).await;
}
