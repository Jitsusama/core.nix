//! How the holds of relayed starts ended, over the biddings' link of
//! skiff and tern: when an end asks its node of them and what it
//! tells of an answer, and, the link run whole, what skiff's end
//! tells tern and what it gives its node of what tern tells. Each
//! frame is said and read as the line that crosses.

use super::*;
use crate::link::asks::relayed_ends::{ASKED_EVERY, Book, Ends};
use crate::link::presence::told::started::Unasked;
use crate::wire::relayed_ended::{Answered, HoldEnded, MOST};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::time::Instant;

/// How the hold `held` ended `after_ms` after it was held, with the
/// code `exit` where its program left with one.
fn ended(held: &str, after_ms: u64, exit: Option<i32>) -> HoldEnded {
    HoldEnded {
        held: held.to_owned(),
        after_ms,
        exit,
        signal: None,
    }
}

/// What a node answers where `ended` are the holds that ended and
/// none stands unsettled.
fn answered(ended: &[HoldEnded]) -> Answered {
    Answered {
        ended: ended.to_vec(),
        cut: None,
        unsettled: 0,
        at: None,
    }
}

/// `ended` as the line of a frame or of an ask lays them out.
fn written(ended: &[HoldEnded]) -> Value {
    serde_json::to_value(ended).expect("ends are written")
}

/// A node's book of starts as a link reads it, which answers every
/// machine `ended` and says each machine it was asked of and each
/// telling it was given.
struct Kept {
    ended: Vec<HoldEnded>,
    asked: UnboundedSender<String>,
    told: UnboundedSender<(String, Vec<HoldEnded>)>,
}

impl Book for Kept {
    fn relayed_ended(&self, from: &str) -> Answered {
        // The case has ended once nothing hears this.
        let _ = self.asked.send(from.to_owned());
        answered(&self.ended)
    }

    fn ended_from(&self, from: &str, ended: &[HoldEnded]) -> (usize, usize) {
        let _ = self.told.send((from.to_owned(), ended.to_vec()));
        (ended.len(), 0)
    }
}

/// What a case reads of a [`Kept`]: each machine it was asked of and
/// each telling it was given, in order.
struct Read {
    asked: UnboundedReceiver<String>,
    told: UnboundedReceiver<(String, Vec<HoldEnded>)>,
}

/// The asks of a node whose links read a book that answers `ended`,
/// and what reads that book.
fn asks_reading(ended: &[HoldEnded]) -> (starts::Asks, Read) {
    let (asked, was_asked) = unbounded_channel();
    let (told, was_told) = unbounded_channel();
    let asks = starts::Asks::default();
    asks.ends_read_of(Arc::new(Kept {
        ended: ended.to_vec(),
        asked,
        told,
    }));
    let read = Read {
        asked: was_asked,
        told: was_told,
    };
    (asks, read)
}

/// What `heard` brings next, within the case's patience, `what`
/// naming it where it doesn't come.
async fn next<T>(heard: &mut UnboundedReceiver<T>, what: &str) -> T {
    let next = tokio::time::timeout(PATIENCE, heard.recv()).await;
    next.unwrap_or_else(|_| panic!("{what} in time"))
        .unwrap_or_else(|| panic!("{what} while the book stands"))
}

/// The ask named `ask` that the node behind `listener` takes next,
/// answered `answer`, within the case's patience: an end that never
/// asks it is waited on no longer.
async fn node_asked(listener: &UnixListener, ask: &str, answer: &Value) -> Value {
    let asked = tokio::time::timeout(PATIENCE, asked_next(listener, ask, answer)).await;
    asked.unwrap_or_else(|_| panic!("skiff's node is asked {ask} in time"))
}

