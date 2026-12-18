//! What a machine's node says of a held session's return after a boot,
//! and of the holds it stood in before, said by its end of a link.
//!
//! Joel, 10 December 2026, of the windows his machine's restart had
//! ended: «i could not load the buffers with them at all, i got an
//! error». A session's row says both words on its own machine since,
//! and an end of a link kept them where it heard them, but no end said
//! them: a row of another machine's session read as if it had stood in
//! no hold before. An end reads no row, so it asks its node, by the
//! session's id, apart from the link's loop, as it asks who started
//! what. These tests hear it where an end runs apart from its node, as
//! one another machine dialled does.

use super::*;
use crate::wire::Returned;

/// The name the holds before are kept under in a presence's body, as
/// it is ruled, spelt here so these tests name nothing that came
/// with what they hold.
const BEFORE_AS: &str = "heldBeforeAs";

/// The name a return is kept under, spelt here likewise.
const RETURNING_AS: &str = "returningAs";

/// How a stand-in node answers an ask of its sessions' returns, as
/// the test lets it.
#[derive(Debug, Clone)]
enum Answers {
    /// With this of `0e50`, or with nothing of it.
    Saying(Option<Returned>),
    /// With an error of its own.
    Failing,
    /// As a node older than the ask does.
    Older,
}

/// What kestrel's node says of `0e50`: that it stood in `before`,
/// newest first, and was begun again after a boot that ended it in
/// hold01. The return is laid by its words, as a node's answer
/// comes, so a word the record gains costs this nothing.
fn back(before: &[&str]) -> Answers {
    let asked = json!({"state": "asked", "was": "hold01"});
    Answers::Saying(Some(Returned {
        held_before: before.iter().map(|id| (*id).to_owned()).collect(),
        returning: Some(serde_json::from_value(asked).expect("a return")),
        ..Returned::default()
    }))
}

