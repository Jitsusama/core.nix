//! The rules a command reckons a sprout is judged by, under a node
//! that gives no answer of what it guards.

use crate::declared::{Declared, PrefersIn};
use crate::guarded::Guarded;
use crate::placement::Need;

/// What a machine declares that always reaches `network` and
/// prefers the cloud for work said to build.
fn preferring(network: &str) -> Declared {
    Declared {
        reach: vec![network.to_owned()],
        prefers_in: vec![PrefersIn {
            folders: Vec::new(),
            words: vec!["build".to_owned()],
            prefers: vec![Need::Cloud],
            begins_in: None,
            told: None,
        }],
        ..Declared::default()
    }
}

// Our council 000017: a node rules a sprout begun on its machine by
// its own word, which always answers, and a command asks the same
// rules only to tell where its node began one. A command that read
// no answer and dropped the preference told a move its node made
// as a folder the machine lacked. So the preference is given up by
// a reach only where the node named that network, or it is the one
// the source names, which the case after this holds: a command that
// read none keeps it, and offers the folder it moves a sprout to
// beside the one it was judged to.
#[test]
fn a_sprout_keeps_its_preference_on_a_machine_that_says_a_reach_unless_its_node_named_it() {
    let said = preferring("cove");
    let kept = |guarded: &Guarded| said.sprouts_ruled_by(guarded).1.len();
    assert_eq!(
        kept(&Guarded::of(&["cove"])),
        0,
        "dropped on a worker, which a reach makes it where the node named that network"
    );
    assert_eq!(
        kept(&Guarded::of(&[])),
        1,
        "kept on one of the person's own, to a node that guards nothing"
    );
    assert_eq!(
        kept(&Guarded::of_no_node()),
        1,
        "and kept where no node answered"
    );
}

// A lead's ruling of 12 December 2026: the one network the source
// names stays guarded until every node's start names it, whatever a
// node answers or doesn't, so a machine that reaches only that one
// is judged as it was. It is given a worker's standing under every
// answer and under none, which the preference dropped shows.
#[test]
fn the_one_network_the_source_names_gives_a_workers_standing_under_any_answer_and_none() {
    let said = preferring(crate::guarded::ALWAYS);
    let answers = [
        Guarded::of(&["cove"]),
        Guarded::of(&[]),
        Guarded::of_no_node(),
    ];
    for guarded in &answers {
        assert!(
            guarded.holds(crate::guarded::ALWAYS),
            "guarded whatever was answered: {guarded:?}"
        );
        assert_eq!(
            said.sprouts_ruled_by(guarded).1.len(),
            0,
            "so the preference is dropped, as on a worker: {guarded:?}"
        );
    }
}
