//! What a carry does once its wait for a start to run has run out
//! on an arrival that still runs where it went and has nothing
//! whole to begin from.
//!
//! A machine asked each start first takes a quest's handover only
//! once it has let an arrival of the carry, so an arrival there can
//! run with no done file to read: one whose handover never came
//! waits on it for as long as its hold stands, and its session runs
//! on neither machine. As the wait runs out, which it does only
//! where nothing of the quest crossed for its whole length, the
//! carry asks the node of that machine to end such an arrival, and
//! fails at its answer step saying so, since a carry kept failed
//! there is the one its own node asks after and starts again. One
//! that machine has said it holds the done file of is fetching its
//! trees, and is waited for afresh as before.

use super::arrival_runs::{asked_after, slow};
use super::*;

/// The realm with NAPS02 started on tern, a worker beside asked each
/// start first that never said it holds NAPS02's done file, and
/// never seen to run there, each ask after its arrival answered as
/// `runs` says in turn.
fn unheld(runs: &[bool]) -> Realm {
    Realm {
        far: Far::StartedFirst,
        done_owed: vec![vec!["s-naps02".to_owned()]],
        ..slow(runs)
    }
}

/// The arrivals `realm` was asked to end, each by its session's id
/// and the hold its start was answered with.
fn ended(realm: &Realm) -> Vec<(&str, &str)> {
    (realm.ended_arrival.iter())
        .map(|(session, held)| (session.as_str(), held.as_str()))
        .collect()
}

/// What a carry says of NAPS02, whose arrival on tern it had ended.
const GIVEN_BACK: &str = "NAPS02 started on tern, but tern never said it holds its done file \
                          and nothing of QEST-20261107-HARBOR crossed to it for the length of \
                          this wait, so its arrival there had nothing whole to begin from and \
                          was ended at skiff's asking; skiff's node starts it on skiff again \
                          once tern's node says that arrival began no session";

// The carry of 16 December 2026 whose handover the machine it went
// to couldn't lay: its arrival ran there with nothing to begin from,
// the carry waited on it for as long as that hold ran, and the
// session ran on neither machine for the length of it.
#[test]
fn an_arrival_with_no_done_file_to_begin_from_is_ended_as_its_wait_runs_out() {
    let mut realm = unheld(&[true]);
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(
        ended(&realm),
        [("s-naps02", "h1")],
        "ended once, by its session and the hold tern answered: {lines:?}"
    );
    assert_eq!(
        realm.afreshes, 1,
        "and waited for afresh by nothing: {lines:?}"
    );
    assert_eq!(
        done,
        Err(Failed { step: Step::Answer }),
        "failed at its answer step, where its node asks after it: {lines:?}"
    );
    let said = last_said(&lines);
    assert_eq!(
        said.split("; a carry asked again").next(),
        Some(GIVEN_BACK),
        "it says what it ended, why, and who starts it again, and offers no way back by \
         hand: {lines:?}"
    );
    assert_eq!(asked_after(&realm), ["s-naps02"], "asked after once");
}

#[test]
fn an_arrival_that_wasnt_ended_is_waited_for_afresh_and_the_carry_says_why() {
    let mut realm = Realm {
        unended: Some("h1 wasn't ended on tern, which refused in its own words: no".to_owned()),
        ..unheld(&[true, false])
    };
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(ended(&realm), [("s-naps02", "h1")], "asked once: {lines:?}");
    assert_eq!(realm.afreshes, 2, "and waited for afresh: {lines:?}");
    let said: Vec<&str> = (lines.iter())
        .filter_map(|line| line["said"].as_str())
        .filter(|said| said.contains("still arriving"))
        .collect();
    assert_eq!(
        said,
        [
            "NAPS02 still arriving on tern, as tern's node says of its own holds, so the wait \
          to see each run there begins again; tern hasn't said it holds the done file of \
          NAPS02, but its arrival there wasn't ended: h1 wasn't ended on tern, which refused \
          in its own words: no"
        ],
        "said once, with why its arrival still runs: {lines:?}"
    );
    assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
    assert!(
        last_said(&lines).contains("NAPS02 started on tern but isn't running there yet"),
        "failed, once its arrival runs no more, as a start never seen to run: {lines:?}"
    );
}

// Each edge of which arrival is ended, from both its sides: beside
// the one tern never said it holds the done file of, on a machine
// asked each start first, stand one tern holds the done file of, one
// of which what tern holds can't be told, and one on a machine
// served its handover at once.
#[test]
fn only_an_arrival_a_machine_asked_first_holds_no_done_file_of_is_ended() {
    let mut owed = unheld(&[true, false]);
    let (_, lines) = carried(&mut owed, "tern");
    assert_eq!(
        ended(&owed),
        [("s-naps02", "h1")],
        "tern never said it holds its done file, so it is ended: {lines:?}"
    );
    let held = Realm {
        done_owed: Vec::new(),
        ..unheld(&[true, false])
    };
    let untold = Realm {
        done_untold: Some("its ledger can't be read: denied".to_owned()),
        ..unheld(&[true, false])
    };
    // Its share waits until tern holds each done file, so only what
    // tern says after that share could name one it doesn't hold.
    let served_at_once = Realm {
        far: Far::default(),
        done_owed: vec![Vec::new(), vec!["s-naps02".to_owned()]],
        ..unheld(&[true, false])
    };
    for (mut realm, which) in [
        (held, "tern holds its done file"),
        (untold, "what tern holds can't be told"),
        (served_at_once, "tern held it before any start"),
    ] {
        let (done, lines) = carried(&mut realm, "tern");
        let none: [(&str, &str); 0] = [];
        assert_eq!(ended(&realm), none, "{which}, so none is ended: {lines:?}");
        assert_eq!(
            realm.afreshes, 2,
            "{which}, so it is waited for afresh: {lines:?}"
        );
        assert_eq!(
            done,
            Err(Failed { step: Step::Answer }),
            "{which}: {lines:?}"
        );
    }
}