/// A node on `node` answering each ask of its sessions' returns as
/// `answers` says when it comes, and telling `asked` the sessions each
/// such ask names. It names no starter, and refuses all else, as the
/// end asks its node other things too.
fn returns_node(
    node: &std::path::Path,
    answers: watch::Receiver<Answers>,
    asked: mpsc::UnboundedSender<Vec<String>>,
) {
    let listener = tokio::net::UnixListener::bind(node).expect("the node listens");
    tokio::spawn(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let answers = answers.clone();
            let asked = asked.clone();
            tokio::spawn(async move {
                let (reading, mut writing) = stream.into_split();
                let Ok(Some(line)) = BufReader::new(reading).lines().next_line().await else {
                    return;
                };
                let reply: Reply = match serde_json::from_str::<crate::wire::Request>(&line) {
                    Ok(crate::wire::Request::Returns(sessions)) => {
                        let answer = answers.borrow().clone();
                        let _ = asked.send(sessions.clone());
                        match answer {
                            Answers::Saying(said) => Ok(Response::Returns(
                                (sessions.into_iter())
                                    .filter(|session| session == "0e50")
                                    .filter_map(|session| Some((session, said.clone()?)))
                                    .collect(),
                            )),
                            Answers::Failing => Err("the rows can't be read".to_owned()),
                            Answers::Older => Err(format!(
                                "not a request: unknown variant `Returns`, expected one \
                                 of `Health`, `Place`: {line}"
                            )),
                        }
                    }
                    Ok(crate::wire::Request::StartedBy(_)) => {
                        Ok(Response::StartedBy(BTreeMap::new()))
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

/// What `store` keeps under `word` in the presence of `0e50`, or
/// null where it keeps no such presence or word.
fn kept(store: &Memory, word: &str) -> Value {
    (store.presences().into_iter())
        .find(|presence| presence.session == "0e50")
        .map_or(Value::Null, |presence| presence.body[word].clone())
}

// The session is asked about by its own id, as the node's rows go,
// and both words cross beside its presence: the holds it stood in
// before as its node says them, and its return without a sentence.
#[tokio::test(start_paused = true)]
async fn what_a_node_says_of_a_held_sessions_return_crosses_beside_its_presence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node.sock");
    let (_answers, answering) = watch::channel(back(&["hold02", "hold01"]));
    let (asked, mut asks) = mpsc::unbounded_channel();
    returns_node(&node, answering, asked);
    let (skiff, _ends) = holding_kestrel(dir.path(), node);

    until(&skiff, |store| {
        kept(store, BEFORE_AS) == json!(["hold02", "hold01"])
    })
    .await;
    let returning = kept(&skiff, RETURNING_AS);
    assert_eq!(
        (&returning["state"], &returning["was"]),
        (&json!("asked"), &json!("hold01")),
        "its return is kept as its node said it: {returning}"
    );
    assert_eq!(
        asks.recv().await,
        Some(vec!["0e50".to_owned()]),
        "the node is asked of the session by its own id, not its hold's"
    );
}

// Either word moves while its session lives, so a session is asked
// about again: a hold more its node says later crosses by the next
// minute's keep though nothing of the presence changed, and so does
// a word its node takes back. Nothing else wakes the end here, so
// each waits a keep out.
#[tokio::test(start_paused = true)]
async fn a_word_a_node_moves_or_takes_back_is_said_again_by_the_next_keep() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node.sock");
    let (answers, answering) = watch::channel(back(&["hold01"]));
    let (asked, _asks) = mpsc::unbounded_channel();
    returns_node(&node, answering, asked);
    let (skiff, _ends) = holding_kestrel(dir.path(), node);
    until(&skiff, |store| kept(store, BEFORE_AS) == json!(["hold01"])).await;

    let moved = back(&["hold02", "hold01"]);
    answers.send(moved).expect("the node says more");
    tokio::time::advance(KEEP_EVERY).await;
    until(&skiff, |store| {
        kept(store, BEFORE_AS) == json!(["hold02", "hold01"])
    })
    .await;

    let neither = Answers::Saying(None);
    answers.send(neither).expect("the node says neither word");
    tokio::time::advance(KEEP_EVERY).await;
    until(&skiff, |store| {
        kept(store, BEFORE_AS).is_null() && kept(store, RETURNING_AS).is_null()
    })
    .await;
}

// A node that can't say has taken no word back: what it last said of
// a session stands at the other end through asks it fails.
#[tokio::test(start_paused = true)]
async fn what_a_node_last_said_of_a_return_stands_while_it_cannot_say() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node.sock");
    let (answers, answering) = watch::channel(back(&["hold01"]));
    let (asked, mut asks) = mpsc::unbounded_channel();
    returns_node(&node, answering, asked);
    let (skiff, _ends) = holding_kestrel(dir.path(), node);
    until(&skiff, |store| kept(store, BEFORE_AS) == json!(["hold01"])).await;

    // Each ask from here on fails, and the second of them goes only
    // once the end has taken the first one's answer.
    while asks.try_recv().is_ok() {}
    answers.send(Answers::Failing).expect("the node fails");
    for _ in 0..2 {
        tokio::time::timeout(2 * KEEP_EVERY + PATIENCE, asks.recv())
            .await
            .expect("the node is asked again within two keeps")
            .expect("the node hears its asks");
    }
    assert_eq!(
        kept(&skiff, BEFORE_AS),
        json!(["hold01"]),
        "the holds its node last said stand"
    );
    assert_eq!(
        kept(&skiff, RETURNING_AS)["was"],
        "hold01",
        "and so does its return"
    );
}

// An end may run against a node older than the ask, as an agents' machine's
// does between a take of the one and of the other. That node answers as it
// answers any request it can't read, and the presence crosses all the
// same, with neither word beside it: read once the refusal is taken
// and a keep has asked and been refused again.
#[tokio::test(start_paused = true)]
async fn a_node_older_than_the_ask_of_returns_holds_back_no_presence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node.sock");
    let (_answers, answering) = watch::channel(Answers::Older);
    let (asked, _asks) = mpsc::unbounded_channel();
    returns_node(&node, answering, asked);
    let (skiff, _ends) = holding_kestrel(dir.path(), node);

    until(&skiff, |store| !store.presences().is_empty()).await;
    tokio::time::sleep(KEEP_EVERY + PATIENCE).await;
    assert!(
        !skiff.presences().is_empty(),
        "its presence stands through what its node refused"
    );
    assert!(
        kept(&skiff, BEFORE_AS).is_null() && kept(&skiff, RETURNING_AS).is_null(),
        "with neither word its node couldn't say"
    );
}
