//! A quest asked for a session of a machine whose link this one
//! proved, that is no worker of its own, no machine it made and no
//! worker beside it: the machine that made this one, a lasting
//! machine a worker links, and any machine a lasting one links. The
//! realm bounds a read and only machines of one realm link, so such
//! a session is read a quest by this machine's own book of starts
//! and by nothing else: this machine gave that one nothing and holds
//! nobody's word of what it was given, so no mark is looked at. What
//! stays out is what stays out of a worker's read, with an ask that
//! names no hold, which is of no session, an end nothing proved,
//! and a quest whose README doesn't name this machine's realm:
//! nothing else shows such a machine that the quest is the realm's.

use super::beside::{ALONE, BOTH, linked_as, read_alone, runs};
use super::*;

/// What skiff tells an end it answers no quest.
const NEITHER: &str = "skiff answers tern a hypha only over a link it proves, for a hold the \
                       ask names: ask from a session its node holds";

/// A README that names skiff's realm as its quest's.
const SHOWN: &str = "---\nrealm: work\n---\n# Ours\n";

/// Skiff as a lasting machine, which tern linked by a key of its
/// own.
fn lasting() -> Stood {
    Stood {
        declares: Some(false),
        ..A_MADE
    }
}

// Anything on one realm has the same information. A worker answered
// no quest to a lasting machine, the one that made it among them, so
// a session at home read nothing of a quest only a worker held.
#[tokio::test]
async fn a_lasting_machine_a_key_proved_is_read_a_quest_by_a_workers_own_book() {
    let mut skiff = linked_as((A_MADE, false), YES, SHOWN).await;
    assert_eq!(
        skiff.answers(1, ALONE, &json!({})).await,
        (Err(NEITHER.to_owned()), Vec::new()),
        "an ask that names no hold is of no session and is answered no quest, the book asked \
         nothing"
    );
    read_alone(&mut skiff, 2).await;
    let cells = json!({"held": HELD, "session": SESSION, "document": "cells"});
    let kept = "skiff says how cells stand to its own workers and the machines it made, never to \
                a machine beside it, as tern is";
    assert_eq!(
        skiff.answers(3, "skiff", &cells).await,
        (Err(kept.to_owned()), Vec::new()),
        "how cells stand is said to no such machine, whatever hold its ask names"
    );
}

#[tokio::test]
async fn a_lasting_machine_reads_a_quest_to_any_machine_a_key_proved() {
    // A worker it never made, then another lasting machine.
    for worker in [true, false] {
        let mut skiff = linked_as((lasting(), worker), YES, SHOWN).await;
        let (answer, heard) = skiff.answers(1, ALONE, &runs()).await;
        assert!(
            matches!(answer, Ok(Response::Hypha(_))) && heard.first() == Some(&of_the_book(HELD)),
            "tern, a worker ({worker}) or a lasting machine, is read a quest by skiff's book: \
             {answer:?}, its node asked {heard:?}"
        );
    }
}

// What a link proves is a place, by a key or by this node's own dial
// of a line of its SSH file; a name an end only said proves nothing.
#[tokio::test]
async fn an_end_nothing_proved_is_read_no_quest_whatever_hold_its_ask_names() {
    let unkeyed = Stood {
        keyed: false,
        ..lasting()
    };
    let mut skiff = linked_as((unkeyed, true), YES, SHOWN).await;
    assert_eq!(
        skiff.answers(1, ALONE, &runs()).await,
        (Err(NEITHER.to_owned()), Vec::new()),
        "a link no key let in and no dial of skiff's made is answered no quest, the book \
         asked nothing"
    );
}

#[tokio::test]
async fn a_machine_its_link_proved_is_read_nothing_a_workers_session_isnt() {
    let mut skiff = linked_as((A_MADE, false), STRICT, SHOWN).await;
    let strict = "that hold was started strict";
    assert_eq!(
        skiff.answers(1, ALONE, &runs()).await,
        (Err(not_as_here_of(ALONE, strict)), vec![of_the_book(HELD)]),
        "a hold the book started strict is refused in the words a worker's is"
    );
    // No mark is looked at for it, so a quest a machine beside
    // would reach by its maker's word is judged by the book too.
    assert_eq!(
        skiff.answers(2, BOTH, &runs()).await.0,
        Err(not_as_here_of(BOTH, strict)),
        "and so is a quest the maker's word names tern for"
    );
    let home = "---\nrealm: work\ndocuments: home\n---\n# Ours\n";
    let mut skiff = linked_as((A_MADE, false), YES, home).await;
    assert_eq!(
        skiff.answers(1, ALONE, &runs()).await,
        (Err(no_document_of(ALONE)), vec![of_the_book(HELD)]),
        "a quest marked to keep its documents home stays, its node asked for no quest"
    );
}

