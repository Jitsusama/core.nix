//! A start that says nobody attends its session, asked over a link:
//! it crosses only to an end whose hello says its node keeps that
//! word, and the asker of any other is told what would mend it.
//!
//! The lead's ruling of 11 December 2026: a session started to work
//! with nobody watching must put nothing to the person. An end from
//! before the word reads such a start without it and starts a
//! session that asks as an attended one does, so the word would be
//! lost on exactly the road it was said for.

use super::*;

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
