//! The tests of how a node reads a machine that holds it off for a
//! while. Such a machine says so in its way in's output at every dial,
//! and read out of reach all the same, as one lost does, so a person's
//! health read bad through every proof read that held a home off. Its
//! word is noted as each dial ends, apart from any refusal the node
//! keeps, and while the time it names stands the machine reads stopped
//! on that word to whoever asks the node, and out of reach still to
//! the node itself.

use super::*;

/// When it is `minutes` from now.
fn minutes_on(minutes: i64) -> jiff::Timestamp {
    jiff::Timestamp::now() + jiff::SignedDuration::from_mins(minutes)
}

/// The words wren refuses skiff's hello by while it holds it off until
/// `until`.
fn held_until(until: jiff::Timestamp) -> String {
    format!("skiff is held off until {until} by a word said on wren (mycelium hold-off)")
}

/// What a way in said as it ended, where the far end's own line was
/// `words`.
fn said_as(words: &str) -> refused::Said {
    refused::Said::HeldOff(format!("mycelium: {words}"))
}

/// What a way in to wren said as it ended, where wren's end said it
/// holds skiff off until `until`.
fn said_held(until: jiff::Timestamp) -> refused::Said {
    said_as(&held_until(until))
}

/// What tells each time a way in is dialled.
type Dials = mpsc::UnboundedReceiver<tokio::time::Instant>;

/// A way in to wren that says `said` each time, after wren's hello
/// where `greets`, whose link named its machine this run where
/// `named`.
fn way_saying(said: refused::Said, greets: bool, named: bool) -> (Saying, Dials) {
    let (dialled, dials) = mpsc::unbounded_channel();
    let way = Saying {
        said,
        named,
        ..Saying::gone(dialled, greets)
    };
    (way, dials)
}

/// A node of the realm `work` on skiff, its book kept in `dir`, that
/// keeps wren's record as a dropped link leaves it, and the holds its
/// ways in note.
fn node_in(dir: &Path) -> (Shared<Memory>, refused::Holds) {
    let mut given = bare("/nowhere/steer".into(), None);
    given.book = Book::at(dir.join("made.jsonl")).of_realm("work");
    let holds = given.refusals.holds.clone();
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let (shared, _) = Shared::of(
        Memory::default(),
        (membership.hello(), "/nowhere/node".into()),
        given,
        to_dial,
    );
    let mut wren = fenced("wren", &["remote"]);
    wren.state = Readiness::Unreachable;
    shared.store.put_machine(&wren).expect("wren is kept");
    (shared, holds)
}

/// How wren reads on `shared`: as a source of its health, among the
/// machines it answers, and to the node itself.
fn wren_reads(shared: &Shared<Memory>) -> (Value, facts::Machine, Readiness) {
    let wren = |machines: Vec<facts::Machine>| {
        (machines.into_iter())
            .find(|one| one.name == "wren")
            .expect("wren is among the machines")
    };
    let Ok(Response::Machines(machines)) = shared.answer(Request::Machines) else {
        panic!("the node says its machines");
    };
    let own = wren(shared.others());
    (shared.source_of(own.clone()), wren(machines), own.state)
}