// What leaves a machine is shown to be its realm's work. A proved
// machine was given nothing, so only the quest's own README shows
// it: one that names no realm may be a person's own.
#[tokio::test]
async fn a_quest_whose_readme_doesnt_name_this_realm_is_read_to_no_machine_proved_alone() {
    let unshown = [
        "# Ours\n",
        "---\nstatus: active\n---\n# Ours\n",
        "---\nrealm: personal\n---\n# Ours\n",
        "---\nrealm: work\nrealm: personal\n---\n# Ours\n",
    ];
    for readme in unshown {
        let mut skiff = linked_as((A_MADE, false), YES, readme).await;
        let before = crate::lines::said().len();
        assert_eq!(
            skiff.answers(1, ALONE, &runs()).await,
            (Err(no_document_of(ALONE)), vec![of_the_book(HELD)]),
            "a quest whose README is {readme:?} stays, its node asked for no quest"
        );
        let line = format!(
            "mycelium: tern asked skiff for {ALONE}'s record, for {BY:?}, which it doesn't \
             reach, and its session reads as here but the hypha keeps its documents home or \
             its README doesn't name skiff's realm, or skiff holds no README of it that it \
             can read, and was refused"
        );
        assert_eq!(asked_since(before), [line], "and the log says what kept it");
    }
}

/// `said`, which names skiff and tern once each, under names of the
/// most letters a machine's name holds.
fn under_the_longest_names(said: &str) -> String {
    let most = crate::node::demand::MOST_NAME_BYTES;
    let name = |first: &str| format!("{first}-{}", "n".repeat(most - 1 - first.len()));
    said.replacen("skiff", &name("skiff"), 1)
        .replacen("tern", &name("tern"), 1)
}

// Each refusal a proved machine alone is told says what is so, ends
// on the way through where there is one, and is said whole in a
// line a session reads.
#[tokio::test]
async fn a_machine_proved_alone_is_refused_in_words_that_end_on_the_way_where_there_is_one() {
    let mut skiff = linked_as((A_MADE, false), YES, SHOWN).await;
    let shaped = "skiff answers tern no hypha by an id shaped as none's. Ask by a hypha's id";
    assert_eq!(
        skiff.answers(1, "no-hypha", &runs()).await,
        (Err(shaped.to_owned()), Vec::new()),
        "an id shaped as no hypha's is refused so, the book asked nothing"
    );
    let mut skiff = linked_as((A_MADE, false), r#"{"Err":"no such ask"}"#, SHOWN).await;
    let wordless = "skiff answers tern a hypha by its own book of starts alone, and its node \
                    gave no word of the hold the ask names";
    assert_eq!(
        skiff.answers(1, ALONE, &runs()).await,
        (Err(wordless.to_owned()), vec![of_the_book(HELD)]),
        "a node that gave no word of the hold is said so, and no way that isn't one"
    );
    for said in [NEITHER, shaped, wordless] {
        let long = under_the_longest_names(said);
        assert!(
            said.matches("skiff").count() == 1 && long.chars().count() < 240,
            "it names each machine once and is under 240 letters with the longest names: {long}"
        );
    }
}

// The machine that made this one may declare itself a worker too.
// No test stands one so over a link whose record names no other
// maker, so the judge is asked itself.
#[test]
fn the_machine_that_made_this_one_is_answered_only_over_a_link_it_proves() {
    for proven in [false, true] {
        let stands = stands_beside((Here::Worker, crate::link::There::Worker), true, proven);
        let refused = (!proven).then(|| NEITHER.to_owned());
        assert_eq!(
            stands.refusal("skiff", "tern"),
            refused,
            "a maker whose link is proven ({proven}) stands {stands:?}"
        );
    }
}
