//! An arrangement over the biddings' link of skiff and tern, run
//! whole: what an end does with one the other end tells, and what it
//! tells the other end of those its own node hands it. Each frame is
//! said and read as the line that crosses.

use super::*;
use crate::facts::Here;

/// An arrangement as a node's file lays out one made at it, with
/// heron for `repository`, in `state`.
fn an_arrangement(repository: &str, state: &str) -> Value {
    json!({
        "person": "wren",
        "host": "harbour.example",
        "author": "heron",
        "repository": repository,
        "paths": [],
        "mode": "post",
        "state": state,
        "by": "press",
        "surface": "launcher",
        "at": "2026-12-15T12:00:00Z",
    })
}

/// An arrangement narrowed to paths that hold `letters` letters
/// between them, 300 a path at the most as a node keeps one.
fn narrowed(letters: usize) -> Value {
    let mut one = an_arrangement("harbour/tide", "stands");
    let paths: Vec<String> = (0..letters.div_ceil(300))
        .map(|nth| "p".repeat(300.min(letters - nth * 300)))
        .collect();
    one["paths"] = json!(paths);
    one
}

/// Tern says `arrangement` to skiff, as the line that tells one.
async fn tells(skiff: &mut Skiff, arrangement: &Value) {
    let line = json!({"Arrangement": {"arrangement": arrangement}});
    let said = skiff.tern.write_all(format!("{line}\n").as_bytes()).await;
    said.expect("tern speaks");
}

/// Skiff's end of a link its node keeps with tern, a machine a key
/// proved unless `tern` says otherwise, its node's socket in `dir`.
async fn linked_with(dir: &Path, tern: Tern, asks: starts::Asks) -> Skiff {
    let linked = Linked { tern, kept: true };
    skiff_linked(dir, &linked, tern_hello(), asks).await
}

/// The next line skiff's end says, as tern reads it.
async fn line_next(skiff: &mut Skiff) -> Value {
    let line = tokio::time::timeout(PATIENCE, skiff.says.next_line())
        .await
        .expect("skiff's end says its next frame in time")
        .expect("what skiff's end says is read")
        .expect("the link stands");
    serde_json::from_str(&line).expect("a frame is a line of JSON")
}

/// Waits, no longer than the case's patience, until skiff's end said
/// its machine as the link opened: so a machine it says after as one
/// its person is away from is one its node woke it to say.
async fn opened(skiff: &mut Skiff) {
    let said = async { while line_next(skiff).await.get("Machine").is_none() {} };
    let said = tokio::time::timeout(PATIENCE, said).await;
    said.expect("skiff's end says its machine in time");
}

/// Each bidding and each arrangement skiff's end, open already
/// ([`opened`]), tells tern, by the name of its frame and in the
/// order told, before it says its machine with `mark`, another than
/// the one it said last, which skiff's node has it say now. An end
/// woken tells what it owes before it says a move, so what it would
/// tell of all its node handed it before this has gone by then.
async fn told_before_it_says(skiff: &mut Skiff, mark: Here) -> Vec<(String, Value)> {
    skiff.away.store(mark == Here::Away, Ordering::SeqCst);
    skiff.asks.machine_moved(Some(mark));
    let mut told = Vec::new();
    let moved = async {
        loop {
            let line = line_next(skiff).await;
            for (frame, under) in [("Bidding", "bidding"), ("Arrangement", "arrangement")] {
                if let Some(said) = line.get(frame) {
                    told.push((frame.to_owned(), said[under].clone()));
                }
            }
            let moved = serde_json::from_value::<Frame>(line).is_ok_and(|frame| {
                let Frame::Machine(machine) = frame else {
                    return false;
                };
                (machine.here_mark.as_ref()).is_some_and(|said| said.mark == mark)
            });
            if moved {
                break;
            }
        }
    };
    let moved = tokio::time::timeout(PATIENCE, moved).await;
    moved.expect("skiff's end says its machine moved in time");
    told
}

/// `said` as [`told_before_it_says`] gives one told in `frame`.
fn in_frame(frame: &str, said: &Value) -> (String, Value) {
    (frame.to_owned(), said.clone())
}

// A machine a key proved, over a link this machine's node keeps,
// tells an arrangement: the node is asked to keep it as one that
// machine told, whole as it was told, and so it is with one longer
// than any bidding, since an arrangement holds paths. One a machine
// no key proved tells reaches no node, and the log says so in an
// arrangement's words.
#[tokio::test]
async fn an_arrangement_told_is_given_the_node_as_one_its_link_heard_from_whom_a_bidding_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
    let mut skiff = linked_with(dir.path(), Tern::Proven, starts::Asks::default()).await;
    let wide = narrowed(32 * 300);
    assert!(
        wide.to_string().len() > LONGEST,
        "the wide one is no longer than a bidding may be"
    );
    for told in [an_arrangement("harbour/tide", "ended"), wide] {
        tells(&mut skiff, &told).await;
        let kept = json!({"Ok": {"Arrangement": told}});
        assert_eq!(
            asked_next(&listener, "Arranged", &kept).await,
            json!({"Arranged": {"from": "tern", "arrangement": told}}),
            "what skiff's node is asked"
        );
    }
    let other = tempfile::tempdir().expect("a temporary folder");
    let _listener = UnixListener::bind(other.path().join("node.sock")).expect("a node listens");
    let mut skiff = linked_with(other.path(), Tern::Unproved, starts::Asks::default()).await;
    tells(&mut skiff, &an_arrangement("harbour/tide", "stands")).await;
    let said = said_of("tern told an arrangement", 1).await;
    assert_eq!(
        said,
        ["mycelium: tern told an arrangement over a link its key didn't prove, which is dropped"],
        "what the log says of it"
    );
}

