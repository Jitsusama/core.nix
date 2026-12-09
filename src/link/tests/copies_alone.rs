//! A link with the machine that keeps copies of the quests this
//! machine shares: nothing crosses it, either way, but a hello, what
//! an end says of its machine and what it says of a quest.
//!
//! The security seat's row on the change that made that machine
//! (9 December 2026): it is reached to hold what an open view of a
//! quest reads, and was still told each message and each presence
//! this machine holds as any worker is, while what it said of
//! sessions was weighed as a worker's and its own were kept.

use super::*;

/// `made`, as a dial held to a file of keys makes a connection: its
/// far end is the machine that keeps copies.
fn held(made: Connection) -> Connection {
    Connection {
        worker: true,
        keeps_copies: Some(dial::Held {
            keys: PathBuf::from("/keys/known"),
        }),
        ..made
    }
}

/// A message `from` said under `id`.
fn word(id: &str, from: &str) -> Value {
    json!({"id": id, "from": from, "to": ["@WCJQSG"], "text": "said"})
}

#[tokio::test]
async fn the_machine_that_keeps_copies_is_said_a_hello_and_this_machine_and_no_more() {
    let skiff = Memory::default();
    skiff.start_here("WALGIT", json!({"session": "WALGIT"}), true);
    let id = recent(0, "WALGIT", 1);
    skiff.send_here(&id, word(&id, "WALGIT"));
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff, held, None);
    says(&mut far_writing, &[Frame::Hello(realm("kestrel").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    // What an end says of its machine as a link opens comes after
    // its `Have`, so all that was said ahead of it is read here.
    let mut heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    far_writing.shutdown().await.expect("the far end closes");
    heard.extend(heard_until(&mut lines, |_| false).await);
    let _ = skiff_end.await;
    let kinds: Vec<&str> = heard.iter().map(tally::kind).collect();
    assert!(
        kinds.contains(&"Machine"),
        "the link came up and skiff said its machine: {kinds:?}"
    );
    let others: Vec<&str> = (kinds.into_iter())
        .filter(|kind| !["Hello", "Machine", "Share"].contains(kind))
        .collect();
    assert!(
        others.is_empty(),
        "no frame of another kind is said that machine, a message and a session held \
         here among them: {others:?}"
    );
}

#[tokio::test]
async fn nothing_the_machine_that_keeps_copies_says_is_taken_but_of_its_machine_and_a_quest() {
    let skiff = Memory::default();
    let before = crate::lines::said().len();
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), held, None);
    let id = recent(0, "PONDIT", 1);
    let said = Frame::Message {
        id: id.clone(),
        body: word(&id, "PONDIT"),
        path: Vec::new(),
    };
    let hello = Frame::Hello(realm("kestrel").hello());
    let all = [hello, present("PONDIT"), said, present("MARSHY")];
    says(&mut far_writing, &all).await;
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    drop(far_reading);
    assert_eq!(
        skiff.messages_put(),
        0,
        "no message it says is laid in the store"
    );
    assert!(
        !holds(&skiff, "PONDIT") && !holds(&skiff, "MARSHY"),
        "and no session it says is kept"
    );
    let lines = crate::lines::said();
    let let_go: Vec<&String> = (lines[before..].iter())
        .filter(|line| line.contains("of the kind"))
        .collect();
    assert_eq!(
        let_go.len(),
        2,
        "one line for the first and one as it ends: {let_go:?}"
    );
    assert!(
        let_go[0].starts_with("kestrel, the machine that keeps copies")
            && let_go[0].contains("said a frame of the kind Presence, which is let go"),
        "the first is said with its kind: {let_go:?}"
    );
    assert!(
        let_go[1].starts_with("kestrel's link")
            && let_go[1].ends_with("1 of the kind Message, 1 of the kind Presence"),
        "and the rest are counted by kind as the link ends: {let_go:?}"
    );
}
