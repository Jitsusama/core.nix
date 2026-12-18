//! An arrival weighed before its carry: what skiff's end answers
//! tern, a machine beside it, that asks whether an arrival would be let
//! before tern's node tells its session anything.
//!
//! On 10 December 2026 a seat was told a carry to a room that could
//! start none of it, and ended where it ran with nothing started.
//! The leaving room now asks first. These tests say the ask by its
//! words, as a build from before it would hear them, and hold the
//! answering end to three things: it judges as it judges the arrival
//! itself, it answers in a word of its own that no start is answered
//! by, and it marks nothing and hands its node nothing.

use super::*;

mod given;
// Whether the machine asked lands a session parked, read off its link.
mod lands_parked;
mod on_its_word;

/// What stands between tern and skiff where tern weighs a session's own
/// arrival that skiff's maker gave it the quest of.
const WEIGHED: SessionOwn<'static> = SessionOwn {
    bids: Bids::Weighed,
    ..SessionOwn::GIVEN
};

/// The answers as they cross the link, each by its words.
fn worded(answers: &[Reply]) -> Value {
    serde_json::to_value(answers).expect("answers are said")
}

/// Skiff's refusal of an arrival tern weighed, for `why`.
fn would_not(why: &str) -> Value {
    json!([{"Err": format!("skiff would start no arrival for tern: {why}")}])
}

#[tokio::test]
async fn an_arrival_weighed_is_answered_as_it_would_be_let_with_nothing_marked_or_handed_on() {
    let made = || MadeBy::Kept("kestrel");
    let asked = || vec![own_arrival("s1", "ORCH01", "its room is full")];
    // Whichever proved tern, as an arrival asked is let.
    for by in [Proof::Key, Proof::Line, Proof::GatedLine] {
        let before = crate::lines::said().len();
        let (answers, handed, marked) =
            arrivals_asked_own(made(), true, &[], (by, false), (asked(), WEIGHED)).await;
        assert_eq!(
            worded(&answers),
            json!([{"Ok": "Weighed"}]),
            "skiff would let it, and says so in a word no start is answered by: {by:?}"
        );
        assert!(
            handed.is_empty(),
            "its node is handed nothing, so nothing starts: {by:?} {handed:?}"
        );
        assert!(
            !marked,
            "and the quest's handover isn't marked as taken from tern: {by:?}"
        );
        let said = crate::lines::said();
        assert!(
            !said[before..]
                .iter()
                .any(|line| line.contains("carry: let tern")),
            "nor does the log say an arrival was let, which none was: {:?}",
            &said[before..]
        );
    }
    // One the machine that made skiff told of, as the person's.
    let told = [("kestrel", told_to_skiff(jiff::SignedDuration::from_mins(5)))];
    let persons = vec![arrival("tern", "skiff", "s1")];
    let keyed = (Proof::Key, false);
    let unsaid = SessionOwn {
        bids: Bids::Weighed,
        ..SessionOwn::UNSAID
    };
    let (answers, handed, marked) =
        arrivals_asked_own(made(), true, &told, keyed, (persons, unsaid)).await;
    assert_eq!(
        worded(&answers),
        json!([{"Ok": "Weighed"}]),
        "a told carry's arrival is weighed as it would be let"
    );
    assert!(
        handed.is_empty() && !marked,
        "with nothing handed on or marked: {handed:?}"
    );
}

