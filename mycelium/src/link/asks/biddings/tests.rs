//! Whose bidding an end takes, how many wait on the node and what
//! the log says of one let go, the asking of the node for each, and
//! a link run whole that hears one.

use super::*;
use crate::link::dial::{self, Connection};
use crate::link::frames::read_and_sent::send;
use crate::link::frames::tally::Counted;
use crate::link::membership::{Membership, Proven, Realm};
use crate::link::starts::{self, Asking, Starting};
use crate::link::tests::makers::dialled_starting;
use crate::link::{Frame, run};
use crate::store::memory::Memory;
use serde_json::json;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream, WriteHalf};
use tokio::net::UnixListener;

/// How long a case waits on what it expects before it fails.
const PATIENCE: Duration = Duration::from_secs(30);

/// A bidding as a node's file lays one out, on the change `change`.
fn a_bidding(change: &str) -> Value {
    json!({
        "change": change,
        "person": "wren",
        "mode": "post",
        "by": "press",
        "surface": "launcher",
        "at": "2026-12-15T12:00:00Z",
    })
}

/// The lines the log holds that say `words`, once `at_least` of them
/// are said.
async fn said_of(words: &str, at_least: usize) -> Vec<String> {
    let waited = tokio::time::timeout(PATIENCE, async {
        loop {
            let said = crate::lines::said_holding(words);
            if said.len() >= at_least {
                return said;
            }
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    });
    let said = crate::lines::said_holding(words);
    waited
        .await
        .unwrap_or_else(|_| panic!("{at_least} lines saying {words:?} in time, of {said:?}"))
}

// A bidding stands for what the person bid, so an end takes one only
// from a machine a key proved, and of those only one it tells its
// carries with or the one that made it: a worker's link shows no
// carries, and a machine this one made is neither.
#[test]
fn a_bidding_is_taken_from_a_proven_machine_that_shows_carries_or_made_this_one() {
    for own in [(true, false), (false, true), (true, true)] {
        assert_eq!(
            whose(true, own, true),
            Ok(()),
            "a proven end that shows carries or made this machine, {own:?}"
        );
        assert_eq!(
            whose(false, own, true),
            Err(LetGo::Unproved),
            "the same end over a link no key proved, {own:?}"
        );
        assert_eq!(
            whose(true, own, false),
            Err(LetGo::Nodeless),
            "the same end where no node takes one, {own:?}"
        );
    }
    assert_eq!(
        whose(true, (false, false), true),
        Err(LetGo::NotItsOwn),
        "a proven end that neither shows carries nor made this machine"
    );
    assert_eq!(
        whose(false, (false, false), false),
        Err(LetGo::Unproved),
        "what no key proved is said first"
    );
}

// An end that tells biddings faster than the node keeps them grows
// nothing here: as many as may wait do, in the order told, and one
// told past them is let go. Each reason one is let go for is said
// once a link.
#[test]
fn a_bidding_told_past_those_that_may_wait_is_let_go_and_a_reason_is_first_once() {
    let (for_node, mut from_end) = for_node();
    for told in 0..WAITING_MOST {
        assert_eq!(for_node.bid(json!(told)), Ok(()), "the wait of {told}");
    }
    assert_eq!(
        for_node.bid(json!("one more")),
        Err(LetGo::Crowded),
        "one told while {WAITING_MOST} wait"
    );
    assert_eq!(
        from_end.biddings.try_recv().ok(),
        Some(json!(0)),
        "the first told is the first given"
    );
    assert_eq!(
        for_node.bid(json!("with a place free")),
        Ok(()),
        "one told once one was given"
    );
    assert!(
        for_node.first(LetGo::Crowded),
        "a reason not yet said on this link is to say"
    );
    assert!(
        !for_node.first(LetGo::Crowded),
        "the same reason is said once"
    );
    assert!(
        for_node.first(LetGo::Uncarried),
        "another reason is still to say"
    );
    drop(from_end);
    assert_eq!(
        for_node.bid(json!("to nothing")),
        Err(LetGo::Uncarried),
        "one told where nothing gives the node any"
    );
}

// What the log says of one let go names the machine that told it and
// why, in words that say what to look at.
#[test]
fn each_reason_a_bidding_is_let_go_for_is_said_in_its_own_words() {
    let said = |why: LetGo| why.said("tern");
    assert_eq!(
        said(LetGo::Unproved),
        "tern told a bidding over a link its key didn't prove, which is dropped",
        "of an end no key proved"
    );
    assert_eq!(
        said(LetGo::NotItsOwn),
        "tern told a bidding, which is taken only over a link whose two ends tell each other \
         their carries or from the machine that made this one, so it is dropped",
        "of an end that is neither"
    );
    assert_eq!(
        said(LetGo::Nodeless),
        "tern told a bidding, which no node here takes",
        "where no node is"
    );
    assert_eq!(
        said(LetGo::Uncarried),
        "tern told a bidding over a link this machine's node doesn't keep, which hands it \
         none, so it is dropped",
        "over a link the other end dialled"
    );
    assert_eq!(
        said(LetGo::Crowded),
        "tern told a bidding while 64 wait on this machine's node, so it is dropped",
        "past those that may wait"
    );
}

/// Takes the asks of the node behind `listener` until one brings a
/// bidding a link heard, answers that one the line `answer` and gives
/// what it asked. Any other ask, as a link's of what its machine is,
/// is answered that this node answers none such.
async fn bidden_next(listener: &UnixListener, answer: &Value) -> Value {
    loop {
        let (stream, _) = tokio::time::timeout(PATIENCE, listener.accept())
            .await
            .expect("the node is asked in time")
            .expect("the node takes the call");
        let (reading, mut writing) = stream.into_split();
        let mut lines = BufReader::new(reading).lines();
        let line = lines.next_line().await.expect("the ask is read");
        let asked: Value =
            serde_json::from_str(&line.expect("an ask is said")).expect("an ask is JSON");
        let bidden = asked.get("Bidden").is_some();
        let other = json!({"Err": "a node of these cases answers a bidding alone"});
        let says = if bidden { answer } else { &other };
        let wrote = writing.write_all(format!("{says}\n").as_bytes()).await;
        if bidden {
            // Any other asker may have hung up by now; this one waits.
            wrote.expect("the node answers");
            return asked;
        }
    }
}

// Each bidding told is asked of the node as one a link heard, under
// the name of the machine that told it, one at a time and in the
// order told. What the node refuses is said, once for as long as it
// refuses for the same reason, so a machine that tells a hundred
// the node won't keep writes one line.
#[tokio::test]
async fn each_bidding_told_is_asked_of_the_node_in_order_and_a_refusal_said_once_while_it_stays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node.sock");
    let listener = UnixListener::bind(&node).expect("the node listens");
    let (telling, told) = mpsc::channel(WAITING_MOST);
    let _giving = to_node(node, "tern", told);
    let changes = ["o/r#1", "o/r#2", "o/r#3", "o/r#4", "o/r#5"];
    for change in changes {
        (telling.send(a_bidding(change)).await).expect("a bidding waits");
    }
    let old = json!({"Err": "no bidding is kept: it was bid over 30 days ago"});
    let kept = json!({"Ok": {"Bidding": a_bidding("o/r#3")}});
    let ahead = json!({"Err": "no bidding is kept: it was bid 301 s ahead"});
    let answers = [&old, &old, &kept, &old, &ahead];
    for (change, answer) in changes.into_iter().zip(answers) {
        assert_eq!(
            bidden_next(&listener, answer).await,
            json!({"Bidden": {"from": "tern", "bidding": a_bidding(change)}}),
            "the ask that brings {change}"
        );
    }
    let said = said_of("a bidding tern told this machine isn't kept", 2).await;
    assert_eq!(
        said,
        [
            "mycelium: a bidding tern told this machine isn't kept: no bidding is kept: it was \
             bid over 30 days ago",
            "mycelium: a bidding tern told this machine isn't kept: no bidding is kept: it was \
             bid 301 s ahead",
        ],
        "three refused for one reason, one kept between them, and one for another"
    );
}

