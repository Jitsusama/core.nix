//! What the look says of the machine it eases: its name.
//!
//! Four whys speak of the easing machine itself: its record of
//! carries not read, a carry it refused before it asked any machine,
//! a carry of its that failed at another, and no machine to carry
//! to. Each case eases osprey and holds the why whole, so whoever
//! reads it on another machine knows which one is meant.

use super::looser::{on_osprey, osprey_keeps, over_on_osprey};
use super::*;

/// Osprey, over, with tern beside it, lightly loaded.
fn with_tern() -> [Machine; 2] {
    [machine("osprey", 86.0), machine("tern", 4.6)]
}

/// Why osprey's look carries its one session nowhere, tern beside it
/// and none carried within the day, where the record of carries
/// holds `failed` as a carry of osprey's node that failed.
fn kept_by(failed: Failed) -> String {
    let realm = with_tern();
    let mut history = over_on_osprey(&realm);
    history.kept_eases(Ok(0));
    history.failed(vec![failed]);
    osprey_keeps(&realm, on_osprey(Kind::Fence), &history)
}

#[test]
fn a_record_of_carries_not_read_is_said_of_the_easing_machine_by_name() {
    let realm = with_tern();
    assert_eq!(
        osprey_keeps(&realm, on_osprey(Kind::Fence), &over_on_osprey(&realm)),
        "the carries kept on osprey haven't been read, so how many it carried within the \
         day can't be told",
        "wanted the record not read said of osprey by name"
    );
}

#[test]
fn a_start_refused_before_any_machine_was_asked_is_said_of_the_easing_machine_by_name() {
    let refused = Failed {
        to: "tern".to_owned(),
        step: START_UNSENT.to_owned(),
        at: ago(5),
        arose: Some(Arose::Here),
    };
    assert_eq!(
        kept_by(refused),
        format!(
            "\"a carry from osprey failed at its start at {}, before any machine was \
             asked, so none is carried within 30 minutes of that\"",
            ago(5)
        ),
        "wanted the start osprey's node refused said of osprey by name"
    );
}

#[test]
fn a_carry_that_failed_at_another_machine_is_said_of_the_easing_machine_by_name() {
    let failed = Failed {
        to: "tern".to_owned(),
        step: Step::Start.name().to_owned(),
        at: ago(5),
        arose: None,
    };
    assert_eq!(
        kept_by(failed),
        format!(
            "\"a carry from osprey to tern failed at its start at {}, so none is carried \
             to tern within 30 minutes of that\"",
            ago(5)
        ),
        "wanted the carry that failed at tern said of osprey and of tern by name"
    );
}

// Tern is the one machine with room, and a session came to osprey
// from it within the hour, so none goes back there.
#[test]
fn no_machine_to_carry_to_is_said_of_the_easing_machine_by_name() {
    let realm = with_tern();
    let mut history = over_on_osprey(&realm);
    history.kept_eases(Ok(0));
    history.moved(Moved {
        session: "s0".to_owned(),
        from: "tern".to_owned(),
        to: "osprey".to_owned(),
        at: ago(59),
        eases: true,
    });
    assert_eq!(
        osprey_keeps(&realm, on_osprey(Kind::Fence), &history),
        "no machine with room is a peer or a worker named on osprey taking carries it may \
         carry to, with facts fresh enough to place by, that no session came from within \
         the hour",
        "wanted no machine to carry to said of osprey by name"
    );
}
