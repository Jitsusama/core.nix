//! A run of the follower beside machines that pointed back from the
//! build a record names: when it waits, how long, and when it asks.

use std::io;

use super::tests::{Fake, HARNESS, MYCELIUM, PlayedMachine, at, refused, taken, took, whole};
use super::{Answered, Did, Line, Node, REFUSED, WAITED, follow};
use crate::take::{Kind, POINTED_BACK, TOOK, Take, Taken};

const OTHER: &str = "/nix/store/eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee-mycelium-0.1.0";

/// A node that says how other machines' takes ended, beside what a
/// [`Fake`] answers, and counts how often it was asked that.
struct Among {
    node: Fake,
    /// What it says of the others: nothing, where it doesn't answer.
    others: Option<Vec<(String, Taken)>>,
    read: u32,
}

impl Among {
    fn saying(others: &[(&str, Taken)], answers: impl IntoIterator<Item = Answered>) -> Self {
        let others = others.iter();
        Self {
            node: Fake::answering(answers),
            others: Some(
                others
                    .map(|(name, said)| ((*name).to_owned(), said.clone()))
                    .collect(),
            ),
            read: 0,
        }
    }
}

impl Node for Among {
    fn machine(&mut self) -> io::Result<(String, Option<Taken>)> {
        self.node.machine()
    }

    fn take(&mut self, machine: &str, take: &Take) -> io::Result<Answered> {
        self.node.take(machine, take)
    }

    fn others(&mut self) -> io::Result<Vec<(String, Taken)>> {
        self.read += 1;
        let others = self.others.clone();
        others.ok_or_else(|| io::Error::other("no node answers"))
    }
}

/// A machine's fact that it pointed back from the node's build.
fn back(seconds: i64) -> Taken {
    taken(Kind::Mycelium, MYCELIUM, POINTED_BACK, seconds)
}

/// A machine whose record names the node's build, followed at
/// `seconds` with `node`: the line of mycelium.
fn follows(played: &PlayedMachine, seconds: i64, node: &mut Among) -> Line {
    let mut lines = whole(follow(&played.given(seconds), node));
    lines.swap_remove(0)
}

fn played() -> PlayedMachine {
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    played
}

#[test]
fn a_build_two_machines_pointed_back_from_is_not_asked() {
    let played = played();
    let others = [("skiff", back(1)), ("osprey", back(2)), ("tern", back(3))];
    let mut node = Among::saying(&others, []);
    let line = follows(&played, 10, &mut node);
    assert_eq!(node.node.asked(), [], "its node is asked for nothing");
    assert_eq!(
        (line.did, line.ended.as_deref(), line.asks),
        (Did::Nothing, Some(WAITED), Some(1)),
        "it waits, and the wait counts as an ask: {line:?}"
    );
    assert_eq!(
        line.why.as_deref(),
        Some("osprey and skiff pointed back from it"),
        "naming two of them"
    );
    assert!(!line.failed(), "a wait fails no run");
    let kept = played.kept(Kind::Mycelium);
    assert_eq!(
        (kept.asks, kept.ended.as_str(), kept.at),
        (1, WAITED, at(10).to_string()),
        "kept, so the run after doesn't weigh them again at once"
    );
}

#[test]
fn one_machine_that_pointed_back_holds_nobody() {
    let played = played();
    // One machine twice, this machine itself, one that took it, one
    // that pointed back from another build and one from a harness.
    let others = [
        ("skiff", back(1)),
        ("skiff", back(2)),
        ("kestrel", back(3)),
        ("osprey", taken(Kind::Mycelium, MYCELIUM, TOOK, 4)),
        ("tern", taken(Kind::Mycelium, OTHER, POINTED_BACK, 5)),
        ("heron", taken(Kind::Harness, MYCELIUM, POINTED_BACK, 6)),
    ];
    let mut node = Among::saying(&others, [took(Kind::Mycelium, MYCELIUM, 11)]);
    let line = follows(&played, 10, &mut node);
    assert_eq!(
        (line.did, line.ended.as_deref()),
        (Did::Asked, Some(TOOK)),
        "one other machine's word is not two: {line:?}"
    );
}

#[test]
fn a_node_that_says_nothing_of_others_is_still_asked() {
    let played = played();
    let mut node = Among {
        others: None,
        ..Among::saying(&[], [took(Kind::Mycelium, MYCELIUM, 11)])
    };
    let line = follows(&played, 10, &mut node);
    assert_eq!((line.did, line.ended.as_deref()), (Did::Asked, Some(TOOK)));
    assert_eq!(node.read, 1, "it was asked of the others once");
}

#[test]
fn a_wait_is_weighed_again_at_a_gap_that_doubles_and_ends_when_they_say_otherwise() {
    let played = played();
    let others = [("skiff", back(1)), ("osprey", back(2))];
    follows(&played, 0, &mut Among::saying(&others, []));

    // Each pair is when a run comes and whether it weighs the others:
    // a minute after the first wait, two after the second.
    for (seconds, weighs) in [(59, false), (60, true), (179, false), (180, true)] {
        let mut node = Among::saying(&others, []);
        let line = follows(&played, seconds, &mut node);
        assert_eq!(node.read == 1, weighs, "at {seconds}s: {line:?}");
        assert_eq!(node.node.asked(), [], "and asks its node nothing");
        if !weighs {
            let why = line.why.as_deref().unwrap_or_default();
            assert!(why.ends_with("after its last wait"), "says so: {why}");
        }
    }
    assert_eq!(played.kept(Kind::Mycelium).asks, 3, "each wait is counted");

    // One of the two took another build since: the node is asked, and
    // a refusal goes on from the same count.
    let fewer = [
        ("skiff", back(1)),
        ("osprey", taken(Kind::Mycelium, OTHER, TOOK, 400)),
    ];
    let mut node = Among::saying(&fewer, [refused()]);
    let line = follows(&played, 420, &mut node);
    assert_eq!(node.node.asked(), [(Kind::Mycelium, MYCELIUM)]);
    assert_eq!((line.ended.as_deref(), line.asks), (Some(REFUSED), Some(4)));
}

#[test]
fn a_harness_is_followed_past_a_build_of_mycelium_that_waits() {
    let played = played();
    played.names(Kind::Harness, HARNESS);
    let others = [("skiff", back(1)), ("osprey", back(2))];
    let mut node = Among::saying(&others, [took(Kind::Harness, HARNESS, 11)]);
    let lines = whole(follow(&played.given(10), &mut node));
    assert_eq!(lines[0].ended.as_deref(), Some(WAITED));
    assert_eq!(
        (lines[1].did, lines[1].ended.as_deref()),
        (Did::Asked, Some(TOOK)),
        "a wait holds no other kind back: {lines:?}"
    );
}
