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

// Our council on the change that cut this link to three kinds
// (000050, F1, F10, F17, F22): the writer answered that a frame it
// held back was written, so a line this end would send that machine
// was noted in the store as sent it, which silenced the node's word
// that the line reached nobody; and no test brought a line to the
// writer at all (F6, F9, F18, F25).
#[tokio::test(start_paused = true)]
async fn a_line_is_not_noted_as_sent_to_the_machine_that_keeps_copies() {
    let skiff = Memory::default();
    let id = recent(0, "WALGIT", 1);
    let line = json!({"id": id, "from": "WALGIT", "to": ["#harbour"], "text": "said"});
    skiff.send_here(&id, line);
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), held, None);
    says(&mut far_writing, &[Frame::Hello(realm("kestrel").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    let said_machine = |frame: &Frame| matches!(frame, Frame::Machine(_));
    let mut heard = heard_until(&mut lines, said_machine).await;
    // A keep offers the other end what it lacks and then says this
    // machine again, so by the second such frame the offer has run.
    tokio::time::advance(KEEP_EVERY).await;
    heard.extend(heard_until(&mut lines, said_machine).await);
    far_writing.shutdown().await.expect("the far end closes");
    heard.extend(heard_until(&mut lines, |_| false).await);
    let _ = skiff_end.await;
    let others: Vec<&str> = (heard.iter().map(tally::kind))
        .filter(|kind| !["Hello", "Machine", "Share"].contains(kind))
        .collect();
    assert!(
        others.is_empty(),
        "a keep's offer says that machine no frame of another kind: {others:?}"
    );
    assert!(
        sent_on(&skiff, &id).is_empty(),
        "and the line is noted as sent to no machine: {:?}",
        skiff.far_has(&id)
    );
}

// The same council (F4, F11, F15, F23): the let-go stood behind
// what made a patch whole, so a patch of a session that machine
// never said ended the link, and one it had said was counted as a
// presence, its body kept.
#[tokio::test]
async fn a_patch_the_machine_that_keeps_copies_says_is_let_go_as_a_patch_and_ends_no_link() {
    let skiff = Memory::default();
    let before = crate::lines::said().len();
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), held, None);
    let patch = |session: &str| Frame::Patch {
        session: session.to_owned(),
        set: serde_json::Map::new(),
        unset: Vec::new(),
        leases: None,
        held: None,
        started_by: None,
    };
    let hello = Frame::Hello(realm("kestrel").hello());
    let all = [hello, patch("MARSHY"), present("PONDIT"), patch("PONDIT")];
    says(&mut far_writing, &all).await;
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    drop(far_reading);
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
        let_go[0].contains("said a frame of the kind Patch, which is let go"),
        "a patch of a session never said is let go as any other frame: {let_go:?}"
    );
    assert!(
        let_go[1].ends_with("1 of the kind Patch, 1 of the kind Presence"),
        "and one of a session it said is counted as the patch it is: {let_go:?}"
    );
}

// The same council (F2, F16, F21) and the security seat's row of
// that day: an ask this machine's node put to that link by name was
// held back at the writer and its asker told it was written, so it
// waited for an answer that could not come.
#[tokio::test]
async fn an_ask_of_the_machine_that_keeps_copies_is_answered_here_that_it_is_asked_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let there: starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let starting = Starting {
        asking: Some(Asking::Kept(asks.clone(), there)),
        ..steering(dir.path())
    };
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let skiff_end = tokio::spawn(async move {
        let made = held(connection(reading, writing));
        run(
            Memory::default(),
            &realm("skiff"),
            made,
            None,
            Some(starting),
        )
        .await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    says(&mut far_writing, &[Frame::Hello(realm("kestrel").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    let answered = within_patience(asks.update("kestrel")).await;
    let refused = answered.expect("skiff answers the ask itself, at once");
    let refused = refused.err().unwrap_or_default();
    assert!(
        refused.starts_with("kestrel is the machine that keeps copies")
            && refused.contains("is asked nothing"),
        "the asker is told in words that nothing is asked of it: {refused}"
    );
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
}

// Our council on the change that answered such an ask at this end
// (000052, F2, F9, F13, F19, F20): the check for an old hello ran
// ahead of the new refusal, so which refusal an asker heard was
// that machine's to choose by what its hello said it carries, and
// the refusal's last words were none this machine's node reads as
// written at its own end, so a quest's ask counted that machine as
// asked and refused.
#[tokio::test]
async fn an_ask_is_refused_as_of_the_machine_that_keeps_copies_whatever_its_hello_carries() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asks = starts::Asks::default();
    let there: starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let starting = Starting {
        asking: Some(Asking::Kept(asks.clone(), there)),
        ..steering(dir.path())
    };
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let skiff_end = tokio::spawn(async move {
        let made = held(connection(reading, writing));
        run(
            Memory::default(),
            &realm("skiff"),
            made,
            None,
            Some(starting),
        )
        .await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    let mut hello = realm("kestrel").hello();
    hello.updates = false;
    says(&mut far_writing, &[Frame::Hello(hello)]).await;
    let mut lines = BufReader::new(far_reading).lines();
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    let answered = within_patience(asks.update("kestrel")).await;
    let refused = answered.expect("skiff answers the ask itself, at once");
    let refused = refused.err().unwrap_or_default();
    assert!(
        refused.starts_with("kestrel is the machine that keeps copies")
            && refused.ends_with(NO_QUEST_ASKED[0]),
        "the asker is told that machine is asked nothing, in the last words the node \
         reads as its own link's, though its hello says it takes no such ask: {refused}"
    );
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
}

// The keeper of the link's row on that change, and our council
// (000052, F3, F10, F14, F21): no presence is read for that machine
// once its link is open, so the machines this end said it links
// itself stood as read at the opening for the link's life, said
// again each minute.
#[tokio::test]
async fn the_machine_that_keeps_copies_is_said_no_machine_this_one_links() {
    let skiff = Memory::default();
    skiff.mark_worker("wren", true);
    skiff
        .mark_admitted("wren", now() - 1_000)
        .expect("wren's link let in");
    skiff
        .put_presence("wren01", "wren", &wrens_seat())
        .expect("wren's session kept");
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff, held, None);
    says(&mut far_writing, &[Frame::Hello(realm("kestrel").hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    far_writing.shutdown().await.expect("the far end closes");
    let _ = skiff_end.await;
    assert_eq!(
        heard.last().and_then(links_said),
        Some(Vec::new()),
        "skiff links wren itself and says so to no machine that keeps copies"
    );
}