/// How skiff's end of a link with tern is let in and runs.
struct Linked {
    /// Whether a key proved tern.
    proven: bool,
    /// Whether tern is a worker of skiff's.
    worker: bool,
    /// Whether skiff's node keeps the link, having dialled it, or
    /// tern dialled it.
    kept: bool,
}

/// Skiff's end of a link with tern, as `linked` says, its node's
/// socket in `dir`, tern having said its hello, that it has nothing
/// and the bidding `told`: tern's writing half, kept so the link
/// stands.
async fn tern_tells_skiff(dir: &Path, linked: &Linked, told: Value) -> WriteHalf<DuplexStream> {
    let there: starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let asking = if linked.kept {
        Asking::Kept(starts::Asks::default(), there)
    } else {
        Asking::Dialled
    };
    let starting = Starting {
        asking: Some(asking),
        ..dialled_starting(dir, dir.join("node.sock"))
    };
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let connection = Connection {
        reading: Box::new(reading),
        writing: Box::new(writing),
        keep: Box::new(()),
        said: None,
        releases: false,
        worker: linked.worker,
        keeps_copies: None,
        hello_within: Some(dial::HELLO_WITHIN),
        named: None,
        booked: None,
        lined: None,
        way: None,
        reached: None,
    };
    let realm = |machine: &str| Realm {
        name: "work".to_owned(),
        machine: machine.to_owned(),
    };
    let (skiff, proven) = (realm("skiff"), linked.proven);
    tokio::spawn(async move {
        let (store, starting) = (Memory::default(), Some(starting));
        if proven {
            let by_its_key = Proven {
                by: skiff,
                far: "tern".to_owned(),
            };
            run(store, &by_its_key, connection, None, starting).await
        } else {
            run(store, &skiff, connection, None, starting).await
        }
    });
    let (_far_reading, mut far_writing) = tokio::io::split(far);
    let frames = [
        Frame::Hello(realm("tern").hello()),
        Frame::Have {
            messages: Vec::new(),
            living: Some(Vec::new()),
        },
        Frame::Bidding { bidding: told },
    ];
    for frame in &frames {
        send(&mut Counted::new(&mut far_writing, 0), frame)
            .await
            .expect("tern speaks");
    }
    far_writing
}

