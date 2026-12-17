//! What an end tells the other end of the biddings its own node
//! keeps, over a link run whole: each that stands as the link opens,
//! each kept after, once, and none to an end that takes none or
//! would believe none.

use super::*;
use crate::facts::Here;
use crate::link::asks::biddings::told::Telling;

/// The next frame skiff's end says, as tern reads it.
async fn said_next(skiff: &mut Skiff) -> Frame {
    let line = tokio::time::timeout(PATIENCE, skiff.says.next_line())
        .await
        .expect("skiff's end says its next frame in time")
        .expect("what skiff's end says is read")
        .expect("the link stands");
    serde_json::from_str(&line).expect("a frame")
}

/// The next bidding skiff's end tells tern, whatever else it says
/// before it, within the case's patience however much that is.
async fn told_next(skiff: &mut Skiff) -> Value {
    let told = async {
        loop {
            if let Frame::Bidding { bidding } = said_next(skiff).await {
                break bidding;
            }
        }
    };
    (tokio::time::timeout(PATIENCE, told).await).expect("skiff's end tells a bidding in time")
}

/// Waits, no longer than the case's patience, until skiff's end said
/// its machine as the link opened, its person here: so a machine it
/// says after as one its person is away from is one its node woke it
/// to say.
async fn opened(skiff: &mut Skiff) {
    let said = async {
        loop {
            if let Frame::Machine(machine) = said_next(skiff).await {
                break machine.here_mark.as_ref().map(|mark| mark.mark);
            }
        }
    };
    let mark = tokio::time::timeout(PATIENCE, said).await;
    let mark = mark.expect("skiff's end says its machine in time");
    assert_eq!(mark, Some(Here::Here), "the mark said as the link opened");
}

/// Each bidding skiff's end, open already ([`opened`]), tells tern
/// before it says its machine as one its person is away from, which
/// skiff's node has it say now. An end woken tells what it owes
/// before it says a move, so what it would tell of all its node
/// handed it before this has gone by then.
async fn told_before_it_says_away(skiff: &mut Skiff) -> Vec<Value> {
    skiff.away.store(true, Ordering::SeqCst);
    skiff.asks.machine_moved(Some(Here::Away));
    let mut told = Vec::new();
    let away = async {
        loop {
            match said_next(skiff).await {
                Frame::Bidding { bidding } => told.push(bidding),
                Frame::Machine(machine)
                    if (machine.here_mark.as_ref()).is_some_and(|mark| mark.mark == Here::Away) =>
                {
                    break;
                }
                _ => {}
            }
        }
    };
    let away = tokio::time::timeout(PATIENCE, away).await;
    away.expect("skiff's end says its person away in time");
    told
}

/// The bidding on `change` as it stands once the person declined it.
fn declined(change: &str) -> Value {
    let mut bidding = a_bidding(change);
    bidding["mode"] = json!("decline");
    bidding["at"] = json!("2026-12-15T12:00:01Z");
    bidding
}

// A link the node keeps tells the other end what the person bid at
// this machine: every bidding that stood as it opened, in the order
// handed, then each kept after, and one again only once it stands
// differently. One that stands no more is told to nobody, and what
// stands as it was told is told once however often it is handed.
#[tokio::test]
async fn a_link_its_node_keeps_tells_each_bidding_that_stands_once_and_anew_as_it_changes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let linked = Linked {
        tern: Tern::Proven,
        kept: true,
    };
    let asks = starts::Asks::default();
    asks.biddings_told(Arc::new(vec![a_bidding("o/r#1"), a_bidding("o/r#2")]));
    let mut skiff = skiff_linked(dir.path(), &linked, tern_hello(), asks).await;
    for change in ["o/r#1", "o/r#2"] {
        assert_eq!(
            told_next(&mut skiff).await,
            a_bidding(change),
            "one that stood as the link opened"
        );
    }
    let next = vec![a_bidding("o/r#1"), declined("o/r#2"), a_bidding("o/r#3")];
    skiff.asks.biddings_told(Arc::new(next));
    assert_eq!(
        told_next(&mut skiff).await,
        declined("o/r#2"),
        "the one that stands differently is told next, not the one that stands as told"
    );
    assert_eq!(
        told_next(&mut skiff).await,
        a_bidding("o/r#3"),
        "then the one kept since"
    );
    skiff.asks.biddings_told(Arc::new(vec![a_bidding("o/r#3")]));
    let last = vec![a_bidding("o/r#3"), a_bidding("o/r#4")];
    skiff.asks.biddings_told(Arc::new(last.clone()));
    assert_eq!(
        told_next(&mut skiff).await,
        a_bidding("o/r#4"),
        "two stood no more, which is told to nobody, and then one more was kept"
    );
    skiff.asks.biddings_told(Arc::new(last));
    assert_eq!(
        told_before_it_says_away(&mut skiff).await,
        Vec::<Value>::new(),
        "what stands as it was told, handed again"
    );
}

// The machine that made another is the one that machine takes a
// bidding from, though the two tell each other no carries: so a link
// whose way releases the other end tells it what the person bid, and
// ahead of the move its node says in the same wake.
#[tokio::test]
async fn a_link_tells_a_machine_this_one_made_what_stands_ahead_of_a_move_it_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let linked = Linked {
        tern: Tern::Made,
        kept: true,
    };
    let asks = starts::Asks::default();
    let mut skiff = skiff_linked(dir.path(), &linked, tern_hello(), asks).await;
    opened(&mut skiff).await;
    skiff.asks.biddings_told(Arc::new(vec![a_bidding("o/r#5")]));
    assert_eq!(
        told_before_it_says_away(&mut skiff).await,
        [a_bidding("o/r#5")],
        "what the machine skiff made is told before the move said with it"
    );
}

// An end older than the frame skips it, and a worker takes a bidding
// from the machine that made it alone: an end whose hello says no
// `biddings` is told none, nor is a worker of this machine that it
// didn't make, whatever stood as the link opened or is kept after.
#[tokio::test]
async fn a_link_tells_none_to_an_end_that_takes_none_or_would_believe_none() {
    let untaken = Hello {
        biddings: false,
        ..tern_hello()
    };
    let cases = [
        (Tern::Proven, untaken, "an end whose hello says no biddings"),
        (Tern::Worker, tern_hello(), "a worker skiff didn't make"),
    ];
    for (tern, hello, which) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let linked = Linked { tern, kept: true };
        let asks = starts::Asks::default();
        asks.biddings_told(Arc::new(vec![a_bidding("o/r#6")]));
        let mut skiff = skiff_linked(dir.path(), &linked, hello, asks).await;
        opened(&mut skiff).await;
        let after = vec![a_bidding("o/r#6"), a_bidding("o/r#7")];
        skiff.asks.biddings_told(Arc::new(after));
        assert_eq!(
            told_before_it_says_away(&mut skiff).await,
            Vec::<Value>::new(),
            "what was told {which}"
        );
    }
}

// An end says its machine again only as its node says a move, each
// said counted as another: a wake that brings biddings alone is none.
#[test]
fn a_wake_is_a_move_only_where_the_node_said_one_since_the_end_last_looked() {
    let (mut telling, mut woke) = (Telling::default(), Woke::default());
    assert!(
        !telling.moved(&woke),
        "the wake of an end just opened, its node having said no move"
    );
    woke.moved(Some(Here::Away));
    assert!(telling.moved(&woke), "the first wake after a move was said");
    assert!(
        !telling.moved(&woke),
        "a wake after it with no move said since, as one of biddings alone"
    );
    woke.moved(Some(Here::Away));
    assert!(
        telling.moved(&woke),
        "the same word said again is another move"
    );
}
