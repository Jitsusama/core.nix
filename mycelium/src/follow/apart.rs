//! A run of the follower on a machine whose node took a build of
//! mycelium a while ago: how long it asks for no other, what holds it
//! and what doesn't.

use std::io;

use super::tests::{Fake, HARNESS, MYCELIUM, PlayedMachine, taken, took, whole};
use super::{Answered, Did, Line, Node, REFUSED, follow};
use crate::take::{Kind, POINTED_BACK, TOOK, Take, Taken};

const BEFORE: &str = "/nix/store/eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee-mycelium-0.1.0";

/// A node whose `taken` fact is `said`, answering a take as a
/// [`Fake`] does.
struct Saying {
    node: Fake,
    said: Taken,
}

impl Saying {
    fn of(said: Taken, answers: impl IntoIterator<Item = Answered>) -> Self {
        let node = Fake::answering(answers);
        Self { node, said }
    }
}

impl Node for Saying {
    fn machine(&mut self) -> io::Result<(String, Option<Taken>)> {
        Ok(("kestrel".to_owned(), Some(self.said.clone())))
    }

    fn take(&mut self, machine: &str, take: &Take) -> io::Result<Answered> {
        self.node.take(machine, take)
    }
}

/// A machine whose record names the node's build, and whose follower
/// kept that the build before it `ended` so at the tests' first second.
fn played(ended: &str) -> PlayedMachine {
    let played = PlayedMachine::new();
    played.keeps((Kind::Mycelium, BEFORE), 1, ended, 0);
    played.names(Kind::Mycelium, MYCELIUM);
    played
}

/// The line of mycelium of a run at `seconds` with `node`.
fn follows(played: &PlayedMachine, seconds: i64, node: &mut dyn Node) -> Line {
    let mut lines = whole(follow(&played.given(seconds), node));
    lines.swap_remove(0)
}

#[test]
fn a_build_is_asked_no_sooner_than_an_hour_after_the_last_its_follower_kept_taken() {
    let played = played(TOOK);
    let mut node = Fake::answering([]);
    let line = follows(&played, 3599, &mut node);
    assert_eq!(node.asked(), [], "its node is asked for nothing");
    assert_eq!(
        (line.did, line.why.as_deref()),
        (
            Did::Nothing,
            Some(
                "its node took a build 59 minutes ago, and takes the next no sooner than 60 after"
            )
        ),
        "{line:?}"
    );
    assert!(!line.failed(), "which fails no run");
    assert_eq!(
        played.kept(Kind::Mycelium).path.to_str(),
        Some(BEFORE),
        "and nothing is kept of the build it didn't ask for"
    );

    let mut node = Fake::answering([took(Kind::Mycelium, MYCELIUM, 3601)]);
    let line = follows(&played, 3600, &mut node);
    assert_eq!(node.asked(), [(Kind::Mycelium, MYCELIUM)], "the hour on");
    assert_eq!((line.did, line.ended.as_deref()), (Did::Asked, Some(TOOK)));
}

#[test]
fn its_nodes_own_word_of_a_take_holds_it_where_its_follower_kept_none() {
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    let said = taken(Kind::Mycelium, BEFORE, TOOK, 600);
    let mut node = Saying::of(said.clone(), []);
    let line = follows(&played, 4199, &mut node);
    assert_eq!(node.node.asked(), [], "a take by hand counts: {line:?}");
    assert_eq!(line.did, Did::Nothing);

    let mut node = Saying::of(said, [took(Kind::Mycelium, MYCELIUM, 4201)]);
    let line = follows(&played, 4200, &mut node);
    assert_eq!((line.did, line.ended.as_deref()), (Did::Asked, Some(TOOK)));
}

#[test]
fn the_later_of_the_two_is_the_last_take() {
    let played = played(TOOK);
    let mut node = Saying::of(taken(Kind::Mycelium, BEFORE, TOOK, 1800), []);
    let line = follows(&played, 3700, &mut node);
    assert_eq!(node.node.asked(), [], "its node's word is the later");
    let why = line.why.as_deref().unwrap_or_default();
    assert!(
        why.starts_with("its node took a build 31 minutes ago"),
        "{why}"
    );
}

#[test]
fn only_a_take_that_took_at_a_time_read_and_past_holds_the_next() {
    let held = follows(&played(TOOK), 60, &mut Fake::answering([]));
    assert_eq!(held.did, Did::Nothing, "one that took holds: {held:?}");

    for ended in [POINTED_BACK, REFUSED] {
        let played = played(ended);
        let mut node = Fake::answering([took(Kind::Mycelium, MYCELIUM, 61)]);
        let line = follows(&played, 60, &mut node);
        assert_eq!(
            (line.did, line.ended.as_deref()),
            (Did::Asked, Some(TOOK)),
            "after one that {ended}: {line:?}"
        );
    }

    // Kept as taken two hours from now, and said by its node at no
    // time that reads.
    let played = PlayedMachine::new();
    played.keeps((Kind::Mycelium, BEFORE), 1, TOOK, 7200);
    played.names(Kind::Mycelium, MYCELIUM);
    let mut said = taken(Kind::Mycelium, BEFORE, TOOK, 0);
    said.at = "no time".to_owned();
    let mut node = Saying::of(said, [took(Kind::Mycelium, MYCELIUM, 61)]);
    let line = follows(&played, 60, &mut node);
    assert_eq!((line.did, line.ended.as_deref()), (Did::Asked, Some(TOOK)));
}

#[test]
fn a_harness_is_slowed_by_no_take_and_its_take_slows_no_build_of_mycelium() {
    let played = played(TOOK);
    played.names(Kind::Harness, HARNESS);
    let mut node = Fake::answering([took(Kind::Harness, HARNESS, 61)]);
    let lines = whole(follow(&played.given(60), &mut node));
    assert_eq!(lines[0].did, Did::Nothing, "mycelium waits: {lines:?}");
    assert_eq!(
        (lines[1].did, lines[1].ended.as_deref()),
        (Did::Asked, Some(TOOK)),
        "and the harness is asked the same run"
    );

    // The node's last take was a harness, a minute ago, and nothing is
    // kept of a build of mycelium: the build is asked.
    let played = PlayedMachine::new();
    played.names(Kind::Mycelium, MYCELIUM);
    let last = taken(Kind::Harness, HARNESS, TOOK, 0);
    let mut node = Saying::of(last, [took(Kind::Mycelium, MYCELIUM, 61)]);
    let line = follows(&played, 60, &mut node);
    assert_eq!((line.did, line.ended.as_deref()), (Did::Asked, Some(TOOK)));
}

#[test]
fn a_take_by_hand_of_the_build_a_record_names_is_followed_inside_the_hour() {
    let played = played(TOOK);
    let held = follows(&played, 90, &mut Fake::answering([]));
    assert_eq!(
        held.did,
        Did::Nothing,
        "the follower asks nothing: {held:?}"
    );

    let mut node = Saying::of(taken(Kind::Mycelium, MYCELIUM, TOOK, 100), []);
    let line = follows(&played, 120, &mut node);
    assert_eq!(
        (line.did, line.ended.as_deref()),
        (Did::Settled, Some(TOOK)),
        "what its node says of the record's build is kept as ever: {line:?}"
    );
}
