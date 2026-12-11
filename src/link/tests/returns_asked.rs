//! When an end of a link asks its node of its held sessions' returns,
//! and of which of them: the pace under its asks.
//!
//! Our council 000157, 11 December 2026: the cases that hear a
//! return's words cross a link (`returns_said.rs`) hold what is said
//! and none of when it is asked. So an end that asked at every pass,
//! or never again of a hold that changed hands, or of the same 1024
//! at every ask where a machine holds more, or told of a node it
//! can't ask at every ask, passed them all. These hold the keeper of
//! what a node said by itself, with no link run: each ask is awaited,
//! and kept as answered as long ago as its case says, so nothing here
//! waits on a clock.

use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::time::Instant;

use super::super::returns::{Learned, Returns};
use super::super::started::{Told, Unasked};
use super::*;
use crate::wire::Returned;

/// Longer ago than an end waits before it asks of a session again.
const LONG_AGO: Duration = Duration::from_secs(31);

/// Not as long ago as that, by more than a slow machine loses
/// between an answer kept and the next ask: so the wait these hold
/// is one longer than this and no longer than [`LONG_AGO`].
const LATELY: Duration = Duration::from_secs(10);

/// An end's keeper of what its node says, with where its asks'
/// answers come out and where its node listens.
struct Asker {
    returns: Returns,
    learning: mpsc::UnboundedReceiver<Learned>,
    node: PathBuf,
}

/// An asker of a node at `node`, which nothing has asked yet.
fn asker(node: &Path) -> Asker {
    let (returns, learning) = Returns::new();
    Asker {
        returns,
        learning,
        node: node.to_owned(),
    }
}

/// A node on `node` that tells `heard` the sessions each ask of
/// returns names, in the ask's order, and says of each that it stood
/// in `hold00` before.
fn naming_node(node: &Path, heard: mpsc::UnboundedSender<Vec<String>>) {
    let stood = Returned {
        held_before: vec!["hold00".to_owned()],
        ..Returned::default()
    };
    saying_node(node, heard, stood);
}

/// A node on `node` that tells `heard` the sessions each ask of
/// returns names, in the ask's order, and says `stood` of each.
fn saying_node(node: &Path, heard: mpsc::UnboundedSender<Vec<String>>, stood: Returned) {
    let listener = tokio::net::UnixListener::bind(node).expect("the node listens");
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let heard = heard.clone();
            let stood = stood.clone();
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                    return;
                };
                let reply: Reply = match serde_json::from_str::<crate::wire::Request>(&line) {
                    Ok(crate::wire::Request::Returns(sessions)) => {
                        let _ = heard.send(sessions.clone());
                        Ok(Response::Returns(
                            (sessions.into_iter())
                                .map(|session| (session, stood.clone()))
                                .collect(),
                        ))
                    }
                    _ => Err(format!("not a request this node answers: {line}")),
                };
                let mut said = serde_json::to_vec(&reply).expect("a reply");
                said.push(b'\n');
                let _ = writing.write_all(&said).await;
            });
        }
    });
}

/// The one ask `end` makes of `held`, awaited and kept as answered
/// `ago` before now: what the end would tell of it, and whether it
/// moved a word. An ask must be due, or this is a red.
async fn asks(end: &mut Asker, held: &BTreeMap<&str, &str>, ago: Duration) -> (Option<Told>, bool) {
    end.returns.ask(&end.node, held);
    let learned = tokio::time::timeout(PATIENCE, end.learning.recv())
        .await
        .expect("an ask was due")
        .expect("and its answer comes");
    let at = (Instant::now().checked_sub(ago)).expect("the clock reaches that far back");
    end.returns.learned(learned, at)
}

/// The sessions the one ask the node has heard since the last read
/// named, in its order.
fn named(heard: &mut mpsc::UnboundedReceiver<Vec<String>>) -> Vec<String> {
    let named = heard.try_recv().expect("the node heard an ask");
    assert!(heard.try_recv().is_err(), "and no second one");
    named
}

