//! What a carry does once its wait for a start to run has run out
//! while that start's arrival still runs where it went.
//!
//! An arrival fetches its session's trees before pi takes the
//! session up, and nothing of the quest crosses meanwhile, so the
//! wait that begins again as the quest crosses can run out on one
//! that is only slow. Only the node of the machine it went to can say
//! that the hold the start made still runs, so the carry asks it, as
//! the wait runs out, whether the arrival began no session, of each
//! start not seen to run whose pi hasn't ended there, and waits
//! afresh where that node's no is one of a hold that runs.
//!
//! An arrival that refuses the work it was handed ends within
//! seconds and begins no session, and its session then runs on
//! neither machine for as long as the carry waits to see it run. So
//! the carry asks that node the same as the wait goes on, each ten
//! seconds of it, and fails at once where that node says the arrival
//! began no session, saying that its failure arose there.

use super::*;

/// Tern's no of an arrival whose hold `h1` there still runs, whole.
const RUNS: &str = "tern can't say that arrival began no session: the hold h1 here, running, is \
                    its arrival's or names it";

/// What each ask is answered: tern's no of a hold that runs where
/// `runs` says so, and nothing where it doesn't.
fn said(runs: &[bool]) -> Vec<Option<String>> {
    (runs.iter())
        .map(|runs| runs.then(|| RUNS.to_owned()))
        .collect()
}

/// The realm with NAPS02 started on tern and never seen to run there,
/// each ask after its arrival answered as `runs` says in turn.
pub(super) fn slow(runs: &[bool]) -> Realm {
    Realm {
        silent: ["s-naps02"].map(str::to_owned).into(),
        arrival_said: said(runs),
        ..realm()
    }
}

/// The sessions whose arrival `realm` was asked after, in order.
pub(super) fn asked_after(realm: &Realm) -> Vec<&str> {
    (realm.asked_arrival.iter())
        .map(|(session, _)| session.as_str())
        .collect()
}

#[test]
fn a_start_whose_arrival_still_runs_is_waited_for_afresh_each_time_its_wait_runs_out() {
    let mut realm = slow(&[true, true, false]);
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(
        asked_after(&realm),
        ["s-naps02"; 3],
        "asked after as each wait ran out, and of no start that runs: {lines:?}"
    );
    assert_eq!(
        realm.afreshes, 3,
        "one wait for the starts, and one more for each yes"
    );
    assert_eq!(
        done,
        Err(Failed { step: Step::Answer }),
        "failed once its arrival is said to run no more: {lines:?}"
    );
    assert!(
        last_said(&lines).contains("NAPS02 started on tern but isn't running there yet"),
        "in the words of a start never seen to run: {lines:?}"
    );
}

#[test]
fn a_start_is_asked_after_by_the_hold_its_start_was_answered_with() {
    let mut realm = slow(&[false]);
    let (_, lines) = carried(&mut realm, "tern");
    assert_eq!(
        realm.asked_arrival,
        [("s-naps02".to_owned(), "h1".to_owned())],
        "by its session's id and the hold tern answered: {lines:?}"
    );
}

#[test]
fn a_wait_begun_afresh_for_an_arrival_says_whose_and_who_says_so() {
    let mut realm = slow(&[true, false]);
    let (_, lines) = carried(&mut realm, "tern");
    let said: Vec<&str> = (lines.iter())
        .filter_map(|line| line["said"].as_str())
        .filter(|said| said.contains("still arriving"))
        .collect();
    assert_eq!(
        said,
        [
            "NAPS02 still arriving on tern, as tern's node says of its own holds, so the wait \
          to see each run there begins again"
        ],
        "said once, as the wait began afresh: {lines:?}"
    );
}

#[test]
fn a_carry_goes_through_once_the_starts_waited_for_afresh_run() {
    // Every look of the first wait fails, so no start is seen to run
    // by its end, the one begun from a done file left there among
    // them; those of the wait begun afresh read.
    let mut realm = Realm {
        unread: 4,
        afresh: 3,
        arrival_said: said(&[true]),
        ..realm()
    };
    let (done, lines) = carried(&mut realm, "tern");
    assert!(
        done.is_ok(),
        "carried, a look of the wait begun afresh seeing each run: {lines:?}"
    );
    assert_eq!(
        asked_after(&realm),
        ["s-busy01", "s-naps02", "s-gone"],
        "each start not seen to run asked after, once: {lines:?}"
    );
}

