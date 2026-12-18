//! What an end that runs apart from its node says to that node of
//! the sessions its far end says are stuck: beside how its lines
//! fared, all of them in each word and an object that names none
//! where there is none, at once as one comes or is taken back, and
//! again until its node takes it.
//!
//! An end keeps what it hears of a far session stuck beside that
//! session's presence, in memory alone. Where the end runs in its
//! node's own process the node reads it there. An end the other
//! machine dialled runs apart, as SSH starts it, and its node read
//! nothing of what it kept: no record on a machine that was dialled
//! said what the dialling machine says of a session stuck.

use super::*;

/// A word as a node says one of a session held where nothing
/// presents, for `seconds`.
fn stuck_for(seconds: u64) -> Value {
    let of = format!("hold a0466b52 has run {seconds} s");
    json!({"why": "not-presenting", "since": 1_000, "by": "node", "of": of})
}

/// Skiff's presence of `session`, with what skiff's node says it is
/// stuck on beside it, or nothing.
fn said_stuck(session: &str, stuck: Option<&Value>) -> Frame {
    Frame::Presence {
        session: session.to_owned(),
        body: json!({"session": session, "addresses": [], "groups": [], "doing": "waits"}),
        leases: None,
        held: None,
        stuck: stuck.cloned(),
        started_by: None,
        held_before: Vec::new(),
        returning: None,
        started_on: crate::wire::StartedOnSaid::default(),
    }
}

/// What the next word the stand-in node hears says of the sessions
/// stuck, or of the first of the next few that says `wanted`.
async fn stuck_heard(heard: &mut mpsc::UnboundedReceiver<Value>, wanted: &Value) -> Value {
    let mut said = Value::Null;
    for _ in 0..4 {
        let word = tokio::time::timeout(PATIENCE, heard.recv())
            .await
            .expect("the end says a word to its node")
            .expect("the node hears on");
        said = word["stuck"].clone();
        if said == *wanted {
            break;
        }
    }
    said
}

/// A stand-in node on `dir` that answers as `noting` says, what it
/// hears, and kestrel's end of a link skiff dialled beside it.
async fn apart(
    dir: &std::path::Path,
    noting: Noting,
) -> (
    watch::Sender<Noting>,
    mpsc::UnboundedReceiver<Value>,
    SkiffsLink,
) {
    let (noting, noted) = watch::channel(noting);
    let (hearing, heard) = mpsc::unbounded_channel();
    noting_node(dir, noted, hearing);
    let link = kestrel_apart(&Memory::default(), dir, &[]).await;
    (noting, heard, link)
}

// Home's node said its own session stuck, the worker's end of the
// link home dialled heard it, and the worker's node, which makes the
// session's record there, read none. The end says to its node what
// it hears, with the word it already says of how its lines fared:
// none stuck as it begins, each word as it comes, and none again
// once the far end takes it back.
#[tokio::test(start_paused = true)]
async fn an_end_apart_says_to_its_node_what_its_far_end_says_a_session_is_stuck_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_noting, mut heard, (_end, _lines, mut skiff)) = apart(dir.path(), Noting::Noted).await;
    assert_eq!(
        stuck_heard(&mut heard, &json!({})).await,
        json!({}),
        "as it begins it says that its far end says none stuck"
    );

    let said = stuck_for(45);
    says(&mut skiff, &[said_stuck("lane-1", Some(&said))]).await;
    let wanted = json!({"lane-1": said});
    assert_eq!(
        stuck_heard(&mut heard, &wanted).await,
        wanted,
        "the word skiff says of its session goes to kestrel's node, whole"
    );
    says(&mut skiff, &[said_stuck("lane-2", Some(&stuck_for(50)))]).await;
    let both = json!({"lane-1": stuck_for(45), "lane-2": stuck_for(50)});
    assert_eq!(
        stuck_heard(&mut heard, &both).await,
        both,
        "and a second with the first, since each word says all there is"
    );
    says(&mut skiff, &[said_stuck("lane-1", None)]).await;
    let second = json!({"lane-2": stuck_for(50)});
    assert_eq!(
        stuck_heard(&mut heard, &second).await,
        second,
        "one taken back is named no more"
    );
}

// A word the node doesn't take is lost, and what it said of the
// sessions with it: the end says it again in the next, ten seconds
// on, until one is taken.
#[tokio::test(start_paused = true)]
async fn what_its_node_did_not_take_of_the_sessions_stuck_is_said_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (noting, mut heard, (_end, _lines, mut skiff)) = apart(dir.path(), Noting::Noted).await;
    stuck_heard(&mut heard, &json!({})).await;

    noting.send(Noting::Unread).expect("the node still stands");
    let wanted = json!({"lane-1": stuck_for(45)});
    says(&mut skiff, &[said_stuck("lane-1", Some(&stuck_for(45)))]).await;
    assert_eq!(
        stuck_heard(&mut heard, &wanted).await,
        wanted,
        "the word goes to a node that doesn't read it"
    );
    assert_eq!(
        stuck_heard(&mut heard, &wanted).await,
        wanted,
        "and again in the next, since none was taken"
    );
    noting.send(Noting::Noted).expect("the node still stands");
    assert_eq!(
        stuck_heard(&mut heard, &wanted).await,
        wanted,
        "and to the node that takes it"
    );
}

// The node keeps what an end said of the sessions only while that
// end keeps saying it stands, so the word that says so each minute,
// naming no line, says all the sessions stuck again.
#[tokio::test(start_paused = true)]
async fn the_word_an_end_says_each_minute_says_the_sessions_stuck_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_noting, mut heard, (_end, _lines, mut skiff)) = apart(dir.path(), Noting::Noted).await;
    let wanted = json!({"lane-1": stuck_for(45)});
    says(&mut skiff, &[said_stuck("lane-1", Some(&stuck_for(45)))]).await;
    assert_eq!(stuck_heard(&mut heard, &wanted).await, wanted, "it is said");

    let began = tokio::time::Instant::now();
    let again = tokio::time::timeout(Duration::from_secs(90), heard.recv())
        .await
        .expect("the end says a word within a minute and a half")
        .expect("the node hears on");
    assert!(
        began.elapsed() >= Duration::from_secs(30),
        "no word goes while nothing moved: {again}"
    );
    assert_eq!(
        again["stuck"], wanted,
        "the minute's word says the sessions stuck, whole: {again}"
    );
}