// Tern's node says a hold runs of one whose session began in it
// too, so the carry looks once more before it ends any. Five looks
// since its start see no session of the three run, the last of them
// the first wait's last; the one taken as that wait runs out is the
// sixth.
#[test]
fn an_arrival_seen_to_run_on_the_look_before_its_end_is_left_to_run() {
    let begun_by = |looks: usize| Realm {
        silent: BTreeSet::new(),
        slow: looks,
        ..unheld(&[true])
    };
    let mut realm = begun_by(5);
    let (done, lines) = carried(&mut realm, "tern");
    let none: [(&str, &str); 0] = [];
    assert_eq!(ended(&realm), none, "it runs by the sixth look: {lines:?}");
    assert_eq!(
        asked_after(&realm),
        ["s-busy01", "s-naps02", "s-gone"],
        "its wait ran out on each of the three: {lines:?}"
    );
    assert!(done.is_ok(), "and its carry goes through: {lines:?}");

    let mut realm = begun_by(6);
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(
        ended(&realm),
        [("s-naps02", "h1")],
        "one that runs only by the seventh is ended: {lines:?}"
    );
    assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
}

#[test]
fn an_arrival_is_ended_only_where_the_look_before_its_end_reads() {
    // The looks of the first wait read, four of them, and so does
    // the one taken as it runs out; or that one fails, and every
    // look after it.
    let reading = |looks: usize| Realm {
        reads_then_unread: Some(looks),
        ..unheld(&[true, false])
    };
    let mut realm = reading(5);
    let (_, lines) = carried(&mut realm, "tern");
    assert_eq!(
        ended(&realm),
        [("s-naps02", "h1")],
        "the look before its end reads and sees none run, so it is ended: {lines:?}"
    );
    let mut realm = reading(4);
    let (done, lines) = carried(&mut realm, "tern");
    let none: [(&str, &str); 0] = [];
    assert_eq!(
        ended(&realm),
        none,
        "whether it runs there can't be told, so it isn't ended: {lines:?}"
    );
    assert_eq!(realm.afreshes, 2, "and is waited for afresh: {lines:?}");
    assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
    assert!(
        last_said(&lines).contains("; the last look at what runs failed: "),
        "which says the look failed: {lines:?}"
    );
}

#[test]
fn only_the_arrival_with_no_done_file_is_ended_of_two_that_still_run() {
    let mut realm = Realm {
        silent: ["s-busy01", "s-naps02"].map(str::to_owned).into(),
        ..unheld(&[true])
    };
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(
        ended(&realm),
        [("s-naps02", "h1")],
        "the one tern holds no done file of, and not the other: {lines:?}"
    );
    assert_eq!(done, Err(Failed { step: Step::Answer }), "{lines:?}");
    let said = last_said(&lines);
    assert!(
        said.contains(GIVEN_BACK),
        "the one ended is said as given back: {said}"
    );
    assert!(
        said.contains("BUSY01 started on tern but isn't running there yet"),
        "and the other as a start never seen to run: {said}"
    );
}

// A session that lands parked is begun where it landed: its hold
// there is parked, and the node of that machine says so in its no
// (ending as `HOLD_PARKED` does, by which it words it). A carry reads
// that no as neither a hold that runs nor an arrival that began no
// session, so it ends no arrival on it, begins no wait afresh, and
// its failure names no machine it arose on, which would have the
// node of the machine carried from ask after the carry and start
// the session there again. What such a no means is that node's to
// read, of its own ask.
#[test]
fn a_no_of_a_hold_parked_there_ends_no_arrival_and_starts_none_again() {
    let parked = format!(
        "tern can't say that arrival began no session: the hold h1 here, {}",
        crate::carry::HOLD_PARKED
    );
    let none: [(&str, &str); 0] = [];
    for (which, realm) in [
        ("on a machine served its handover at once", slow(&[])),
        (
            "on a machine that never said it holds its done file",
            unheld(&[]),
        ),
    ] {
        let mut realm = Realm {
            arrival_said: vec![Some(parked.clone())],
            ..realm
        };
        let (done, lines) = carried(&mut realm, "tern");
        assert_eq!(
            asked_after(&realm),
            ["s-naps02"],
            "asked once, {which}: {lines:?}"
        );
        assert_eq!(
            ended(&realm),
            none,
            "its arrival is ended by no carry, {which}: {lines:?}"
        );
        assert_eq!(
            realm.afreshes, 1,
            "nor waited for afresh, {which}: {lines:?}"
        );
        assert_eq!(
            done,
            Err(Failed { step: Step::Answer }),
            "failed at its answer step, {which}: {lines:?}"
        );
        let last = lines.last().expect("its last line");
        assert_eq!(
            last.get("where"),
            None,
            "which says of no machine that the failure arose there, {which}: {lines:?}"
        );
        let said = last_said(&lines);
        assert!(
            said.starts_with("NAPS02 started on tern but isn't running there yet"),
            "said as a start never seen to run, {which}: {said}"
        );
        assert!(
            !said.contains("node starts it on skiff again"),
            "and of no node that it starts the session on skiff again, {which}: {said}"
        );
    }
}
