//! A start that says its session is a rehearsal, asked over a link:
//! it crosses only to an end whose hello says its node keeps that
//! word, and the asker of any other is told what would mend it and
//! who is told of it.
//!
//! An end from before the word reads such a start without it and
//! starts a session whose asks reach the person, so the word would
//! be lost on exactly the road it was said for. A start that says
//! both that nobody attends it and that it is a rehearsal is judged
//! by the older word first.

use super::*;

mod heard;
mod said;

/// The word a start says of a rehearsal and an end's hello says of
/// keeping one, spelt here so these tests name nothing that came
/// with what they hold.
const WORD: &str = "rehearsal";

/// The name a session's row keeps the word under in a presence's
/// body, as a link writes it, spelt here likewise.
const WRITTEN_AS: &str = "rehearsalAs";

/// What the asker of a rehearsal is told by skiff's link of tern, an
/// end whose hello says nothing of keeping the word.
const NO_REHEARSAL: &str = "tern's mycelium is too old to keep a start as a rehearsal: its node \
    would read the start without the word and start a session whose asks reach the person, so \
    it was asked nothing. What mends it is a build of mycelium there that keeps the word, this \
    one or a later, which is for whoever keeps that machine to bring about; until then a \
    rehearsal is started where it names skiff, or another machine whose mycelium is such a \
    build: a session that meets this tells its orchestrator, as a finding";

/// How long an ask of tern is waited on. An end that refuses a start
/// answers before anything crosses, so only a start that crossed
/// where it should not have waits this out.
const ASKED_WITHIN: Duration = Duration::from_secs(2);

/// A start of pi that says its session is a rehearsal, and `more`
/// beside: written and read as the link's line is.
fn a_rehearsal(more: &Value) -> Start {
    let mut said = serde_json::to_value(makers::bare_start()).expect("a start is JSON");
    said["command"] = json!(["pi"]);
    said[WORD] = json!(true);
    for (word, value) in more.as_object().into_iter().flatten() {
        said[word] = value.clone();
    }
    serde_json::from_value(said).expect("a start reads, whatever it says of its session")
}

/// The hello of `machine` as an end of this build says it, with each
/// of `words` as `kept` says: said true, or left out as an end built
/// before that word leaves it.
fn hello_saying(machine: &str, words: &[&str], kept: bool) -> Hello {
    let mut said = serde_json::to_value(realm(machine).hello()).expect("a hello is JSON");
    let all = said.as_object_mut().expect("a hello is a map");
    for word in words {
        if kept {
            all.insert((*word).to_owned(), json!(true));
        } else {
            all.remove(*word);
        }
    }
    serde_json::from_value(said).expect("a hello reads with a word more or fewer")
}

// An end from before the word is asked no start that says it, and no
// reopening that does: its asker is told what the end would do with
// it, what mends that and whose it is, where a rehearsal is started
// meanwhile, this machine by its name, and who is told, once. A
// start that says nobody attends it too is refused by that word
// where the end keeps neither.
#[tokio::test]
async fn a_rehearsal_is_asked_of_no_end_that_never_said_it_keeps_the_word() {
    let counted = json!({"asked": {"at": 1, "words": "0".repeat(64), "by": {"cell": "K3STR1"}}});
    let nobody = json!({"unattended": true});
    let cases = [
        (&[WORD][..], json!({}), NO_REHEARSAL),
        (&[WORD], counted, NO_REHEARSAL),
        (&[WORD], nobody.clone(), NO_REHEARSAL),
        (&["unattended", WORD], nobody, TOO_OLD),
    ];
    for (lacks, more, refusal) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let hello = hello_saying("tern", lacks, false);
        let (mut lines, mut far_writing, asks) = skiff_asking_tern(dir.path(), hello).await;
        let asked = tokio::time::timeout(ASKED_WITHIN, asks.ask("tern", a_rehearsal(&more)));
        assert_eq!(
            asked.await.ok(),
            Some(Ok(Err(refusal.to_owned()))),
            "a rehearsal saying {more} is refused by an end whose hello lacks {lacks:?}"
        );
        let reopened = tokio::time::timeout(ASKED_WITHIN, asks.reopen("tern", a_rehearsal(&more)));
        assert_eq!(
            reopened.await.ok(),
            Some(Ok(Err(refusal.to_owned()))),
            "and so is a reopening saying {more}, its hello lacking {lacks:?}"
        );
        // A start that says neither word is the next it hears.
        let plain = tokio::spawn({
            let asks = asks.clone();
            async move { asks.ask("tern", a_start(false)).await }
        });
        let starts = |frame: &Frame| matches!(frame, Frame::Start { .. });
        let heard = heard_until(&mut lines, starts).await;
        let crossed: Vec<Value> = (heard.iter().filter(|frame| starts(frame)))
            .map(|start| serde_json::to_value(start).expect("a frame is said"))
            .collect();
        assert_eq!(crossed.len(), 1, "only the last crossed: {heard:?}");
        assert_eq!(
            crossed[0]["Start"]["start"].get(WORD),
            None,
            "and it says nothing of a rehearsal: {heard:?}"
        );
        plain.abort();
        drop(far_writing.shutdown().await);
    }
}

// An end that says its node keeps the word is asked the start, and
// the frame that carries it says the word.
#[tokio::test]
async fn a_rehearsal_crosses_to_an_end_that_says_it_keeps_the_word_saying_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let hello = hello_saying("tern", &[WORD], true);
    let (mut lines, mut far_writing, asks) = skiff_asking_tern(dir.path(), hello).await;
    let asking = tokio::spawn({
        let asks = asks.clone();
        async move { asks.ask("tern", a_rehearsal(&json!({}))).await }
    });
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Start { .. })).await;
    let crossed = serde_json::to_value(heard.last()).expect("a frame is said");
    assert_eq!(
        crossed["Start"]["start"][WORD],
        json!(true),
        "the frame says its session is a rehearsal: {crossed}"
    );
    asking.abort();
    drop(far_writing.shutdown().await);
}

// An end's hello says the word only as a build that keeps it does:
// one that leaves it out reads as an end that keeps none.
#[test]
fn a_hello_that_leaves_the_word_out_reads_as_an_end_that_keeps_no_rehearsal() {
    let said = serde_json::to_value(realm("tern").hello()).expect("a hello is JSON");
    assert_eq!(
        said[WORD],
        json!(true),
        "an end of this build says its node keeps the word: {said}"
    );
    let older = hello_saying("tern", &[WORD], false);
    let older = serde_json::to_value(older).expect("a hello is JSON");
    assert_eq!(
        older[WORD],
        json!(false),
        "and one that left it out is read as keeping none: {older}"
    );
}

// A session may say anything of itself, and whether it is a
// rehearsal is its node's alone to say: what its presence says under
// the row's name is taken off as it goes.
#[test]
fn what_a_presence_says_of_being_a_rehearsal_goes_over_no_link() {
    assert_eq!(
        unclaimed(&json!({"session": "0e50", WRITTEN_AS: true})),
        json!({"session": "0e50"}),
        "the word a session said of itself went with its presence"
    );
}