/// Whether the node behind `listener` is asked to keep no bidding
/// for as long as a link takes to give one many times over.
async fn bidden_nothing(listener: &UnixListener) -> bool {
    let none = json!({"Err": "no bidding is kept: a node of these cases keeps none"});
    tokio::time::timeout(Duration::from_millis(300), bidden_next(listener, &none))
        .await
        .is_err()
}

// A machine a key proved, over a link this machine's node dialled and
// so keeps, tells a bidding: the node is asked to keep it as one that
// machine told, whole as it was told.
#[tokio::test]
async fn a_link_its_node_keeps_asks_the_node_to_keep_a_bidding_a_proven_machine_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
    let linked = Linked {
        proven: true,
        worker: false,
        kept: true,
    };
    let _tern = tern_tells_skiff(dir.path(), &linked, a_bidding("o/r#7")).await;
    let kept = json!({"Ok": {"Bidding": a_bidding("o/r#7")}});
    assert_eq!(
        bidden_next(&listener, &kept).await,
        json!({"Bidden": {"from": "tern", "bidding": a_bidding("o/r#7")}}),
        "what skiff's node is asked"
    );
}

// A worker speaks for its own sessions and never for the person, and
// a machine no key proved is whoever it says it is: a bidding either
// tells reaches no node, and the log says which it was.
#[tokio::test]
async fn a_bidding_a_worker_or_a_machine_no_key_proved_tells_reaches_no_node() {
    let unproved = Linked {
        proven: false,
        worker: false,
        kept: true,
    };
    let worker = Linked {
        proven: true,
        worker: true,
        kept: true,
    };
    let cases = [
        (unproved, "over a link its key didn't prove"),
        (worker, "which is taken only over a link whose two ends"),
    ];
    for (linked, why) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
        let before = crate::lines::said_holding("tern told a bidding").len();
        let _tern = tern_tells_skiff(dir.path(), &linked, a_bidding("o/r#8")).await;
        let said = said_of("tern told a bidding", before + 1).await;
        assert!(
            said.last().is_some_and(|line| line.contains(why)),
            "the line said of it, which holds {why:?}: {said:?}"
        );
        assert!(
            bidden_nothing(&listener).await,
            "the node was asked to keep it, the log having said {why:?}"
        );
    }
}

// A link the other machine dialled runs apart from this machine's
// node, which takes a bidding from its own process alone: one told
// over it is let go, and said so once however many are told.
#[tokio::test]
async fn a_bidding_told_over_a_link_the_other_machine_dialled_is_let_go_and_said_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let linked = Linked {
        proven: true,
        worker: false,
        kept: false,
    };
    let mut tern = tern_tells_skiff(dir.path(), &linked, a_bidding("o/r#9")).await;
    let again = Frame::Bidding {
        bidding: a_bidding("o/r#10"),
    };
    let sentinel = Frame::Bidding {
        bidding: json!("unread by a node, and told last"),
    };
    for frame in [&again, &sentinel] {
        send(&mut Counted::new(&mut tern, 0), frame)
            .await
            .expect("tern speaks");
    }
    let said = said_of("tern told a bidding", 1).await;
    // Heard in the order told, so once tern's next word is heard all
    // three were.
    let presence = Frame::presence("tern01".to_owned(), json!({"session": "tern01"}));
    send(&mut Counted::new(&mut tern, 0), &presence)
        .await
        .expect("tern speaks");
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(
        crate::lines::said_holding("tern told a bidding"),
        said,
        "what is said of three told is what was said of the first"
    );
    assert_eq!(
        said,
        [
            "mycelium: tern told a bidding over a link this machine's node doesn't keep, which \
          hands it none, so it is dropped"
        ],
        "the one line"
    );
}
