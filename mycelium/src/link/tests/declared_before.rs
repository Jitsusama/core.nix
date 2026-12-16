//! What a machine's record declares through the first words of a
//! new link whose node has yet to answer.
//!
//! A link's end whose node hasn't answered it says its machine as
//! the end measures it, with nothing declared, and a node starts
//! again at each build it takes. The end hearing that keeps what
//! the machine last declared over the same link, but a new link
//! has heard nothing: its first word was written whole over the
//! record the link before it left, so a machine whose launcher
//! takes an arrival read as saying no such thing, and a carry to it
//! was refused, until its node answered.

use super::*;
use crate::declared::Declared;

/// Wren as its end says it while its node has yet to answer: a
/// machine beside skiff, with nothing declared and no word that it
/// declares nothing.
const UNANSWERED: Far = Far {
    costs: None,
    ..SIBLING
};

/// Wren's machine under the model `tag`, declaring `declared`, with
/// its node's word that it declares `nothing` or without.
fn wren(tag: &str, declared: Option<Declared>, nothing: bool) -> Frame {
    let mut machine = facts::measure(SIBLING.machine, &facts::Sources::nowhere());
    machine.state = Readiness::Ready;
    machine.model = Some(tag.to_owned());
    (machine.declared, machine.declares_nothing) = (declared, nothing);
    Frame::Machine(Box::new(machine))
}

/// What skiff's record of wren declares now.
fn declared_now(skiff: &Memory) -> Option<Declared> {
    let kept = (skiff.machines().into_iter()).find(|one| one.name == SIBLING.machine);
    kept.and_then(|kept| kept.declared)
}

/// What skiff's record of wren declares once it keeps the machine
/// `said`, which says it under the model `tag`.
async fn declared_once_said(
    skiff: &Memory,
    writing: &mut WriteHalf<DuplexStream>,
    (tag, said): (&str, Frame),
) -> Option<Declared> {
    says(writing, &[said]).await;
    let tagged = |store: &Memory| {
        (store.machines().into_iter())
            .any(|one| one.name == SIBLING.machine && one.model.as_deref() == Some(tag))
    };
    until(skiff, tagged).await;
    declared_now(skiff)
}

/// What a link of skiff's with wren, over which wren declared
/// itself, left skiff's record declaring, the link ended.
async fn linked_and_ended(skiff: &Memory, kept: &std::path::Path) -> Option<Declared> {
    let (first, lines, writing) = skiff_linking(skiff, (kept, true), SIBLING).await;
    let before = declared_now(skiff);
    drop((lines, writing));
    let ended = tokio::time::timeout(PATIENCE, first).await;
    assert!(ended.is_ok(), "the first link ends as its far end goes");
    before
}

/// A link of skiff's with wren made anew, its node yet to answer:
/// the link's far end, its lines read by nobody, so a test may let
/// minutes go by.
async fn linked_unanswered(skiff: &Memory, kept: &std::path::Path) -> WriteHalf<DuplexStream> {
    let (end, mut lines, writing) = skiff_linking(skiff, (kept, true), UNANSWERED).await;
    tokio::spawn(async move {
        while let Ok(Some(_)) = lines.next_line().await {}
        drop(end);
    });
    writing
}

/// Skiff's link with wren made anew, its node yet to answer, after
/// a link over which wren declared itself has ended: what the first
/// link left skiff's record declaring, and the new link's far end.
async fn relinked_unanswered(
    skiff: &Memory,
    kept: &std::path::Path,
) -> (Option<Declared>, WriteHalf<DuplexStream>) {
    let before = linked_and_ended(skiff, kept).await;
    (before, linked_unanswered(skiff, kept).await)
}

