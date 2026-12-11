//! What an end of a link does with a word its node says of a held
//! session's return in a shape the end can't read, as a node newer
//! than the end may say one.
//!
//! KP0L6A's ruling on the change that read such an answer word by
//! word, 11 December 2026: a word the end couldn't read was told on
//! as none said with nothing logged, so a hand reading a row with no
//! return could not know whether the node said none or the end read
//! none. The end says it once while its link stands, by the word's
//! key and never by its value, and tells the other end what it could
//! read beside it. These tests answer as no build's node does, so the
//! node here writes its answer by hand.

use super::*;

/// The name the holds before are kept under in a presence's body,
/// spelt here so these tests name nothing that came with what they
/// hold.
const BEFORE_AS: &str = "heldBeforeAs";

/// The name a return is kept under, spelt here likewise.
const RETURNING_AS: &str = "returningAs";

/// A state of a return no build here reads, and one no line an end
/// says may repeat.
const LATER_STATE: &str = "zz-said-by-a-later-node";

/// A node on `node` answering each ask of its sessions' returns with
/// `says` of `0e50`, written as it stands and read by nothing here,
/// and telling `asked` the sessions each such ask names. It names no
/// starter, and refuses all else.
fn writing_node(node: &std::path::Path, says: Value, asked: mpsc::UnboundedSender<Vec<String>>) {
    let listener = tokio::net::UnixListener::bind(node).expect("the node listens");
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let says = says.clone();
            let asked = asked.clone();
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                    return;
                };
                let reply = match serde_json::from_str::<crate::wire::Request>(&line) {
                    Ok(crate::wire::Request::Returns(sessions)) => {
                        let _ = asked.send(sessions);
                        json!({"Ok": {"Returns": {"0e50": says}}})
                    }
                    Ok(crate::wire::Request::StartedBy(_)) => json!({"Ok": {"StartedBy": {}}}),
                    _ => json!({"Err": format!("not a request this node answers: {line}")}),
                };
                let mut said = serde_json::to_vec(&reply).expect("a reply");
                said.push(b'\n');
                let _ = writing.write_all(&said).await;
            });
        }
    });
}

/// What `store` keeps under `word` in the presence of `0e50`, or
/// null where it keeps no such presence or word.
fn kept(store: &Memory, word: &str) -> Value {
    (store.presences().into_iter())
        .find(|presence| presence.session == "0e50")
        .map_or(Value::Null, |presence| presence.body[word].clone())
}

/// Waits until the node has been asked twice more than `asks` holds
/// now: the second of them goes only once the end has taken the first
/// one's answer, so by then it has taken one more answer than before.
async fn through_an_answer_more(asks: &mut mpsc::UnboundedReceiver<Vec<String>>) {
    while asks.try_recv().is_ok() {}
    for _ in 0..2 {
        tokio::time::timeout(2 * KEEP_EVERY + PATIENCE, asks.recv())
            .await
            .expect("the node is asked again within two keeps")
            .expect("the node hears its asks");
    }
}

// A return in a state this build doesn't know, beside holds it can
// read: the holds cross, the return crosses as none said, and the end
// says which word it couldn't read, of which session, once, however
// many answers say it so. The line holds nothing of what the word
// said.
#[tokio::test(start_paused = true)]
async fn a_word_of_a_return_an_end_cant_read_is_said_once_a_link_by_its_key() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node.sock");
    let (asked, mut asks) = mpsc::unbounded_channel();
    let says = json!({
        "held_before": ["hold02", "hold01"],
        "returning": {"state": LATER_STATE, "was": "hold01"},
    });
    writing_node(&node, says, asked);
    let before = crate::lines::said().len();
    let (skiff, _ends) = holding_kestrel(dir.path(), node);

    until(&skiff, |store| {
        kept(store, BEFORE_AS) == json!(["hold02", "hold01"])
    })
    .await;
    assert!(
        kept(&skiff, RETURNING_AS).is_null(),
        "the return it couldn't read is told as none said, beside the holds it could"
    );
    through_an_answer_more(&mut asks).await;

    let unread = said_past(before, "`returning`");
    assert_eq!(
        unread.len(),
        1,
        "the word is said once while the link stands, through a second answer: {unread:?}"
    );
    assert!(
        unread[0].starts_with("kestrel's node says `returning` of its held session 0e50")
            && unread[0].contains("skiff"),
        "by its key, with the session and the end that is told less: {unread:?}"
    );
    assert!(
        said_past(before, LATER_STATE).is_empty(),
        "and no line repeats what the word said"
    );
}

/// Holds that an end whose node answers `says` for all it says of
/// `0e50` tells the other end the session's presence with neither
/// word, and says once, through a second answer, that it couldn't
/// read every word of it.
async fn said_once_as_every_word(says: Value) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node.sock");
    let (asked, mut asks) = mpsc::unbounded_channel();
    writing_node(&node, says, asked);
    let before = crate::lines::said().len();
    let (skiff, _ends) = holding_kestrel(dir.path(), node);

    until(&skiff, |store| !store.presences().is_empty()).await;
    through_an_answer_more(&mut asks).await;
    assert!(
        kept(&skiff, BEFORE_AS).is_null() && kept(&skiff, RETURNING_AS).is_null(),
        "its presence stands with neither word"
    );
    let unread = said_past(before, "of its held session 0e50");
    assert_eq!(
        unread.len(),
        1,
        "it is said once, as a word unread and not as a node that failed: {unread:?}"
    );
    assert!(
        unread[0].starts_with("kestrel's node says every word of its held session 0e50"),
        "as every word of it: {unread:?}"
    );
}

// All a node says of a session in no shape of words at all: it costs
// that session its words and is said the same way, and the session's
// presence crosses all the same.
#[tokio::test(start_paused = true)]
async fn all_a_node_says_of_a_session_that_is_no_words_is_said_once_and_holds_back_nothing() {
    said_once_as_every_word(json!([LATER_STATE])).await;
}

// All a node says of a session said as null is no map of words
// either: no build's node says a session so, one with nothing to say
// of a session leaves it out. It is said as any other such, and never
// read in silence as a session left out, which would take back what
// was last told of it with nothing to say why.
#[tokio::test(start_paused = true)]
async fn all_a_node_says_of_a_session_as_null_is_said_once_as_no_words_are() {
    said_once_as_every_word(Value::Null).await;
}