// A session asked about is due again half a minute on and no sooner,
// whatever the node said of it: one asked about lately is left out of
// the next ask, which names only what is due.
#[tokio::test]
async fn a_held_session_is_asked_about_again_half_a_minute_on_and_no_sooner() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (hearing, mut heard) = mpsc::unbounded_channel();
    naming_node(&dir.path().join("node.sock"), hearing);
    let mut end = asker(&dir.path().join("node.sock"));

    let held = BTreeMap::from([("lane01", "hold01")]);
    asks(&mut end, &held, LATELY).await;
    assert_eq!(
        named(&mut heard),
        ["lane01"],
        "a session never asked about is due"
    );

    let held = BTreeMap::from([("lane01", "hold01"), ("lane02", "hold02")]);
    asks(&mut end, &held, LONG_AGO).await;
    assert_eq!(
        named(&mut heard),
        ["lane02"],
        "one asked about lately is not due, beside one that is"
    );

    let held = BTreeMap::from([
        ("lane01", "hold01"),
        ("lane02", "hold02"),
        ("lane03", "hold03"),
    ]);
    asks(&mut end, &held, LATELY).await;
    assert_eq!(
        named(&mut heard),
        ["lane03", "lane02"],
        "one asked about longer ago than half a minute is due again, after one never \
         asked about, and the first is not yet"
    );
}

// A hold that changes hands moves both words, so its session is asked
// about at once under the new hold, however lately it was asked about
// under the old.
#[tokio::test]
async fn a_session_another_hold_comes_to_keep_is_asked_about_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (hearing, mut heard) = mpsc::unbounded_channel();
    naming_node(&dir.path().join("node.sock"), hearing);
    let mut end = asker(&dir.path().join("node.sock"));

    asks(&mut end, &BTreeMap::from([("lane01", "hold01")]), LATELY).await;
    assert_eq!(
        named(&mut heard),
        ["lane01"],
        "asked about under its first hold"
    );

    let held = BTreeMap::from([("lane01", "hold09"), ("lane02", "hold02")]);
    asks(&mut end, &held, LATELY).await;
    assert_eq!(
        named(&mut heard),
        ["lane02", "lane01"],
        "asked about again at once under the hold that keeps it now"
    );

    let held = BTreeMap::from([
        ("lane01", "hold09"),
        ("lane02", "hold02"),
        ("lane03", "hold03"),
    ]);
    asks(&mut end, &held, LATELY).await;
    assert_eq!(
        named(&mut heard),
        ["lane03"],
        "and not again under that same hold until half a minute is gone"
    );
}

// What the node said of a session, and when it was asked, are
// forgotten once no hold keeps it: it has neither word then, and one
// a hold keeps again is asked about as one never asked about.
#[tokio::test]
async fn what_a_node_said_of_a_session_is_forgotten_once_no_hold_keeps_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (hearing, mut heard) = mpsc::unbounded_channel();
    naming_node(&dir.path().join("node.sock"), hearing);
    let mut end = asker(&dir.path().join("node.sock"));

    let held = BTreeMap::from([("lane01", "hold01"), ("lane02", "hold02")]);
    let (told, moved) = asks(&mut end, &held, LATELY).await;
    assert_eq!(
        named(&mut heard),
        ["lane01", "lane02"],
        "both are asked about"
    );
    assert_eq!(
        (told, moved),
        (None, true),
        "a word moved, and nothing is told"
    );
    let before = |end: &Asker, lane: &str| end.returns.of(lane).map(|of| of.held_before.clone());
    assert_eq!(
        before(&end, "lane01"),
        Some(vec!["hold00".to_owned()]),
        "what the node said of it is kept"
    );

    // The pass that finds it unheld asks of the one still held, which
    // is not due, so nothing goes; what was said of the other is gone.
    end.returns
        .ask(&end.node, &BTreeMap::from([("lane02", "hold02")]));
    assert_eq!(
        (before(&end, "lane01"), before(&end, "lane02")),
        (None, Some(vec!["hold00".to_owned()])),
        "what was said of the one no hold keeps is forgotten, and not the other's"
    );

    asks(&mut end, &held, LATELY).await;
    assert_eq!(
        named(&mut heard),
        ["lane01"],
        "held again it is asked about at once, as one never asked about, and alone"
    );
}

