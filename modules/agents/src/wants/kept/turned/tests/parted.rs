//! The cases of an answer whose ask left before its session said
//! how it took it: what is read of it after, and for how long.

use serde_json::{Value, json};

use super::super::super::tests::{AT, NOON, answered_unheard, asks, served};
use super::super::super::{Gave, Heard, Kept};
use super::{FIRST, WHY, making, question, steered, went};
use crate::receipts;

/// An hour, for as long as a word on such an answer is waited for.
const HOUR: i64 = 60 * 60 * 1000;

/// The line of an answer SKIFF turned back to an ask it asks no
/// more, its why being `WHY`.
fn lowered() -> String {
    "agents: SKIFF turned back an answer of the person's to an ask it asks no more: 18 \
     letters of why"
        .to_owned()
}

/// SKIFF's ask, answered and taken by the node under `FIRST`, gone
/// five milliseconds past noon as its session asks it no more,
/// nothing said of that answer yet.
pub(super) fn left_answered() -> Kept {
    let (mut kept, _) = steered(FIRST);
    let (rows, lines) = making(&mut kept, &[], &[], NOON + 5);
    assert_eq!(
        (rows, lines),
        (
            Vec::new(),
            vec![format!(
                "agents: SKIFF's question at {AT} left: answered by the person and taken"
            )]
        ),
        "an ask he answered didn't leave as answered"
    );
    kept
}

/// A session lowers its ask and only then reads his answer to it,
/// so what it says of that answer comes after the ask left: the
/// common order, and until this nothing read it, so an answer its
/// session took nothing of was said nowhere (main, 2026-12-18). It
/// is said once, by the session alone, as one read while the ask
/// left is.
#[test]
fn an_answer_turned_back_after_its_ask_left_is_said_once() {
    let mut kept = left_answered();
    let talks = [went(FIRST, "failed", WHY)];
    let (rows, lines) = making(&mut kept, &[], &talks, NOON + 6);
    assert_eq!(
        (rows, lines),
        (Vec::new(), vec![lowered()]),
        "an answer turned back after its ask left was said otherwise, or not at all"
    );
    let (_, lines) = making(&mut kept, &[], &talks, NOON + 7);
    assert_eq!(lines, Vec::<String>::new(), "one receipt was said twice");
}

/// One its session took is what the leaving already said, so the
/// receipt is read and nothing more is said, then or an hour on.
#[test]
fn one_its_session_took_after_its_ask_left_is_said_by_nothing() {
    let mut kept = left_answered();
    let talks = [went(FIRST, "delivered", "")];
    let (_, lines) = making(&mut kept, &[], &talks, NOON + 6);
    assert_eq!(lines, Vec::<String>::new(), "a taking was said");
    let (_, lines) = making(&mut kept, &[], &talks, NOON + 5 + HOUR);
    assert_eq!(lines, Vec::<String>::new(), "a taking read was waited on");
}

/// One its session took while its ask stood has been read, and the
/// ask may stand on until that session ends, its receipts going
/// with it: the ask leaves with nothing to wait for, and an hour on
/// nothing says its session said nothing.
#[test]
fn one_its_session_took_while_its_ask_stood_is_waited_on_by_nothing() {
    let (mut kept, made) = steered(FIRST);
    let talks = [went(FIRST, "delivered", "")];
    let _ = making(&mut kept, &made, &talks, NOON + 3);
    let (_, lines) = making(&mut kept, &[], &[], NOON + 5);
    assert_eq!(
        lines,
        [format!(
            "agents: SKIFF's question at {AT} left: answered by the person and taken"
        )],
        "an ask he answered didn't leave as answered"
    );
    let (_, lines) = making(&mut kept, &[], &[], NOON + 5 + HOUR);
    assert_eq!(
        lines,
        Vec::<String>::new(),
        "a taking read while its ask stood was waited on"
    );
}

/// A word that never comes is waited for an hour, a receipt
/// following its steer in seconds, and the journal says once that
/// it is read no more, so the hour counts it; what comes later is
/// said by nothing.
#[test]
fn one_nothing_is_said_of_in_an_hour_is_said_once_and_read_no_more() {
    let mut kept = left_answered();
    let (_, lines) = making(&mut kept, &[], &[], NOON + 4 + HOUR);
    assert_eq!(lines, Vec::<String>::new(), "it was let go before the hour");
    let (_, lines) = making(&mut kept, &[], &[], NOON + 5 + HOUR);
    assert_eq!(
        lines,
        [
            "agents: SKIFF said nothing in an hour of an answer of the person's to an ask it \
          asks no more, and what it says of it later is not read"
        ],
        "an answer nothing was said of in an hour went unsaid"
    );
    let talks = [went(FIRST, "failed", WHY)];
    let (_, lines) = making(&mut kept, &[], &talks, NOON + 6 + HOUR);
    assert_eq!(lines, Vec::<String>::new(), "one read no more was read");
}