// A proof read on 2026-12-07 held a home off a room for ten minutes,
// and the home's health read bad for all of them. The council on the
// first mend (000042): kept as a refusal in the store, the hold was
// forgotten as each dial's hello was admitted, so it read refused
// between the two, and it could write over a refusal of this node's.
#[test]
fn a_machine_that_holds_this_one_off_reads_stopped_until_a_dial_ends_without_its_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, holds) = node_in(dir.path());
    let until = minutes_on(10);
    let (way, _dials) = way_saying(said_held(until), true, true);
    let note = |said: Option<&refused::Said>, refused: bool| {
        hold_noted(&way, &holds, "skiff", (said, refused));
    };
    let began = jiff::Timestamp::now().as_second();
    note(Some(&said_held(until)), false);
    let (source, listed, own) = wren_reads(&shared);
    let held = held_until(until);
    assert_eq!(
        source,
        json!({"name": "wren", "state": "stopped", "why": held}),
        "held off, it is a source stopped on the far end's word"
    );
    let first = listed
        .stopped
        .expect("and stopped among the machines answered");
    assert_eq!((listed.state, &first.by), (Readiness::Stopped, &held));
    assert!(
        (began..=jiff::Timestamp::now().as_second()).contains(&first.since),
        "since the hold was first noted: {first:?}"
    );
    assert_eq!(
        own,
        Readiness::Unreachable,
        "the node itself reads it out of reach still, so work is placed and awaited as before"
    );

    // An admitted hello forgets what the store kept of a refusal, and
    // the next dial says the hold again, with a later time.
    let forgotten = shared.store.link_admitted("wren");
    forgotten.expect("a refusal is forgotten");
    let later = minutes_on(12);
    note(Some(&said_held(later)), false);
    let (_, listed, _) = wren_reads(&shared);
    let again = listed.stopped.expect("it reads stopped through the dial");
    assert_eq!(
        (again.by, again.since),
        (held_until(later), first.since),
        "said again, the hold stands since it was first noted"
    );

    note(None, false);
    let (source, listed, _) = wren_reads(&shared);
    assert_eq!(
        (&source["state"], listed.state, listed.stopped),
        (&json!("refused"), Readiness::Unreachable, None),
        "a dial that ends without the word ends the hold"
    );

    let another = held_until(until).replacen("skiff", "tern", 1);
    let elsewhere = held_until(until).replace("said on wren", "said on tern");
    let stopped = refused::Said::Stopped("mycelium-stopped: wren is TERMINATED".to_owned());
    for (said, refused, why) in [
        (said_held(minutes_on(-1)), false, "a time that has passed"),
        (
            said_held(minutes_on(31)),
            false,
            "one further off than a hold",
        ),
        (said_as(&another), false, "a hold of another machine"),
        (said_as(&elsewhere), false, "one said by another machine"),
        (said_held(until), true, "one over a link this node refused"),
        (stopped, false, "any other word"),
    ] {
        note(Some(&said_held(until)), false);
        note(Some(&said), refused);
        let (_, listed, _) = wren_reads(&shared);
        assert_eq!(
            listed.state,
            Readiness::Unreachable,
            "{why} holds nothing, and ends a hold noted before"
        );
    }
}

// The same council: the first mend's dial test replayed a far end that
// never said hello, where a real hold always comes over a link that
// came up; and nothing kept a hold from a link this node refused.
// Time stands still but for what the test waits on.
#[tokio::test(start_paused = true)]
async fn a_hold_is_taken_from_a_dial_whose_hello_was_admitted_and_none_this_node_refused() {
    for (realm, taken) in [("work", true), ("play", false)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let membership = Realm {
            name: realm.to_owned(),
            machine: "skiff".to_owned(),
        };
        let (store, refusals) = (Memory::default(), Refusals::default());
        let until = minutes_on(10);
        let (way, mut dials) = way_saying(said_held(until), true, true);
        let (_naming, named) = link::discovery::naming(1);
        let keeping = tokio::spawn(keep_linked(
            Arc::new(way),
            store.clone(),
            membership,
            (None, starting_in(dir.path()), refusals.clone()),
            Whose::Given(named),
            || false,
        ));
        dials.recv().await.expect("the link is dialled");
        tokio::time::timeout(PATIENCE, dials.recv())
            .await
            .expect("it is dialled again, as after any link that ended")
            .expect("the link is kept");
        keeping.abort();
        let noted = refusals.holds.of("wren", jiff::Timestamp::now());
        assert_eq!(
            noted.map(|(said, _)| said),
            taken.then(|| held_until(until)),
            "wren's hello said in the realm {realm}: a hold is noted only where this node \
             let the link in"
        );
        assert_eq!(
            store.admitted_at("wren").is_some(),
            taken,
            "the link came up first where it was let in, as a real hold's does"
        );
    }
}

// The same council: a hold said and not taken was dropped without a
// word, so the log showed the far end's line and a machine out of
// reach with nothing joining the two.
#[test]
fn a_hold_not_taken_is_said_once() {
    let holds = refused::Holds::default();
    let until = minutes_on(10);
    let (unnamed, _dials) = way_saying(said_held(until), true, false);
    let (named, _dials) = way_saying(said_held(until), true, true);
    for _ in 0..2 {
        hold_noted(&unnamed, &holds, "skiff", (Some(&said_held(until)), false));
        hold_noted(&named, &holds, "skiff", (Some(&said_held(until)), true));
    }
    assert_eq!(
        holds.of("wren", jiff::Timestamp::now()),
        None,
        "a way that names no machine has no hold taken, nor has a link this node refused"
    );
    let said = crate::lines::said();
    let times = |line: &str| said.iter().filter(|one| *one == line).count();
    let nameless = "a way in to a machine gone says its machine holds this one off, but no \
                    link over it named its machine this run, so it reads as it did";
    let refused = "wren said it holds this machine off, which isn't taken, so it reads as it \
                   did: this node refused its link itself";
    assert_eq!(
        (times(nameless), times(refused)),
        (1, 1),
        "each is said once, however often it is dialled: {said:?}"
    );
}
