//! The name a node is told the machine that keeps copies of the
//! quests this machine shares says in its hello, kept in the store:
//! a link by any way but that machine's own dial whose far end says
//! that name is refused, with nothing kept or moved under it.
//!
//! Our council on the change that took that machine's earlier record
//! away (000059, four reviewers) and the security seat's row on it
//! (9 December 2026): with no record of the name kept, nothing told
//! a way that pins the first name said over it, or a plain dial,
//! that the name was that machine's, so such a far end was let in
//! under it, took its claim and wrote a record of it as ready.

use super::*;

/// Keeps in `store` that this node is told `name` is the machine
/// that keeps copies, as a node does as it starts.
fn told(store: &Memory, name: &str) {
    // The verb comes with the change these tests were written ahead
    // of; until it does, no name is kept.
    let _ = (store, name);
}

/// Has `store` fail each read of the name it was told.
fn unread(store: &Memory) {
    // The fake's switch comes with the verb.
    let _ = store;
}

/// The name a link goes by where the node's own process holds
/// `here` from its start word, or holds none and reads `store`.
fn told_to(here: Option<&Option<String>>, store: &Memory) -> io::Result<Option<String>> {
    // The rule comes with the change these tests were written ahead
    // of; until it does, no link goes by a name.
    let _ = (here, store);
    Ok(None)
}

/// `made`, as a way that pins the first name said over it makes a
/// connection, kept under that way from then on.
fn pinning(mut made: Connection) -> Connection {
    made.named = Some(Arc::new(OnceLock::new()));
    made.way = Some("place-7".to_owned());
    made
}

/// `made`, as the dial held to a file of keys makes one: its far end
/// is the machine that keeps copies, which skiff is told is kestrel.
fn held(mut made: Connection) -> Connection {
    made.worker = true;
    made.keeps_copies = Some(dial::Held {
        keys: PathBuf::from("/keys/known"),
        name: "kestrel".to_owned(),
    });
    made
}

/// What a far end that says hello as `said` hears of skiff over a
/// connection `shaped` so, up to skiff's machine, and how skiff's
/// end of the link ended.
async fn linked_as(
    skiff: &Memory,
    shaped: fn(Connection) -> Connection,
    said: &str,
) -> (Vec<Frame>, io::Result<Ending>) {
    let (skiff_end, far_reading, mut far_writing) = skiff_over(skiff.clone(), shaped, None);
    says(&mut far_writing, &[Frame::Hello(realm(said).hello())]).await;
    let mut lines = BufReader::new(far_reading).lines();
    // A link let in says this machine; one refused ends, which this
    // reads as the pipe's end.
    let heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    far_writing.shutdown().await.expect("the far end closes");
    (heard, skiff_end.await.expect("skiff's end ran"))
}

/// Skiff's store, told that kestrel keeps copies, holding what
/// kestrel's own link left under its name.
fn skiff_told_of_kestrel() -> Memory {
    let skiff = Memory::default();
    told(&skiff, "kestrel");
    skiff.mark_admitted("kestrel", 7).expect("marked");
    skiff
        .refuse_link("kestrel", "as its own link left it")
        .expect("kept");
    skiff
}

#[tokio::test]
async fn a_far_end_of_any_other_way_that_says_the_told_name_is_refused() {
    let plain: fn(Connection) -> Connection = |made| made;
    for (way, shaped, said) in [
        ("a plain dial", plain, "kestrel"),
        ("a way that pins", pinning, "kestrel"),
        ("a plain dial, in other letters", plain, "KESTREL"),
    ] {
        let skiff = skiff_told_of_kestrel();
        let (heard, ended) = linked_as(&skiff, shaped, said).await;
        let kinds: Vec<&str> = heard.iter().map(tally::kind).collect();
        assert_eq!(
            kinds,
            ["Hello"],
            "over {way} it is said skiff's hello and no more"
        );
        let why = ended.err().map(|refused| refused.to_string());
        let why = why.expect("the link is refused");
        assert!(
            why.contains("this node is told that kestrel is the machine that keeps copies"),
            "saying whose name that is: {why}"
        );
        assert_eq!(
            skiff.machines().len(),
            0,
            "no record is made under the name over {way}"
        );
        assert_eq!(
            (skiff.admitted_at("kestrel"), skiff.admitted_at(said)),
            (Some(7), (said == "kestrel").then_some(7)),
            "when its own link was let in stands, and no other is marked"
        );
        assert_eq!(
            skiff.link_refused("kestrel").as_deref(),
            Some("as its own link left it"),
            "why its own link was last refused is not written over"
        );
        assert_eq!(
            (
                skiff.link_refused("KESTREL"),
                skiff.reached_over("place-7").ok()
            ),
            (None, Some(Vec::new())),
            "and nothing is kept under the name it said, or under the way"
        );
    }
}

// The dial held to the file of keys is that machine's own, so its far
// end is let in under the told name all the same; beside it, another
// name over any way is let in as ever.
#[tokio::test]
async fn the_held_dial_and_every_other_name_are_let_in_as_before() {
    let plain: fn(Connection) -> Connection = |made| made;
    let skiff = skiff_told_of_kestrel();
    let (heard, _) = linked_as(&skiff, plain, "kestrel").await;
    assert_eq!(heard.len(), 1, "any other way is refused that name");
    for (shaped, said) in [
        (held as fn(Connection) -> Connection, "kestrel"),
        (plain, "osprey"),
    ] {
        let skiff = skiff_told_of_kestrel();
        let (heard, _) = linked_as(&skiff, shaped, said).await;
        assert!(
            matches!(heard.last(), Some(Frame::Machine(_))),
            "{said} is let in and said skiff's machine: {heard:?}"
        );
    }
}

// A name that can't be read is no name to refuse by, and failing shut
// there would refuse every link of the machine on one bad read: the
// link is let in and the log says so once.
#[tokio::test]
async fn a_told_name_that_cant_be_read_lets_the_link_in_and_says_so() {
    let skiff = skiff_told_of_kestrel();
    unread(&skiff);
    let before = crate::lines::said().len();
    let plain: fn(Connection) -> Connection = |made| made;
    let (heard, _) = linked_as(&skiff, plain, "kestrel").await;
    assert!(
        matches!(heard.last(), Some(Frame::Machine(_))),
        "the link came up and skiff said its machine: {heard:?}"
    );
    let lines = crate::lines::said();
    let unread: Vec<&String> = (lines[before..].iter())
        .filter(|line| line.contains("can't be read"))
        .collect();
    assert_eq!(unread.len(), 1, "and the log says so once: {unread:?}");
    assert!(
        unread[0].contains("kestrel is let in"),
        "naming who was let in unasked: {unread:?}"
    );
}

// The node's own process holds the name from its start word, so its
// own dials never read the store for it and never fail open; only a
// link that comes in as its own process reads what the node kept.
#[test]
fn a_nodes_own_links_go_by_its_start_word_and_read_no_store() {
    let skiff = Memory::default();
    told(&skiff, "tern");
    assert_eq!(
        told_to(None, &skiff).ok(),
        Some(Some("tern".to_owned())),
        "a link in a process of its own reads what the node kept"
    );
    unread(&skiff);
    assert!(
        told_to(None, &skiff).is_err(),
        "and says so where it can't be read"
    );
    assert_eq!(
        told_to(Some(&Some("kestrel".to_owned())), &skiff).ok(),
        Some(Some("kestrel".to_owned())),
        "the node's own go by its start word, whatever the store reads"
    );
    assert_eq!(
        told_to(Some(&None), &skiff).ok(),
        Some(None),
        "and by none where it was started without the word"
    );
}