/// One read as turned back in the very making its ask left is said
/// there, and is not kept apart to be said again.
#[test]
fn one_counted_as_its_ask_left_is_said_no_second_time() {
    let (mut kept, _) = steered(FIRST);
    let talks = [went(FIRST, "failed", WHY)];
    let (_, lines) = making(&mut kept, &[], &talks, NOON + 5);
    assert_eq!(
        lines,
        [
            format!("agents: SKIFF's question at {AT} left: its session asks it no more"),
            lowered()
        ],
        "an answer turned back as its ask left"
    );
    let (_, lines) = making(&mut kept, &[], &talks, NOON + 6);
    assert_eq!(lines, Vec::<String>::new(), "it was said a second time");
    // The hour's line of the record it left is said then, and is none of this.
    let (_, lines) = making(&mut kept, &[], &talks, NOON + 6 + HOUR);
    let waited: Vec<&String> = lines
        .iter()
        .filter(|line| line.contains("said nothing"))
        .collect();
    assert_eq!(
        waited,
        Vec::<&String>::new(),
        "it was waited on for an hour"
    );
}

/// An answer kept and handed later goes under a talk of the
/// daemon's own, and its ask leaves as its session reads it: what
/// that session says of the handing after is read the same way.
#[test]
fn a_kept_answer_handed_later_is_read_after_its_ask_left_too() {
    let asked = [asks("SKIFF", AT, "aa")];
    let mut kept = answered_unheard("aa");
    let _ = served(&mut kept, &asked, Heard::Unheard, NOON + 3);
    let _ = kept.given("SKIFF", &Gave::Took);
    let (rows, _) = making(&mut kept, &[], &[], NOON + 4);
    assert_eq!(
        rows,
        Vec::<Value>::new(),
        "its ask stands though its session asks it no more"
    );
    let talks = [went(&receipts::minted(NOON + 3), "failed", WHY)];
    let (_, lines) = making(&mut kept, &[], &talks, NOON + 5);
    assert_eq!(
        lines,
        [lowered()],
        "a handing turned back after its ask left"
    );
}

/// An ask said otherwise is another ask, which no answer of his
/// was turned back from, so its mark and its talks go: the answer
/// he gave to what it said before is read apart, as one to an ask
/// its session asks no more.
#[test]
fn an_answer_to_what_an_ask_said_before_is_read_apart() {
    let (mut kept, _) = steered(FIRST);
    let reworded = [asks("SKIFF", AT, "bb")];
    let _ = making(&mut kept, &reworded, &[], NOON + 5);
    let talks = [went(FIRST, "failed", WHY)];
    let (rows, lines) = making(&mut kept, &reworded, &talks, NOON + 6);
    assert_eq!(lines, [lowered()], "an answer to what it said before");
    assert_eq!(
        rows[0]["turnedBack"],
        json!(null),
        "the ask it says now bears a mark of an answer to another"
    );
}

/// No more than thirty-two are waited on: the oldest goes as one
/// more comes, and the journal says so, as of one an hour old.
#[test]
fn the_thirty_third_waited_on_lets_the_oldest_go_and_says_so() {
    let mut kept = Kept::default();
    let named = |at: i64| format!("SKIFF{at}");
    let talk = |at: i64| format!("answer-{}-1", NOON + at);
    for at in 0..33 {
        let made = [asks(&named(at), AT, "aa")];
        let _ = making(&mut kept, &made, &[], NOON + at);
        kept.took(&named(at), &question(), Some(&talk(at)));
    }
    let (_, lines) = making(&mut kept, &[], &[], NOON + 40);
    let crowded: Vec<&String> = lines
        .iter()
        .filter(|line| !line.contains(" left: "))
        .collect();
    assert_eq!(
        crowded,
        [
            "agents: SKIFF0 said nothing yet of an answer of the person's to an ask it asks no \
          more, and what it says of it later is not read: more than 32 such are waited on"
        ],
        "the oldest of thirty-three wasn't let go, or went unsaid"
    );
    let failed = |at: i64| {
        json!({"address": named(at).to_lowercase(), "id": talk(at),
            "lines": [{"stage": "failed", "why": WHY}]})
    };
    let (_, lines) = making(&mut kept, &[], &[failed(0), failed(32)], NOON + 41);
    assert_eq!(
        lines,
        [
            "agents: SKIFF32 turned back an answer of the person's to an ask it asks no more: 18 \
          letters of why"
        ],
        "the newest wasn't read, or the oldest still was"
    );
}