/// The ends skiff's end tells tern next, as the line that tells them
/// lays them out, whatever else it says before it.
async fn told_next(skiff: &mut Skiff) -> Value {
    let told = async {
        loop {
            let line = skiff.says.next_line().await;
            let line = line.expect("what skiff's end says is read");
            let line = line.expect("the link stands");
            let said: Value = serde_json::from_str(&line).expect("a frame is a line of JSON");
            if let Some(told) = said.get("EndedHere") {
                break told["ended"].clone();
            }
        }
    };
    let told = tokio::time::timeout(PATIENCE, told).await;
    told.expect("skiff's end tells how holds ended in time")
}

/// Tern says `line` to skiff.
async fn says(skiff: &mut Skiff, line: &Value) {
    let said = skiff.tern.write_all(format!("{line}\n").as_bytes()).await;
    said.expect("tern speaks");
}

/// Tern tells skiff that the holds `ended` ended on it, as the line
/// that tells them.
async fn tells(skiff: &mut Skiff, ended: &[HoldEnded]) {
    says(skiff, &json!({"EndedHere": {"ended": written(ended)}})).await;
}

// An end asks how the holds the other machine relayed ended only
// where that end's hello says it takes the telling, in a word of its
// own, since an end from before the frame would skip it, and only
// for an end it tells. It asks as the link opens and then no oftener
// than its pace, and never while an ask is out, so a node slow to
// answer is asked once.
#[test]
fn an_end_asks_for_an_end_it_tells_whose_hello_takes_it_and_no_oftener_than_its_pace() {
    let now = Instant::now();
    let mut said = serde_json::to_value(tern_hello()).expect("a hello is written");
    let takes: Hello = serde_json::from_value(said.clone()).expect("a hello is read");
    (said.as_object_mut().expect("a hello is an object")).remove("ended_here");
    let older: Hello = serde_json::from_value(said).expect("an older hello is read");

    let mut ends = Ends::opening(&takes);
    assert!(
        ends.due(true, now),
        "for an end it tells, as the link opens"
    );
    assert!(!ends.due(false, now), "for an end it doesn't tell");
    assert!(
        !Ends::opening(&older).due(true, now),
        "for an end whose hello is from before the word"
    );

    ends.asked(now);
    let paced = now + ASKED_EVERY;
    assert!(!ends.due(true, paced), "while an ask is out");
    assert_eq!(
        ends.learned(true, Ok(answered(&[]))),
        (Vec::new(), None),
        "an answer of no ends tells nothing and says nothing"
    );
    assert!(
        !ends.due(true, paced - Duration::from_millis(1)),
        "sooner than its pace after the last ask"
    );
    assert!(ends.due(true, paced), "its pace after the last ask");
}

// A node that can't read the ask, or answers it with an error, would
// answer the same each minute, so a link asks it no more; one that
// is away or slow is asked again at the pace. Each way an ask found
// nothing is said once a link, however often it does.
#[test]
fn an_end_asks_no_more_of_a_node_that_refused_and_says_each_way_an_ask_failed_once() {
    let now = Instant::now();
    for (why, again) in [
        (Unasked::NoNode, true),
        (Unasked::Unanswered, true),
        (Unasked::Refused, false),
        (Unasked::Failed, false),
    ] {
        let mut ends = Ends::opening(&tern_hello());
        ends.asked(now);
        assert_eq!(
            ends.learned(true, Err(why)),
            (Vec::new(), Some(why)),
            "the first ask that found nothing so, {why:?}"
        );
        assert_eq!(
            ends.due(true, now + ASKED_EVERY),
            again,
            "whether it asks again after {why:?}"
        );
        ends.asked(now + ASKED_EVERY);
        assert_eq!(
            ends.learned(true, Err(why)),
            (Vec::new(), None),
            "the second that found nothing so, {why:?}"
        );
    }
}

