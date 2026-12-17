//! Cases of laid.rs: the ask the node is sent, a word sent once, one
//! not handed over sent again so many times, one refused for what it
//! says sent no more, and what the journal is told.

use std::time::Duration;

use super::*;

/// What a test holds of a [`Lays`]: the time it reads, which a test
/// moves; every word its hand was given; how its hand answers; and
/// what the journal was told.
pub(crate) struct Stood {
    pub(crate) lays: Arc<Lays>,
    now: Arc<Mutex<Instant>>,
    given: Arc<Mutex<Vec<Done>>>,
    said: Arc<Mutex<Vec<String>>>,
}

impl Stood {
    /// One whose hand answers each send as `answer` says.
    fn answering(answer: Result<(), Unsteered>) -> Stood {
        let now = Arc::new(Mutex::new(Instant::now()));
        let given = Arc::new(Mutex::new(Vec::new()));
        let said = Arc::new(Mutex::new(Vec::new()));
        let (seen, read, told) = (Arc::clone(&given), Arc::clone(&now), Arc::clone(&said));
        let hand: Hand = Box::new(move |laid| {
            seen.lock().expect("the given").push(laid.clone());
            answer.clone()
        });
        let clock: Clock = Box::new(move || *read.lock().expect("the time"));
        let say: Say = Box::new(move |line| told.lock().expect("the lines").push(line.to_owned()));
        Stood {
            lays: Lays::new(hand, say, clock),
            now,
            given,
            said,
        }
    }

    /// One whose hand hands every word over.
    pub(crate) fn handing() -> Stood {
        Stood::answering(Ok(()))
    }

    /// One whose hand is refused by the node under `code`, in the
    /// words `why`.
    pub(crate) fn refusing(code: &str, why: &str) -> Stood {
        Stood::answering(Err(Unsteered {
            code: Some(code.to_owned()),
            why: format!("the node said {why:?}"),
        }))
    }

    /// Every word the hand was given so far.
    pub(crate) fn given(&self) -> Vec<Done> {
        self.given.lock().expect("the given").clone()
    }

    /// Moves the time on by `seconds` and takes a turn, giving what
    /// the journal is told.
    pub(crate) fn turned_after(&self, seconds: u64) -> Vec<String> {
        *self.now.lock().expect("the time") += Duration::from_secs(seconds);
        self.lays.turn();
        std::mem::take(&mut *self.said.lock().expect("the lines"))
    }
}

/// The word that SKIFF1's saying `raised` of `Q:a` is laid.
fn laid(raised: u64) -> Done {
    Done {
        key: "Q:a".to_owned(),
        of: "SKIFF1/s-skiff".to_owned(),
        address: "SKIFF1".to_owned(),
        raised,
        at: 0,
    }
}

#[test]
fn the_node_is_asked_to_steer_the_session_with_laid_for_its_to_do_and_saying() {
    assert_eq!(
        steer_of(&laid(2)),
        json!({"id": 2, "ask": "steer", "address": "SKIFF1", "steer": {
            "act": "laid", "want": "to-do:Q:a", "raised": 2,
            "from": "machine", "by": "to-do"}}),
        "the session's address, the act, the to-do's key, which saying and who says so"
    );
}

#[test]
fn a_word_handed_over_is_sent_once_and_the_journal_is_told() {
    let stood = Stood::handing();
    stood.lays.drawn(laid(1), false);
    stood.lays.drawn(laid(1), false);
    let lines = stood.turned_after(0);
    assert_eq!(stood.given(), [laid(1)], "one saying drawn twice");
    assert_eq!(
        lines,
        ["<6>the session SKIFF1 was told that its to-do \"Q:a\" is laid at the person's side"],
        "what the journal is told of a word handed over"
    );
    assert_eq!(
        stood.turned_after(3600),
        [] as [&str; 0],
        "a word handed over was told of again"
    );
    assert_eq!(
        stood.given(),
        [laid(1)],
        "a word handed over was sent again"
    );
}

#[test]
fn a_word_the_node_could_not_hand_over_is_sent_so_many_times_and_then_no_more() {
    let stood = Stood::refusing("refused", "skiff is out of reach");
    stood.lays.drawn(laid(1), false);
    let mut lines = stood.turned_after(0);
    for _ in 1..SENDS {
        assert_eq!(
            lines,
            [] as [&str; 0],
            "the journal was told before the last send"
        );
        lines = stood.turned_after(600);
    }
    assert_eq!(
        stood.given().len(),
        SENDS as usize,
        "a word not handed over was sent other than {SENDS} times"
    );
    assert_eq!(
        lines,
        [format!(
            "<4>the session SKIFF1 wasn't told that its to-do \"Q:a\" is laid at the person's \
             side: the node said \"skiff is out of reach\". It was sent {SENDS} times and is \
             sent no more for this saying; a session never told asks the person itself"
        )],
        "what the journal is told as a word is given up on"
    );
    stood.lays.drawn(laid(1), false);
    stood.turned_after(3600);
    assert_eq!(
        stood.given().len(),
        SENDS as usize,
        "a word given up on was sent anew as its row was said drawn again"
    );
}

#[test]
fn a_word_refused_for_what_it_says_is_sent_once_and_no_more() {
    let stood = Stood::refusing("bad-steer", "a steer's act is one the node knows");
    stood.lays.drawn(laid(1), false);
    let lines = stood.turned_after(0);
    assert_eq!(
        lines,
        [
            "<4>the session SKIFF1 wasn't told that its to-do \"Q:a\" is laid at the person's \
          side: the node said \"a steer's act is one the node knows\". It was sent once and \
          is sent no more for this saying; a session never told asks the person itself"
        ],
        "what the journal is told as a word is refused for what it says"
    );
    stood.turned_after(3600);
    assert_eq!(
        stood.given(),
        [laid(1)],
        "a word refused for what it says was sent again"
    );
}

#[test]
fn a_node_that_gives_no_answer_is_asked_again() {
    let stood = Stood::answering(Err(Unsteered {
        code: None,
        why: "the node gave no answer in time".to_owned(),
    }));
    stood.lays.drawn(laid(1), false);
    stood.turned_after(0);
    stood.turned_after(600);
    assert_eq!(
        stood.given(),
        [laid(1), laid(1)],
        "a word the node never answered wasn't sent again"
    );
}
