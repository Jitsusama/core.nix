//! The name a node is told the machine that keeps copies of the
//! quests this machine shares says in its hello, held by the store:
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

/// Tells `store` that its node is told `name` is the machine that
/// keeps copies, as a node's store is as it is opened.
fn told(store: &Memory, name: &str) {
    store.tell_copies(Some(name));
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

// Our council on the change that told a node the name (000061): a
// way pinned ahead to that name, whose far end says another, had
// why it was refused kept under the name, though the refusal of
// that name says nothing is kept under it.
#[test]
fn a_way_pinned_to_the_told_name_whose_far_end_says_another_keeps_no_refusal_under_it() {
    let skiff = Memory::default();
    told(&skiff, "kestrel");
    let named = OnceLock::from("kestrel".to_owned());
    let refused =
        pinned(&skiff, Some(&named), None, "osprey").expect_err("osprey isn't who was dialled");
    assert_eq!(
        refused.kind(),
        io::ErrorKind::PermissionDenied,
        "it is refused all the same: {refused}"
    );
    assert_eq!(
        skiff.link_refused("kestrel"),
        None,
        "and why is kept under no name the machine that keeps copies says"
    );
}