// The node that counted a start keeps an end only once the start
// has landed in its book, and one it holds already costs it nothing.
// So an end tells the whole answer wherever it holds an end this
// link hasn't told, tells that answer once more at its next ask, and
// then nothing until its node says another: a link at rest tells
// nothing. No frame says more ends than the wire's bound.
#[test]
fn an_end_tells_the_whole_answer_that_holds_news_then_once_more_and_then_nothing() {
    let (first, second) = (ended("h-1", 40, Some(0)), ended("h-2", 9000, None));
    let mut ends = Ends::opening(&tern_hello());
    let one = vec![first.clone()];
    assert_eq!(
        ends.learned(true, Ok(answered(&one))),
        (one.clone(), None),
        "the first answer that holds an end"
    );
    assert_eq!(
        ends.learned(true, Ok(answered(&one))),
        (one.clone(), None),
        "the same answer at the next ask, told once more"
    );
    assert_eq!(
        ends.learned(true, Ok(answered(&one))),
        (Vec::new(), None),
        "the same answer a third time"
    );
    let both = vec![second, first];
    assert_eq!(
        ends.learned(true, Ok(answered(&both))),
        (both.clone(), None),
        "an answer that holds one more, told whole"
    );
    assert_eq!(
        ends.learned(false, Ok(answered(&both))),
        (Vec::new(), None),
        "the same answer once the other end is none it tells"
    );
    let many: Vec<HoldEnded> = (0..=MOST)
        .map(|nth| ended(&format!("m-{nth}"), 1, None))
        .collect();
    let (told, _) = ends.learned(true, Ok(answered(&many)));
    assert_eq!(
        told,
        many[..MOST],
        "an answer one past the bound, cut to it"
    );
}

// A start one machine relays to a machine beside it is told back over
// their own link and through no third: the end on the machine that
// began the hold, run apart from its node here, asks that node at
// its socket how the holds the other machine relayed ended, under
// the name its link proved, and tells that machine's end the answer
// whole.
#[tokio::test]
async fn an_end_apart_asks_its_node_and_tells_a_proved_machine_how_the_holds_it_relayed_ended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
    let linked = Linked {
        tern: Tern::Proven,
        kept: false,
    };
    let mut skiff = skiff_linked(dir.path(), &linked, tern_hello(), starts::Asks::default()).await;
    let ended = [
        ended("h-2", 40, Some(0)),
        HoldEnded {
            signal: Some(15),
            ..ended("h-1", 9000, None)
        },
    ];
    let answer = json!({"Ok": {"RelayedEnded": {"ended": written(&ended), "unsettled": 0}}});

    assert_eq!(
        node_asked(&listener, "RelayedEnded", &answer).await,
        json!({"RelayedEnded": {"from": "tern"}}),
        "what skiff's end asks its node"
    );
    assert_eq!(
        told_next(&mut skiff).await,
        written(&ended),
        "what it tells tern of the answer"
    );
}

// A worker's lane is a start it relays to the node that reached it,
// and that node's end of a worker a provider's program reached holds
// no proof of the worker's name. So an end tells its machine's
// worker as it tells a proved machine, by the word a worker's start
// is let in by; and an end its node keeps reads the book its node
// handed its links, since the node's socket answers this to an end
// apart alone.
#[tokio::test]
async fn an_end_its_node_keeps_tells_its_worker_by_the_book_its_node_handed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let ended = [ended("h-1", 40, Some(0))];
    let (asks, mut read) = asks_reading(&ended);
    let linked = Linked {
        tern: Tern::Reached,
        kept: true,
    };
    let mut skiff = skiff_linked(dir.path(), &linked, tern_hello(), asks).await;

    assert_eq!(
        next(&mut read.asked, "the book is asked").await,
        "tern",
        "the machine the book is asked of"
    );
    assert_eq!(
        told_next(&mut skiff).await,
        written(&ended),
        "what skiff's end tells tern of the answer"
    );
}