// Every cloud node starts again at each build it takes, and its
// link's first word after, said before the node answers, wiped what
// the record declared. So such a word is written with what the
// record declared before the link, and so is the next; a later word
// that says otherwise is written as said, at once: a declaration, or
// its node's word that it declares nothing. From then on the link
// goes by what it heard: a silence after its node said that it
// declares nothing is written as that, the record standing for
// nothing any more.
#[tokio::test]
async fn a_new_links_word_its_node_did_not_answer_is_not_laid_over_what_the_record_declares() {
    let laters = [
        ("declares anew", Some(declares(false)), false),
        ("says it declares nothing", None, true),
    ];
    for (later, declared, nothing) in laters {
        let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
        let (before, mut writing) = relinked_unanswered(&skiff, kept.path()).await;
        assert_eq!(
            before,
            Some(declares(true)),
            "the first link didn't leave the record declaring what wren said"
        );
        assert_eq!(
            declared_now(&skiff),
            before,
            "the new link's first word declares nothing, its node yet to answer, and \
             the record lost what it declared"
        );
        let second = ("second", wren("second", None, false));
        assert_eq!(
            declared_once_said(&skiff, &mut writing, second).await,
            before,
            "the next such word, written as the machine's newest, wiped it"
        );
        let third = ("third", wren("third", declared.clone(), nothing));
        assert_eq!(
            declared_once_said(&skiff, &mut writing, third).await,
            declared,
            "wren {later}, and the record wasn't written as that word said, at once"
        );
        let fourth = ("fourth", wren("fourth", None, false));
        assert_eq!(
            declared_once_said(&skiff, &mut writing, fourth).await,
            declared,
            "once wren {later}, a silence after goes by what this link heard, and what \
             the record declared before the link was written for it instead"
        );
    }
}

// What stands so stands as long as a silence is kept through on one
// link and no longer: a node that never answers leaves its machine
// reading as declaring nothing once the bound is past, as it does
// where the link that heard it declare still stands. The bound runs
// from the link's first such word, not from its last: the two words
// here are said less than the bound apart, the second past the
// bound from the first. The link's clock moves a little under each
// wait, so each is said a good way from the bound.
#[tokio::test(start_paused = true)]
async fn what_the_record_declares_stands_through_a_new_links_silence_no_longer_than_its_bound() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let (before, mut writing) = relinked_unanswered(&skiff, kept.path()).await;
    assert!(
        before.is_some(),
        "the first link left the record declaring nothing"
    );
    tokio::time::advance(declared_heard::KEPT_FOR / 2).await;
    let within = ("within", wren("within", None, false));
    assert_eq!(
        declared_once_said(&skiff, &mut writing, within).await,
        before,
        "half the bound into the new link's silence the record lost what it declared"
    );
    tokio::time::advance(declared_heard::KEPT_FOR * 3 / 4).await;
    let past = ("past", wren("past", None, false));
    assert_eq!(
        declared_once_said(&skiff, &mut writing, past).await,
        None,
        "past the bound from the link's first silent word, and under it from the \
         last, the record still declared what an earlier link heard"
    );
}

// A record's leaving may be this node's word of a machine it let
// go, laid on what the machine declared. A machine made again under
// that name never said it, so the record stands for nothing through
// the new machine's first silence: it reads as declaring nothing,
// as it did before a record stood for anything, and never as left.
#[tokio::test]
async fn a_record_that_reads_as_left_stands_for_nothing_through_a_new_links_silence() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let before = linked_and_ended(&skiff, kept.path()).await;
    assert!(
        before.is_some(),
        "the first link left the record declaring nothing"
    );
    crate::store::left(&skiff, SIBLING.machine, jiff::Timestamp::now());
    skiff.forget_left(SIBLING.machine);
    assert!(
        declared_now(&skiff).is_some_and(|declared| declared.has_left(jiff::Timestamp::now())),
        "the node said wren left and made it again, and the record doesn't read as left"
    );
    let mut writing = linked_unanswered(&skiff, kept.path()).await;
    assert_eq!(
        declared_now(&skiff),
        None,
        "wren made again, its node yet to answer, reads by the leaving of the machine \
         before it: the old record stood for the new link's first word"
    );
    let second = ("second", wren("second", None, false));
    assert_eq!(
        declared_once_said(&skiff, &mut writing, second).await,
        None,
        "the next such word was written with the leaving of the machine before it"
    );
}