#[test]
fn an_arrival_that_runs_past_the_waits_longest_fails_its_carry() {
    // A wait begun afresh that has no more to give ends at once.
    let mut realm = Realm {
        afresh: 0,
        ..slow(&[true])
    };
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(
        done,
        Err(Failed { step: Step::Answer }),
        "failed, however its arrival runs: {lines:?}"
    );
    assert_eq!(
        asked_after(&realm),
        ["s-naps02"],
        "and asked after no more once the wait gives nothing: {lines:?}"
    );
}

#[test]
fn a_no_of_anything_but_a_hold_that_runs_begins_no_wait_afresh() {
    for no in [
        "tern can't say that arrival began no session: the hold h1 here, parked, is its \
         arrival's or names it",
        "tern says nothing of a hold its book keeps no arrival's start of from the machine \
         that asks",
        "running, is its arrival's or names it, said an older node",
    ] {
        let mut realm = Realm {
            arrival_said: vec![Some(no.to_owned())],
            ..slow(&[])
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            asked_after(&realm),
            ["s-naps02"],
            "asked once, answered {no}: {lines:?}"
        );
        assert_eq!(
            realm.afreshes, 1,
            "and no wait begun afresh on {no}: {lines:?}"
        );
        assert_eq!(
            done,
            Err(Failed { step: Step::Answer }),
            "failed as a start never seen to run does, answered {no}: {lines:?}"
        );
    }
}

#[test]
fn a_start_whose_pi_ended_there_is_asked_after_by_no_carry() {
    // One never listed there, and one listed as ended under the hold
    // its start made.
    let mut realm = Realm {
        silent: ["s-busy01"].map(str::to_owned).into(),
        ended_there: ["s-naps02"].map(str::to_owned).into(),
        arrival_said: said(&[false]),
        ..realm()
    };
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
    assert_eq!(
        asked_after(&realm),
        ["s-busy01"],
        "its arrival ended with its pi, so only the other is asked after: {lines:?}"
    );
}

#[test]
fn a_carry_whose_node_stopped_asks_after_no_arrival() {
    // The node stops a look into the wait its first ask began afresh,
    // while tern's node would still say the arrival runs.
    let mut realm = Realm {
        node: Node::StopsAsked,
        ..slow(&[true])
    };
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
    assert_eq!(
        asked_after(&realm),
        ["s-naps02"],
        "a node that stopped puts no second ask to a link: {lines:?}"
    );
    assert!(
        last_said(&lines).contains("skiff's node stopped before it could see them run"),
        "and the carry says the stop: {lines:?}"
    );
}

/// What an ask after an arrival is answered where tern's node says
/// yes, that the arrival began no session there: the words its yes
/// reaches a carry in.
const BEGAN_NONE: &str = "its arrival began no session";

/// What a carry says of NAPS02, whose arrival tern's node says began
/// no session.
const UNBEGUN: &str = "NAPS02 started on tern, but tern's node says its arrival there began no \
                       session, so this wait is over; skiff's node starts it on skiff again \
                       once tern's node says so to skiff's node";

/// The realm with NAPS02 started on tern and never seen to run there,
/// its wait `looks` looks long, two seconds apart, each ask after its
/// arrival answered as `said` says in turn.
fn waited(looks: usize, said: &[Option<&str>]) -> Realm {
    Realm {
        afresh: looks,
        arrival_said: (said.iter()).map(|said| said.map(str::to_owned)).collect(),
        ..slow(&[])
    }
}

/// Where the last of `lines` says its failure arose.
fn arose(lines: &[Value]) -> &Value {
    &lines.last().expect("the carry said a line")["where"]
}