// The end on the machine that relayed the starts gives its node what
// the other end tells, under the name its link proved, for the book
// that counted them. An end apart gives it at the node's socket. A
// telling past the wire's bounds is no node's word: it is dropped
// whole, said once a link, and the node hears nothing of it.
#[tokio::test]
async fn an_end_apart_gives_its_node_what_a_proved_machine_tells_and_drops_a_telling_past_bounds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
    let linked = Linked {
        tern: Tern::Proven,
        kept: false,
    };
    let mut skiff = skiff_linked(dir.path(), &linked, tern_hello(), starts::Asks::default()).await;
    let many: Vec<HoldEnded> = (0..=MOST)
        .map(|nth| ended(&format!("m-{nth}"), 1, None))
        .collect();
    let ended = [ended("h-1", 40, Some(0))];
    for told in [&many[..], &many[..], &ended[..]] {
        tells(&mut skiff, told).await;
    }

    assert_eq!(
        node_asked(&listener, "EndedFrom", &json!({"Ok": "Noted"})).await,
        json!({"EndedFrom": {"from": "tern", "ended": written(&ended)}}),
        "the first telling skiff's node is given is the one within bounds"
    );
    assert_eq!(
        crate::lines::said_holding("told how holds ended on it"),
        [
            "mycelium: tern told how holds ended on it in a telling that is dropped whole: it \
             tells of more than 64 holds"
        ],
        "what the log says of the two past the bound"
    );
}

// An end its node keeps gives the node's book what the other end
// tells, since the node's socket takes this from an end apart
// alone; and it takes its worker's telling as it takes a proved
// machine's.
#[tokio::test]
async fn an_end_its_node_keeps_gives_the_book_what_its_worker_tells() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (asks, mut read) = asks_reading(&[]);
    let linked = Linked {
        tern: Tern::Reached,
        kept: true,
    };
    let mut skiff = skiff_linked(dir.path(), &linked, tern_hello(), asks).await;
    let ended = [ended("h-1", 40, Some(0)), ended("h-2", 7, None)];
    tells(&mut skiff, &ended).await;

    assert_eq!(
        next(&mut read.told, "the book is told").await,
        ("tern".to_owned(), ended.to_vec()),
        "what the book is told, and of which machine"
    );
}

// How a hold ended is its machine's to say, so a telling is taken
// from no machine that is neither proved the one it says nor this
// machine's worker: it is dropped, the book hears nothing, and the
// log says so once a link. The bidding said after is let go in its
// own words, which shows both tellings were heard by then.
#[tokio::test]
async fn a_telling_from_a_machine_neither_proved_nor_its_worker_is_dropped_and_said_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (asks, mut read) = asks_reading(&[]);
    let linked = Linked {
        tern: Tern::Unproved,
        kept: true,
    };
    let mut skiff = skiff_linked(dir.path(), &linked, tern_hello(), asks).await;
    for _ in 0..2 {
        tells(&mut skiff, &[ended("h-1", 40, Some(0))]).await;
    }
    says(
        &mut skiff,
        &json!({"Bidding": {"bidding": a_bidding("o/r#1")}}),
    )
    .await;
    said_of("told a bidding over a link its key didn't prove", 1).await;

    assert_eq!(
        crate::lines::said_holding("told how holds ended on it"),
        [
            "mycelium: tern told how holds ended on it over a link that neither proves its name \
             nor reaches a worker of this machine's, so they are dropped"
        ],
        "what the log says of the two tellings"
    );
    assert!(
        read.told.try_recv().is_err(),
        "the book is told nothing of them"
    );
}

// A node hands its links its book of starts once, as it starts, and
// a link the node keeps reads none until then. A node's own case
// reads what its asks hold to show that it handed one, so the asks
// hold none before the handing and the very book handed after it.
#[test]
fn the_asks_of_a_node_hold_no_book_until_it_hands_one_and_then_the_book_it_handed() {
    let bare = starts::Asks::default();
    assert!(
        bare.ends_read().is_none(),
        "asks whose node handed no book hold one"
    );

    let ended = [ended("h-1", 40, Some(0))];
    let (asks, mut read) = asks_reading(&ended);
    let book = asks.ends_read().expect("the book the node handed");
    assert_eq!(
        book.relayed_ended("tern"),
        answered(&ended),
        "what the book the asks hold answers"
    );
    assert_eq!(
        read.asked.try_recv().ok().as_deref(),
        Some("tern"),
        "the machine the handed book was asked of"
    );
}