// One ask names 1024 sessions at the most. Past that many, those
// never asked about go first and then those asked about longest ago,
// so none waits behind the same ones at every ask.
#[tokio::test]
async fn past_the_most_an_ask_names_those_never_asked_about_go_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (hearing, mut heard) = mpsc::unbounded_channel();
    naming_node(&dir.path().join("node.sock"), hearing);
    let mut end = asker(&dir.path().join("node.sock"));

    let lanes: Vec<String> = (0..1030).map(|n| format!("lane{n:04}")).collect();
    let held: BTreeMap<&str, &str> = (lanes.iter())
        .map(|lane| (lane.as_str(), "hold01"))
        .collect();
    asks(&mut end, &held, LONG_AGO).await;
    let first = named(&mut heard);
    assert_eq!(
        (first.len(), first[0].as_str(), first[1023].as_str()),
        (1024, "lane0000", "lane1023"),
        "the first ask names as many as one may, lowest first"
    );

    asks(&mut end, &held, LONG_AGO).await;
    let again = named(&mut heard);
    assert_eq!(again.len(), 1024, "the next names as many, all being due");
    assert_eq!(
        again[..6],
        lanes[1024..],
        "the six the first left out go first, never asked about"
    );
    assert_eq!(
        (again[6].as_str(), again[1023].as_str()),
        ("lane0000", "lane1017"),
        "then those asked about longest ago, six of them left out in their turn"
    );
}

// A node the end can't ask is told of once and not at every ask, and
// told of again once it answers; an ask that found no node moves no
// word.
#[tokio::test]
async fn a_node_an_end_cant_ask_is_told_of_once_until_it_answers_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut end = asker(&dir.path().join("node.sock"));
    let held = BTreeMap::from([("lane01", "hold01")]);

    let first = asks(&mut end, &held, LONG_AGO).await;
    assert_eq!(
        first,
        (Some(Told::Unasked(Unasked::NoNode)), false),
        "the first ask that finds no node is told, and moves no word"
    );
    let second = asks(&mut end, &held, LONG_AGO).await;
    assert_eq!(second, (None, false), "the next is not told again");
    assert!(
        end.returns.of("lane01").is_none(),
        "and nothing is said of it"
    );

    let (hearing, mut heard) = mpsc::unbounded_channel();
    naming_node(&end.node, hearing);
    let third = asks(&mut end, &held, LONG_AGO).await;
    assert_eq!(
        named(&mut heard),
        ["lane01"],
        "the node hears the ask once it listens"
    );
    assert_eq!(
        third,
        (Some(Told::Again), true),
        "that it answers again is told, and its word moves"
    );
    let fourth = asks(&mut end, &held, LONG_AGO).await;
    assert_eq!(
        (named(&mut heard), fourth),
        (vec!["lane01".to_owned()], (None, false)),
        "and an answer that says the same is told of no more and moves nothing"
    );
}

// Our council 000158 (F5), 11 December 2026: an answer that names a
// session with neither word, as an end reads one whose every word it
// couldn't read, was kept as something said, which no node says, and
// counted as a word moved, so the session's presence went once more
// for nothing. It is none said: nothing is kept and nothing moves.
#[tokio::test]
async fn a_session_its_node_names_with_neither_word_is_none_said_and_moves_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (hearing, _heard) = mpsc::unbounded_channel();
    saying_node(&dir.path().join("node.sock"), hearing, Returned::default());
    let mut end = asker(&dir.path().join("node.sock"));

    let held = BTreeMap::from([("lane01", "hold01")]);
    let (told, moved) = asks(&mut end, &held, LATELY).await;
    assert!(
        told.is_none() && !moved,
        "an entry with neither word moves no word: {told:?}"
    );
    assert!(
        end.returns.of("lane01").is_none(),
        "and nothing is kept as said of its session"
    );
}
