//! Many arrivals asked in one breath: what skiff's end answers tern,
//! a machine beside it, of each, where their marks can be made and
//! where another `mycelium` on skiff holds its gifts for longer than
//! a mark waits for them.
//!
//! A mark is made holding the machine's gifts, four at once, and an
//! arrival asked meanwhile waits its turn. An end refused each past
//! the sixteenth it kept in hand, whatever held the gifts: a worker
//! machine that eased itself carried tens of sessions to another
//! inside a few seconds, and one of them, which had quit to be
//! carried, was refused for that count while every mark before it
//! was being made. What tells gifts that are stuck from a burst is
//! the marks themselves, each that waited for the gifts and found
//! them another's. These cases hold an end to both halves: however
//! many are asked while the gifts are busy, each is let as they come
//! free; and where they stay another's, the rounds a stuck machine
//! was always given are tried, each refused as its own mark is, and
//! whichever waited its turn behind them is refused untried, in a
//! sentence that says what it waited behind and ends on what mends
//! it, short enough under the longest name a machine is given.

use super::*;
use crate::share::exchange::gifts_wait_here;

/// What skiff answers each of `asked`, tern's but where one says
/// another's name, while another holds skiff's gifts until skiff
/// answers the ask numbered `held_until`; with how many starts
/// skiff's node was handed and whether the mark is made.
async fn asked_while_held(asked: Vec<Start>, held_until: u64) -> (Vec<Reply>, usize, bool) {
    let held = SessionOwn {
        gifts_held_until: Some(held_until),
        ..SessionOwn::UNSAID
    };
    let told = [("kestrel", told_to_skiff(jiff::SignedDuration::from_mins(1)))];
    let (made_by, keyed) = (MadeBy::Kept("kestrel"), (Proof::Key, false));
    let (answers, handed, marked) =
        arrivals_asked_own(made_by, true, &told, keyed, (asked, held)).await;
    (answers, handed.len(), marked)
}

/// Tern's arrivals numbered from one to `most`.
fn terns(most: u64) -> Vec<Start> {
    (1..=most)
        .map(|nth| arrival("tern", "skiff", &format!("s{nth}")))
        .collect()
}

#[tokio::test]
async fn a_burst_of_arrivals_past_16_each_waits_its_turn_and_is_let() {
    // The gifts are another's until skiff answers wren's ask, which
    // it refuses whatever is held: by then each of tern's is asked,
    // four making their marks and the rest waiting.
    let mut asked = terns(34);
    asked.push(arrival("wren", "skiff", "s35"));
    let (answers, handed, marked) = asked_while_held(asked, 35).await;
    let (let_in, wrens) = answers.split_at(34);
    let refused: Vec<_> = let_in
        .iter()
        .filter_map(|answer| answer.as_ref().err())
        .collect();
    assert!(
        refused.is_empty() && matches!(wrens, [Err(_)]),
        "each of tern's is let as the gifts come free, however many waited: {refused:?}"
    );
    assert!(
        handed == 34 && marked,
        "and each is marked and handed on: {handed}"
    );
}

#[tokio::test]
async fn arrivals_that_waited_behind_marks_the_gifts_were_kept_from_are_refused_untried() {
    // A mark asked on this thread waits a moment for the gifts, and
    // they stay another's past the last answer: no ask is numbered 21.
    gifts_wait_here(Duration::from_millis(50));
    let (answers, handed, marked) = asked_while_held(terns(20), 21).await;
    let whys: Vec<&str> = answers
        .iter()
        .map(|answer| answer.as_ref().map_or_else(String::as_str, |_| "let"))
        .collect();
    let opens = "skiff starts no arrival for tern: its hypha's handover can't be marked here as \
                 taken from tern for a carry: ";
    let tried = format!("{opens}another `mycelium` here still holds this machine's gifts after ");
    assert!(
        whys.first().is_some_and(|why| why.starts_with(&tried)),
        "the first is tried, and refused as its own mark is: {whys:?}"
    );
    assert!(
        whys.iter().all(|why| why.contains("this machine's gifts")),
        "each is refused for the gifts, and none for how many waited: {whys:?}"
    );
    let why = "13 marks tern asked for ahead of this one each found another `mycelium` here \
               still holding this machine's gifts, so this arrival is refused untried: carry \
               it again once that `mycelium` has ended";
    let untried = format!("{opens}{why}");
    assert_eq!(
        whys.get(16..),
        Some(&[untried.as_str(); 4][..]),
        "each past the rounds tried is refused untried, saying what it waited behind"
    );
    // A machine's name is 34 letters at the longest, where tern's is four.
    let longest = why.len() + 30;
    assert!(
        longest < 240,
        "which under the longest name is short of 240 letters: {longest}"
    );
    assert!(
        handed == 0 && !marked,
        "nothing is handed on and no mark made: {handed}"
    );
    let said = crate::lines::said_holding(why);
    assert!(
        said.len() == 4
            && said
                .iter()
                .all(|line| line.starts_with("carry: refused an arrival tern, ")),
        "and the log says each, as an arrival tern asked and why: {said:?}"
    );
}
