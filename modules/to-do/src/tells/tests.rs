//! Cases of tells.rs: the ask the node is sent, a clear handed over
//! once, one not handed over sent on past the sends the journal is
//! told of and never let go, a clear taken back owed as a clear is,
//! and what is owed.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use super::*;

/// What a test holds of a [`Tells`]: the time it reads, which a test
/// moves; every word its hand was given, and whether each said a
/// clear taken back; whether its hand refuses; and what the journal
/// was told.
pub(crate) struct Stood {
    pub(crate) tells: Arc<Tells>,
    now: Arc<Mutex<Instant>>,
    given: Arc<Mutex<Vec<(Done, bool)>>>,
    refuses: Arc<AtomicBool>,
    said: Arc<Mutex<Vec<String>>>,
}

impl Stood {
    /// One whose hand hands every word over, or where `refuses` is
    /// refused each by the node, which says its machine out of reach.
    fn standing(refuses: bool) -> Stood {
        let now = Arc::new(Mutex::new(Instant::now()));
        let given = Arc::new(Mutex::new(Vec::new()));
        let said = Arc::new(Mutex::new(Vec::new()));
        let refuses = Arc::new(AtomicBool::new(refuses));
        let (seen, read, told) = (Arc::clone(&given), Arc::clone(&now), Arc::clone(&said));
        let unreached = Arc::clone(&refuses);
        let hand: Hand = Box::new(move |word, back| {
            seen.lock().expect("the given").push((word.clone(), back));
            if unreached.load(Ordering::SeqCst) {
                return Err(Unsteered {
                    code: Some("refused".to_owned()),
                    why: "the node said \"skiff is out of reach\"".to_owned(),
                });
            }
            Ok(())
        });
        let clock: Clock = Box::new(move || *read.lock().expect("the time"));
        let say: Say = Box::new(move |line| told.lock().expect("the lines").push(line.to_owned()));
        Stood {
            tells: Tells::new(hand, (Box::new(|| ()), say), clock),
            now,
            given,
            refuses,
            said,
        }
    }

    /// One whose hand hands every word over.
    pub(crate) fn handing() -> Stood {
        Stood::standing(false)
    }

    /// One whose hand is refused by the node each time, until it is
    /// [`Stood::reached`].
    pub(crate) fn refusing() -> Stood {
        Stood::standing(true)
    }

    /// Has the hand hand every word over from now on.
    pub(crate) fn reached(&self) {
        self.refuses.store(false, Ordering::SeqCst);
    }

    /// Every word the hand was given so far, and whether each said a
    /// clear taken back.
    pub(crate) fn given(&self) -> Vec<(Done, bool)> {
        self.given.lock().expect("the given").clone()
    }

    /// Moves the time on by `seconds` and takes a turn, giving what
    /// the journal is told.
    pub(crate) fn turned_after(&self, seconds: u64) -> Vec<String> {
        *self.now.lock().expect("the time") += Duration::from_secs(seconds);
        self.tells.turn();
        std::mem::take(&mut *self.said.lock().expect("the lines"))
    }
}

/// His clear on SKIFF1's saying 2 of `Q:a`, given at the moment `at`.
fn clear(at: u64) -> Done {
    Done {
        key: "Q:a".to_owned(),
        of: "SKIFF1/s-skiff".to_owned(),
        address: "SKIFF1".to_owned(),
        raised: 2,
        at,
    }
}

#[test]
fn the_node_is_asked_to_steer_the_owner_with_his_answer_of_cleared_or_uncleared() {
    let at = 1_794_000_000_000;
    assert_eq!(
        steer_of(&clear(at), false),
        json!({"id": 2, "ask": "steer", "address": "SKIFF1", "steer": {
            "act": "answer", "want": "to-do:Q:a", "from": "joel", "value": "cleared",
            "raised": 2, "at": "2026-11-06T21:20:00.000Z"}}),
        "his answer to the to-do, of a value of its own and never done"
    );
    assert_eq!(
        steer_of(&clear(at), true)["steer"]["value"],
        "uncleared",
        "and of another where he took the clear back"
    );
    let unnumbered = Done {
        raised: 0,
        ..clear(at)
    };
    assert_eq!(
        steer_of(&unnumbered, false)["steer"].get("raised"),
        None,
        "a saying its session gives no count of names none"
    );
}

#[test]
fn a_clear_handed_over_is_sent_once_and_asked_for_once() {
    let stood = Stood::handing();
    assert!(stood.tells.owe(clear(5), false), "it is owed");
    assert_eq!(
        stood.tells.owed(),
        [(clear(5), false)],
        "and stands as owed until it is handed over"
    );
    let lines = stood.turned_after(0);
    assert_eq!(stood.given(), [(clear(5), false)], "sent once");
    assert_eq!(
        lines,
        ["<6>todo: the session SKIFF1 was told he cleared \"Q:a\", not done"],
        "what the journal is told of a clear handed over"
    );
    assert_eq!(
        (stood.tells.handed(), stood.tells.handed()),
        (vec![(clear(5), false)], Vec::new()),
        "it is given as handed over to whoever asks next, and once"
    );
    assert_eq!(
        (
            stood.turned_after(3600),
            stood.given().len(),
            stood.tells.owed()
        ),
        (Vec::new(), 1, Vec::new()),
        "and is owed and sent no more"
    );
}

