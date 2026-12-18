//! A pass ahead asked sent and what came of it, as the socket reads
//! and writes each: the ask names its hypha, its session and the
//! machine the session will land on, and the answer says exactly
//! one of the pass that stands there and why none was due.

use serde_json::json;

use super::relayed_ended::{answered_back, asked_back};
use crate::wire::{SendAhead, SentAhead};

/// The ask these cases name.
fn asked(quest: &str, session: &str, to: &str) -> SendAhead {
    SendAhead {
        quest: quest.to_owned(),
        session: session.to_owned(),
        to: to.to_owned(),
    }
}

#[test]
fn a_pass_asked_sent_is_read_and_written_as_the_protocol_writes_it() {
    let said = json!({"SendAhead": {
        "quest": "QEST-20261112-HARBOR",
        "session": "0193-ab",
        "to": "tern",
    }});

    assert_eq!(asked_back(&said), said, "wanted it written as it was read");
}

// A name a path could be made of, one past its bound and none at
// all are each refused whole: read as naming none, an ask would be
// taken for another hypha, session or machine than the one meant.
#[test]
fn a_pass_asked_by_a_name_that_is_none_or_past_its_bound_keeps_no_bounds() {
    let longest = "a".repeat(SendAhead::NAME);
    assert!(
        asked(&longest, &longest, &longest).bounded(),
        "three names at their bound are refused"
    );
    let past = "a".repeat(SendAhead::NAME + 1);
    for amiss in ["", "../harbour", "a b", "a\nb", "-rf", past.as_str()] {
        for (quest, session, to) in [
            (amiss, "0193-ab", "tern"),
            ("HARBOR", amiss, "tern"),
            ("HARBOR", "0193-ab", amiss),
        ] {
            assert!(
                !asked(quest, session, to).bounded(),
                "an ask of {quest:?}, {session:?} to {to:?} keeps its bounds"
            );
        }
    }
}

#[test]
fn a_pass_that_stands_is_written_with_its_number_alone() {
    let stands = serde_json::to_value(crate::wire::Response::SentAhead(SentAhead::stands(4)));

    let said = stands.expect("the answer is written as JSON");

    assert_eq!(
        said,
        json!({"SentAhead": {"pass": 4}}),
        "a pass that stands says a why, or no number"
    );
    assert_eq!(
        answered_back(&said),
        said,
        "it isn't read as it was written"
    );
    assert!(SentAhead::stands(4).says_one(), "one pass is more than one");
}

#[test]
fn no_pass_due_is_written_with_its_why_alone_cut_to_its_bound() {
    let none = SentAhead::none("its scratch holds nothing to send");

    let said = serde_json::to_value(crate::wire::Response::SentAhead(none.clone()));

    assert_eq!(
        said.expect("the answer is written as JSON"),
        json!({"SentAhead": {"why": "its scratch holds nothing to send"}}),
        "no pass due says a pass, or no why"
    );
    assert!(none.says_one(), "one why is more than one");
    let long = SentAhead::none(&format!("its scratch\n{}", "holds nothing ".repeat(400)));
    let why = long.why.as_deref().unwrap_or_default();
    assert!(
        long.says_one() && why.chars().count() <= SentAhead::WHY_MOST,
        "a why past its bound is said whole: {} characters",
        why.chars().count()
    );
    assert!(
        !why.contains('\n'),
        "a control character is said as itself: {why:?}"
    );
}

// What says both, neither, a pass numbered nothing or a why past
// its bound is no answer to a pass asked sent: whoever reads it
// fails the pass, and never takes it as one that stands.
#[test]
fn an_answer_that_says_both_or_neither_or_past_its_bounds_says_no_one_thing() {
    let both = SentAhead {
        pass: Some(4),
        why: Some("none was due".to_owned()),
    };
    let unnumbered = SentAhead::stands(0);
    let wordy = SentAhead {
        pass: None,
        why: Some("w".repeat(SentAhead::WHY_MOST + 1)),
    };
    for (amiss, what) in [
        (both, "both"),
        (SentAhead::default(), "neither"),
        (unnumbered, "a pass numbered nothing"),
        (wordy, "a why past its bound"),
    ] {
        assert!(
            !amiss.says_one(),
            "an answer that says {what} says one thing"
        );
    }
}

// A later build may say a key more of either: what this build reads
// stands, and the key is not written back.
#[test]
fn a_key_from_later_is_read_past_in_the_ask_and_in_its_answer() {
    let asked = json!({"SendAhead": {
        "quest": "HARBOR", "session": "0193-ab", "to": "tern", "whole": true,
    }});
    let answered = json!({"SentAhead": {"pass": 4, "bytes": 512}});

    assert_eq!(
        asked_back(&asked),
        json!({"SendAhead": {"quest": "HARBOR", "session": "0193-ab", "to": "tern"}}),
        "wanted what this build reads of the ask, and no key it doesn't"
    );
    assert_eq!(
        answered_back(&answered),
        json!({"SentAhead": {"pass": 4}}),
        "wanted what this build reads of the answer, and no key it doesn't"
    );
}