// An arrangement a node keeps is under 40,000 bytes written, so one
// told past 49,152 is no arrangement and is dropped unread by the
// node, the log saying so once a link: the next its node is asked to
// keep is the one told after it.
#[tokio::test]
async fn an_arrangement_told_longer_than_its_bound_is_let_go_and_the_log_says_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
    let mut skiff = linked_with(dir.path(), Tern::Proven, starts::Asks::default()).await;
    let long = narrowed(49_152);
    for _ in 0..2 {
        tells(&mut skiff, &long).await;
    }
    let after = an_arrangement("harbour/oars", "stands");
    tells(&mut skiff, &after).await;
    let kept = json!({"Ok": {"Arrangement": after}});
    assert_eq!(
        asked_next(&listener, "Arranged", &kept).await,
        json!({"Arranged": {"from": "tern", "arrangement": after}}),
        "the next skiff's node is asked to keep"
    );
    assert_eq!(
        crate::lines::said_holding("tern told an arrangement"),
        ["mycelium: tern told an arrangement longer than 49152 bytes, which is dropped"],
        "what the log says of the two told before it, once"
    );
}

// What the node refuses is counted a link apart from the biddings it
// refuses, and said of the first in an arrangement's words; so is an
// answer that is no arrangement.
#[tokio::test]
async fn an_arrangement_the_node_keeps_none_of_is_counted_apart_and_said_in_its_own_words() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let listener = UnixListener::bind(dir.path().join("node.sock")).expect("the node listens");
    let mut skiff = linked_with(dir.path(), Tern::Proven, starts::Asks::default()).await;
    let ahead = json!({"Err": "no arrangement is kept: it was made 301 s ahead"});
    let another = json!({"Ok": {"Bidding": a_bidding("o/r#3")}});
    for (repository, answer) in [("harbour/tide", &ahead), ("harbour/oars", &another)] {
        let told = an_arrangement(repository, "stands");
        tells(&mut skiff, &told).await;
        assert_eq!(
            asked_next(&listener, "Arranged", answer).await,
            json!({"Arranged": {"from": "tern", "arrangement": told}}),
            "the ask that brings {repository}"
        );
    }
    let said = said_of("an arrangement tern told this machine isn't kept", 2).await;
    assert_eq!(
        said,
        [
            "mycelium: an arrangement tern told this machine isn't kept: no arrangement is \
             kept: it was made 301 s ahead; the first of this link its node refused, and the \
             next is said when there are ten",
            "mycelium: an arrangement tern told this machine isn't kept: its node answered no \
             arrangement; the first of this link its node answered otherwise, and the next is \
             said when there are ten",
        ],
        "one refused and one answered otherwise"
    );
}

// A link the node keeps tells the other end what the person arranged
// at this machine: every one its node handed it as the link opened,
// after the biddings, then each made after, an ending as any, and one
// again only once it stands differently.
#[tokio::test]
async fn a_link_its_node_keeps_tells_each_arrangement_made_here_once_after_the_biddings() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let (tide, oars) = (
        an_arrangement("harbour/tide", "stands"),
        an_arrangement("harbour/oars", "stands"),
    );
    asks.arrangements_told(Arc::new(vec![tide.clone(), oars.clone()]));
    asks.biddings_told(Arc::new(vec![a_bidding("o/r#1")]));
    let mut skiff = linked_with(dir.path(), Tern::Proven, asks).await;
    opened(&mut skiff).await;
    assert_eq!(
        told_before_it_says(&mut skiff, Here::Away).await,
        [
            in_frame("Bidding", &a_bidding("o/r#1")),
            in_frame("Arrangement", &tide),
            in_frame("Arrangement", &oars),
        ],
        "what stood as the link opened: the bidding, then each arrangement in the order handed"
    );
    let ended = an_arrangement("harbour/tide", "ended");
    let keel = an_arrangement("harbour/keel", "stands");
    let next = vec![ended.clone(), oars, keel.clone()];
    skiff.asks.arrangements_told(Arc::new(next.clone()));
    assert_eq!(
        told_before_it_says(&mut skiff, Here::Here).await,
        [
            in_frame("Arrangement", &ended),
            in_frame("Arrangement", &keel)
        ],
        "the ending and the one made since, and not the one that stands as told"
    );
    skiff.asks.arrangements_told(Arc::new(next));
    assert_eq!(
        told_before_it_says(&mut skiff, Here::Away).await,
        Vec::<(String, Value)>::new(),
        "what is kept as it was told, handed again"
    );
}

// An end that takes a bidding may be older than the arrangement's
// frame, and would skip one as a frame it can't read: an end whose
// hello says no `arrangements` is told none, though it is told the
// biddings its hello says it takes.
#[tokio::test]
async fn a_link_tells_no_arrangement_to_an_end_whose_hello_doesnt_say_it_takes_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut older = serde_json::to_value(tern_hello()).expect("a hello is written");
    (older.as_object_mut().expect("a hello is an object")).remove("arrangements");
    let older: Hello = serde_json::from_value(older).expect("an older hello is read");
    let asks = starts::Asks::default();
    asks.arrangements_told(Arc::new(vec![an_arrangement("harbour/tide", "stands")]));
    asks.biddings_told(Arc::new(vec![a_bidding("o/r#6")]));
    let linked = Linked {
        tern: Tern::Proven,
        kept: true,
    };
    let mut skiff = skiff_linked(dir.path(), &linked, older, asks).await;
    opened(&mut skiff).await;
    let after = vec![an_arrangement("harbour/oars", "stands")];
    skiff.asks.arrangements_told(Arc::new(after));
    assert_eq!(
        told_before_it_says(&mut skiff, Here::Away).await,
        [in_frame("Bidding", &a_bidding("o/r#6"))],
        "what an end that takes biddings alone was told"
    );
}
