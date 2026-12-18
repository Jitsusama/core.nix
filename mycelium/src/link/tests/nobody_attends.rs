//! A start that says nobody attends its session, asked over a link:
//! it crosses only to an end whose hello says its node keeps that
//! word, and the asker of any other is told what would mend it and
//! who is told of it.
//!
//! The lead's ruling of 11 December 2026: a session started to work
//! with nobody watching must put nothing to the person. An end from
//! before the word reads such a start without it and starts a
//! session that asks as an attended one does, so the word would be
//! lost on exactly the road it was said for.

use super::*;

mod rehearsal;

/// What the asker of a start nobody attends is told by skiff's link
/// of tern, an end whose hello says nothing of keeping the word.
const TOO_OLD: &str = "tern's mycelium is too old to keep a start as one nobody attends: its node \
    would read the start without the word and start a session that asks as an attended one \
    does, so it was asked nothing. What mends it is a build of mycelium there that keeps the \
    word, this one or a later, which is for whoever keeps that machine to bring about; until \
    then such a start is kept so where it names skiff, or another machine whose mycelium is \
    such a build: a session that meets this tells its orchestrator, as a finding";

/// A start of pi that says nobody attends its session where
/// `unattended`: written and read as the link's line is.
fn a_start(unattended: bool) -> Start {
    let mut said = serde_json::to_value(makers::bare_start()).expect("a start is JSON");
    said["command"] = json!(["pi"]);
    if unattended {
        said["unattended"] = json!(true);
    }
    serde_json::from_value(said).expect("a start reads, whatever it says of who attends it")
}

/// Tern's hello as an end of this build says it, but for the word
/// that its node keeps a start as one nobody attends: what an end
/// built just before that word says.
fn older_hello() -> Hello {
    let mut said = serde_json::to_value(realm("tern").hello()).expect("a hello is JSON");
    let words = said.as_object_mut().expect("a hello is a map");
    words.remove("unattended");
    serde_json::from_value(said).expect("an older end's hello reads")
}

// An end from before the word is asked no start that says it, and
// no reopening that does: its asker is told what the end would do
// with it, what mends that and whose it is, where such a start is
// kept as said meanwhile, this machine by its name, and who is told.
#[tokio::test]
async fn a_start_nobody_attends_is_asked_of_no_end_that_never_said_it_keeps_the_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far_writing, asks) = skiff_asking_tern(dir.path(), older_hello()).await;
    assert_eq!(
        asks.ask("tern", a_start(true)).await,
        Ok(Err(TOO_OLD.to_owned())),
        "a start that says so is refused in words that end on who is told of it"
    );
    assert_eq!(
        asks.reopen("tern", a_start(true)).await,
        Ok(Err(TOO_OLD.to_owned())),
        "and a reopening that says so"
    );
    // A start that says nothing is the next it hears: neither went.
    let asking = tokio::spawn({
        let asks = asks.clone();
        async move { asks.ask("tern", a_start(false)).await }
    });
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Start { .. })).await;
    let starts = heard
        .iter()
        .filter(|frame| matches!(frame, Frame::Start { .. }));
    assert_eq!(starts.count(), 1, "only the last crossed: {heard:?}");
    let crossed = serde_json::to_value(heard.last()).expect("a frame is said");
    assert_eq!(
        crossed["Start"]["start"].get("unattended"),
        None,
        "and it says nothing of who attends it: {crossed}"
    );
    asking.abort();
    drop(far_writing.shutdown().await);
}

// A start its node counted as a cell's is told, of an end too old
// for an ask, that no ask of a cell's mends that and whom the cell
// tells. The refusal of a start nobody attends ends on who is told
// already, so a cell that asks one hears that once, in these words.
#[tokio::test]
async fn a_cells_start_nobody_attends_is_told_who_is_told_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_lines, _far_writing, asks) = skiff_asking_tern(dir.path(), older_hello()).await;
    let mut said = serde_json::to_value(makers::bare_start()).expect("a start is JSON");
    said["command"] = json!(["pi"]);
    said["unattended"] = json!(true);
    said["asked"] = json!({"at": 1, "words": "0".repeat(64), "by": {"cell": "K3STR1"}});
    let counted: Start = serde_json::from_value(said).expect("a start its node counted reads");
    assert_eq!(
        asks.ask("tern", counted).await,
        Ok(Err(TOO_OLD.to_owned())),
        "a cell's start that says so wasn't refused, or was told whom to tell a second time"
    );
}

// An end of this build says its node keeps the word, so the start
// crosses to it, and the frame that carries it says the word.
#[tokio::test]
async fn a_start_nobody_attends_crosses_to_an_end_that_says_it_keeps_the_word_saying_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let hello = realm("tern").hello();
    let (mut lines, mut far_writing, asks) = skiff_asking_tern(dir.path(), hello).await;
    let asking = tokio::spawn({
        let asks = asks.clone();
        async move { asks.ask("tern", a_start(true)).await }
    });
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Start { .. })).await;
    let crossed = serde_json::to_value(heard.last()).expect("a frame is said");
    assert_eq!(
        crossed["Start"]["start"]["unattended"],
        json!(true),
        "the frame says nobody attends it: {crossed}"
    );
    asking.abort();
    drop(far_writing.shutdown().await);
}

// What was so before the word, and stays: an end that never said it
// keeps the word is asked every start that doesn't say it.
#[tokio::test]
async fn a_start_that_says_nothing_of_who_attends_it_is_asked_of_an_older_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, mut far_writing, asks) = skiff_asking_tern(dir.path(), older_hello()).await;
    let asking = tokio::spawn({
        let asks = asks.clone();
        async move { asks.ask("tern", a_start(false)).await }
    });
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Start { .. })).await;
    assert!(
        matches!(heard.last(), Some(Frame::Start { .. })),
        "the start crossed: {heard:?}"
    );
    asking.abort();
    drop(far_writing.shutdown().await);
}

// And an end's hello says the word only as a build that keeps it
// does: one that leaves it out reads as an end that keeps none.
#[test]
fn a_hello_that_leaves_the_word_out_reads_as_an_end_that_keeps_no_start_so() {
    let said = serde_json::to_value(realm("tern").hello()).expect("a hello is JSON");
    assert_eq!(
        said["unattended"],
        json!(true),
        "an end of this build says its node keeps the word: {said}"
    );
    let older = serde_json::to_value(older_hello()).expect("a hello is JSON");
    assert_eq!(
        older["unattended"],
        json!(false),
        "and one that left it out is read as keeping none: {older}"
    );
}