#[tokio::test]
async fn an_arrival_weighed_that_would_be_refused_is_refused_in_the_arrivals_own_words() {
    let keyed = (Proof::Key, false);
    let ungiven = SessionOwn {
        given: &[],
        ..WEIGHED
    };
    let kept = "skiff keeps no word of the machine that made it that tern was given \
                QEST-20261124-SKIFF1";
    let unproved = "nothing proved it is tern, neither the key this link came in by nor this \
                    node's dial of a line of its SSH file";
    for (made, by, own, told, kept) in [
        (MadeBy::Kept("kestrel"), keyed, ungiven, UNTOLD, Some(kept)),
        (
            MadeBy::Unkept,
            keyed,
            WEIGHED,
            "skiff keeps no end as the one that made it",
            None,
        ),
        (
            MadeBy::Kept("kestrel"),
            (Proof::None, false),
            WEIGHED,
            unproved,
            None,
        ),
    ] {
        let before = crate::lines::said().len();
        let asked = vec![own_arrival("s1", "ORCH01", "its room is full")];
        let (answers, handed, marked) = arrivals_asked_own(made, true, &[], by, (asked, own)).await;
        assert_eq!(
            worded(&answers),
            would_not(told),
            "refused by what the arrival would be refused by: {own:?}"
        );
        assert!(
            handed.is_empty() && !marked,
            "and nothing is started or marked: {handed:?}"
        );
        let besides = kept.map(|kept| format!(", and {kept}")).unwrap_or_default();
        let refused = format!(
            "carry: tern, a sibling room, asked whether an arrival would be let here before \
             its carry, and it would not: {told}{besides}"
        );
        let said = crate::lines::said();
        assert!(
            said[before..].contains(&refused),
            "the log says it, with what skiff keeps beside: {:?}",
            &said[before..]
        );
    }
}

#[tokio::test]
async fn only_a_machine_besides_arrival_is_weighed() {
    let made = || MadeBy::Kept("kestrel");
    let unweighed = "only the arrival of a carried session is weighed, and only for a room \
                     beside this one once both have said what they declare";
    // Any other start of a machine beside is answered by other steps.
    let mut plain = own_arrival("s1", "ORCH01", "its room is full");
    plain.command = vec!["true".to_owned()];
    let keyed = (Proof::Key, false);
    let (answers, handed, marked) =
        arrivals_asked_own(made(), true, &[], keyed, (vec![plain], WEIGHED)).await;
    assert_eq!(
        worded(&answers),
        would_not(unweighed),
        "a start that is no arrival"
    );
    assert!(handed.is_empty() && !marked, "nothing started: {handed:?}");
    // A worker of skiff's by its way in is no machine beside it.
    let asked = vec![own_arrival("s1", "ORCH01", "its room is full")];
    let worker = (Proof::Key, true);
    let (answers, handed, marked) =
        arrivals_asked_own(made(), true, &[], worker, (asked, WEIGHED)).await;
    assert_eq!(worded(&answers), would_not(unweighed), "a worker's ask");
    assert!(handed.is_empty() && !marked, "nothing started: {handed:?}");
    // Nor is one weighed before both have said what they declare.
    let asked = vec![own_arrival("s1", "ORCH01", "its room is full")];
    let (answers, handed, marked) =
        arrivals_asked_own(made(), false, &[], keyed, (asked, WEIGHED)).await;
    assert_eq!(
        worded(&answers),
        would_not(unweighed),
        "machines that declare themselves no workers"
    );
    assert!(handed.is_empty() && !marked, "nothing started: {handed:?}");
}

// The other end chooses how often it asks, so the log says a few
// refusals while a link stands and then no more.
#[tokio::test]
async fn the_log_says_a_few_refusals_of_arrivals_weighed_while_a_link_stands() {
    let ungiven = SessionOwn {
        given: &[],
        ..WEIGHED
    };
    let asked: Vec<Start> = (1..=6)
        .map(|nth| own_arrival(&format!("p{nth}"), "ORCH01", "its room is full"))
        .collect();
    let before = crate::lines::said().len();
    let keyed = (Proof::Key, false);
    let (answers, _, _) =
        arrivals_asked_own(MadeBy::Kept("kestrel"), true, &[], keyed, (asked, ungiven)).await;
    assert_eq!(answers.len(), 6, "each is answered: {answers:?}");
    assert!(
        answers.iter().all(Result::is_err),
        "and each refused: {answers:?}"
    );
    let said = crate::lines::said();
    let refusals: Vec<&String> = said[before..]
        .iter()
        .filter(|line| line.contains("asked whether an arrival would be let here"))
        .collect();
    let last = "; no more of these is said while this link stands";
    assert_eq!(refusals.len(), 4, "four are said: {refusals:?}");
    assert!(
        refusals[3].ends_with(last) && !refusals[2].ends_with(last),
        "the fourth saying it is the last: {refusals:?}"
    );
}