// An arrival that refuses its tree seconds after its start was
// answered: its carry waited its five minutes whole to see the
// session run, and for their length the session ran on neither
// machine.
#[test]
fn an_arrival_said_to_have_begun_no_session_fails_its_carry_ten_seconds_into_its_wait() {
    let mut realm = waited(40, &[Some(BEGAN_NONE)]);
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(
        done,
        Err(Failed { step: Step::Answer }),
        "failed at its answer step, where its node asks after it: {lines:?}"
    );
    assert_eq!(
        realm.patience, 35,
        "asked after five looks in, ten seconds, and waited for no longer: {lines:?}"
    );
    assert_eq!(
        asked_after(&realm),
        ["s-naps02"],
        "asked after once: {lines:?}"
    );
    assert_eq!(
        last_said(&lines).split("; a carry asked again").next(),
        Some(UNBEGUN),
        "it says who said so and who starts it again: {lines:?}"
    );
    assert_eq!(
        arose(&lines),
        &json!("there"),
        "and that its failure arose where it went, in the line's own word: {lines:?}"
    );
}

#[test]
fn an_arrival_whose_hold_runs_is_asked_after_again_each_ten_seconds_of_its_wait() {
    let mut realm = waited(40, &[Some(RUNS), Some(RUNS), Some(BEGAN_NONE)]);
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(
        asked_after(&realm),
        ["s-naps02"; 3],
        "asked after until tern's node says none began: {lines:?}"
    );
    assert_eq!(
        realm.patience, 25,
        "ten, twenty and thirty seconds in, fifteen looks of forty: {lines:?}"
    );
    assert_eq!(
        realm.afreshes, 1,
        "a hold that runs begins no wait afresh while the wait has looks left: {lines:?}"
    );
    assert_eq!(
        done,
        Err(Failed { step: Step::Answer }),
        "failed once its arrival is said to have begun none: {lines:?}"
    );
}

#[test]
fn an_ask_as_the_wait_goes_on_that_isnt_answered_yes_leaves_the_wait_as_it_was() {
    let parked = "tern can't say that arrival began no session: the hold h1 here, parked, is \
                  its arrival's or names it";
    for said in [Some(parked), None] {
        // Six looks, twelve seconds: asked ten seconds in, and once
        // more as the wait runs out.
        let mut realm = waited(6, &[said]);
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            asked_after(&realm),
            ["s-naps02"; 2],
            "asked as the wait went on and as it ran out, answered {said:?}: {lines:?}"
        );
        assert_eq!(
            done,
            Err(Failed { step: Step::Answer }),
            "failed only as its wait ran out, answered {said:?}: {lines:?}"
        );
        assert!(
            last_said(&lines).contains("NAPS02 started on tern but isn't running there yet"),
            "in the words of a start never seen to run, answered {said:?}: {lines:?}"
        );
        assert_eq!(
            arose(&lines),
            &Value::Null,
            "which say nothing of where it arose, answered {said:?}: {lines:?}"
        );
    }
}

#[test]
fn an_arrival_said_to_have_begun_none_as_its_wait_runs_out_fails_its_carry_saying_so() {
    // Three looks, six seconds: asked only as the wait runs out.
    let mut realm = waited(3, &[Some(BEGAN_NONE)]);
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
    assert_eq!(
        asked_after(&realm),
        ["s-naps02"],
        "asked after once: {lines:?}"
    );
    assert_eq!(
        last_said(&lines).split("; a carry asked again").next(),
        Some(UNBEGUN),
        "in the words of an arrival that began none: {lines:?}"
    );
    assert_eq!(arose(&lines), &json!("there"), "arisen there: {lines:?}");
}

#[test]
fn one_arrival_that_began_none_fails_its_carry_though_another_still_arrives() {
    let mut realm = Realm {
        silent: ["s-busy01", "s-naps02"].map(str::to_owned).into(),
        ..waited(40, &[Some(RUNS), Some(BEGAN_NONE)])
    };
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
    assert_eq!(
        asked_after(&realm),
        ["s-busy01", "s-naps02"],
        "each asked after once, ten seconds in: {lines:?}"
    );
    let said = last_said(&lines);
    assert!(
        said.starts_with(UNBEGUN),
        "the one that began none is said first: {lines:?}"
    );
    assert!(
        said.contains("; BUSY01 started on tern but isn't running there yet"),
        "and the other as a start not yet seen to run: {lines:?}"
    );
    assert_eq!(arose(&lines), &json!("there"), "arisen there: {lines:?}");
}