#[test]
fn a_clear_not_handed_over_is_said_not_yet_told_at_the_sixth_send_and_stays_owed() {
    let stood = Stood::refusing();
    stood.tells.owe(clear(5), false);
    let mut lines = stood.turned_after(0);
    for _ in 1..SENDS {
        assert_eq!(lines, [] as [&str; 0], "nothing is told before the sixth");
        lines = stood.turned_after(600);
    }
    assert_eq!(
        lines,
        [
            "<5>todo: his clear on \"Q:a\" is not yet told its owner, the session SKIFF1, \
             after 6 sends: the node said \"skiff is out of reach\". It stays owed, and is \
             sent again when the node says that session again and else every 300 s"
        ],
        "what the journal is told at the sixth send not handed over"
    );
    assert_eq!(
        (stood.turned_after(600), stood.given().len()),
        (Vec::new(), 7),
        "it is sent on past the sixth, and the journal is told no more of it"
    );
    assert_eq!(
        (stood.tells.owed(), stood.tells.handed()),
        (vec![(clear(5), false)], Vec::new()),
        "his clear is never let go untold"
    );
    stood.reached();
    stood.tells.reached("SKIFF1");
    let lines = stood.turned_after(5);
    assert_eq!(
        (lines, stood.tells.handed(), stood.tells.owed()),
        (
            vec![
                "<6>todo: the session SKIFF1 was told he cleared \"Q:a\", not done, on send 8"
                    .to_owned()
            ],
            vec![(clear(5), false)],
            Vec::new()
        ),
        "and is handed over once the node says its session again"
    );
}

#[test]
fn a_clear_taken_back_is_told_as_one_and_stays_owed_as_a_clear_does() {
    let stood = Stood::handing();
    stood.tells.owe(clear(5), true);
    assert_eq!(
        (stood.turned_after(0), stood.given(), stood.tells.handed()),
        (
            vec![
                "<6>todo: the session SKIFF1 was told he took back his clear on \"Q:a\"".to_owned()
            ],
            vec![(clear(5), true)],
            vec![(clear(5), true)]
        ),
        "handed over, it is told as a clear taken back, and given as one handed over"
    );
    let stood = Stood::refusing();
    stood.tells.owe(clear(5), true);
    let mut lines = stood.turned_after(0);
    for _ in 1..SENDS {
        assert_eq!(lines, [] as [&str; 0], "nothing is told before the sixth");
        lines = stood.turned_after(600);
    }
    assert_eq!(
        lines,
        [
            "<5>todo: his taking back of his clear on \"Q:a\" is not yet told its owner, the \
             session SKIFF1, after 6 sends: the node said \"skiff is out of reach\". It \
             stays owed, and is sent again when the node says that session again and else \
             every 300 s"
        ],
        "what the journal is told at the sixth send not handed over"
    );
    assert_eq!(
        (
            stood.turned_after(600),
            stood.given().len(),
            stood.tells.owed()
        ),
        (Vec::new(), 7, vec![(clear(5), true)]),
        "his taking it back is his word too: sent on past the sixth, never let go"
    );
    stood.reached();
    stood.tells.reached("SKIFF1");
    assert_eq!(
        (
            stood.turned_after(5),
            stood.tells.handed(),
            stood.tells.owed()
        ),
        (
            vec![
                "<6>todo: the session SKIFF1 was told he took back his clear on \"Q:a\", on \
                 send 8"
                    .to_owned()
            ],
            vec![(clear(5), true)],
            Vec::new()
        ),
        "and is handed over once the node says its session again"
    );
}

#[test]
fn a_word_owed_anew_takes_the_place_of_the_one_owed_for_that_to_do_and_one_dropped_goes() {
    let stood = Stood::refusing();
    stood.tells.owe(clear(5), false);
    stood.tells.owe(clear(9), false);
    assert_eq!(
        stood.tells.owed(),
        [(clear(9), false)],
        "the same to-do said anew is owed once, as it was last cleared"
    );
    stood.tells.owe(clear(11), true);
    assert_eq!(
        stood.tells.owed(),
        [(clear(11), true)],
        "and a clear taken back ends the clear owed before it"
    );
    stood.tells.drop_on("Q:a", "SKIFF1/s-skiff");
    assert_eq!(
        (stood.tells.owed(), stood.turned_after(0), stood.given()),
        (Vec::new(), Vec::new(), Vec::new()),
        "one dropped is owed and sent no more"
    );
}
