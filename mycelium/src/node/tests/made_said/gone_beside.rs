//! A release said of a machine made beside the node. The book holds
//! no make at the place, and a link over the way this node's
//! provider has to it named the machine there: osprey, at
//! `osprey-place`. Whoever says the word, the node asks that
//! provider itself, by one dial of the place, and only its line
//! that the machine is gone has the book keep osprey released, so
//! that the book lets it go for good; any other answer keeps
//! nothing, and a place no such link named is refused as it was.

use super::released::no_make_at;
use super::*;

/// A node on skiff whose book holds no make and whose one provider
/// is a stand-in that answers a link of any place as `link` says,
/// which keeps osprey as the machine that provider's way to
/// `osprey-place` reached.
fn osprey_beside(dir: &Path, link: &str) -> Shared<Memory> {
    let (mut shared, _dialled) = made_and_heard(dir, &[]);
    let provider = dir.join("lend");
    let text = format!("#!/bin/sh\n[ \"$1\" = link ] || exit 2\n{link}\n");
    crate::stand_in::program(&provider, &text);
    shared.providers = Arc::from(vec![provider.display().to_string()]);
    shared
        .store
        .keep_named_over("lend osprey-place", "osprey")
        .expect("the name its way reached is kept");
    shared
}

/// The machines the book of `shared` lets go for good.
fn let_go_for_good(shared: &Shared<Memory>) -> Vec<String> {
    let standing = shared.book.standing().expect("the book reads");
    standing.let_go.into_iter().collect()
}

// The harm this stands against: a provider's program said each
// release of a machine a links file named, and the node refused
// the word for want of a make, so no such machine was ever let go
// for good: 65 of them kept their columns in a node's ledgers.
#[tokio::test]
async fn a_release_said_of_a_machine_beside_the_book_is_kept_once_its_provider_says_it_gone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let gone = "echo 'mycelium-gone: lend released osprey-place' >&2\nexit 1";
    let shared = osprey_beside(dir.path(), gone);

    assert_eq!(
        maker_says(&shared, ("osprey-place", "released", BY), made::UNKNOWN).await,
        Ok((
            true,
            "osprey, no make of this node's book, is let go for good: its provider says it \
             is gone, and the book says so"
                .to_owned()
        )),
        "whoever says it, since the provider's own word is what is kept"
    );
    assert_eq!(
        let_go_for_good(&shared),
        ["osprey"],
        "the book lets it go for good"
    );
    assert_eq!(
        crate::lines::said_holding(
            "osprey, no make of the book's, is said released at \"osprey-place\", unknown \
             saying it, and its provider says it is gone (mycelium-gone: lend released \
             osprey-place), so the book lets it go for good"
        )
        .len(),
        1,
        "the log says who said it and what the provider said, once"
    );
    assert_eq!(
        maker_says(&shared, ("osprey-place", "released", BY), made::UNKNOWN).await,
        Ok((
            false,
            "the make at \"osprey-place\" is released already, so nothing more is kept".to_owned()
        )),
        "said once more, it is answered as any release the book holds"
    );
    let book = fs::read_to_string(dir.path().join("made.jsonl")).expect("the book reads");
    assert_eq!(
        book.matches("\"released\"").count(),
        1,
        "the book says it once: {book}"
    );
}

// One place is asked of at a time, so a word said twice at once
// dials its provider once and writes the book once.
#[tokio::test]
async fn a_release_said_while_its_provider_is_asked_keeps_nothing_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let slow = "sleep 1\necho 'mycelium-gone: lend released osprey-place' >&2\nexit 1";
    let shared = osprey_beside(dir.path(), slow);
    let said = ("osprey-place", "released", BY);

    let (first, second) = tokio::join!(
        maker_says(&shared, said, made::UNKNOWN),
        maker_says(&shared, said, made::UNKNOWN),
    );

    let mut answers = [first, second];
    answers.sort();
    assert_eq!(
        answers,
        [
            Ok((
                false,
                "osprey's provider is already being asked whether it is gone, so nothing \
                 more is kept"
                    .to_owned()
            )),
            Ok((
                true,
                "osprey, no make of this node's book, is let go for good: its provider \
                 says it is gone, and the book says so"
                    .to_owned()
            )),
        ],
        "one asks and keeps, and the other is told it is asked"
    );
    let book = fs::read_to_string(dir.path().join("made.jsonl")).expect("the book reads");
    assert_eq!(
        book.matches("\"released\"").count(),
        1,
        "the book says it once: {book}"
    );
}

// A provider that says nothing in time gives no word that its
// machine is gone: one stopped with its disk kept, or one its
// provider is slow to speak of, keeps what it holds, and the
// place can be asked of again.
#[tokio::test(start_paused = true)]
async fn a_release_said_of_a_machine_its_provider_is_silent_of_keeps_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = osprey_beside(dir.path(), "exec sleep 30");
    let asked = || {
        Ok((
            false,
            "osprey, no make of this node's book, is let go only on its provider's word \
             that it is gone, which is being asked for: the book lets it go once its \
             provider says so, as this node's log tells"
                .to_owned(),
        ))
    };

    for round in ["first", "again"] {
        assert_eq!(
            maker_says(&shared, ("osprey-place", "released", BY), made::UNKNOWN).await,
            asked(),
            "the word is answered while its provider is asked: {round}"
        );
        tokio::time::sleep(Duration::from_secs(60)).await;
    }

    assert_eq!(
        crate::lines::said_holding(
            "osprey, no make of the book's, is said released at \"osprey-place\", unknown \
             saying it, but its provider doesn't say it is gone: asked now it says nothing \
             of that, so nothing is kept"
        )
        .len(),
        2,
        "the log says how each asking ended"
    );
    assert_eq!(
        let_go_for_good(&shared),
        Vec::<String>::new(),
        "silence lets nothing go"
    );
    let book = fs::read_to_string(dir.path().join("made.jsonl")).unwrap_or_default();
    assert!(!book.contains("\"released\""), "the book says none: {book}");
}

// A false word must drop nothing: a machine stopped keeps its
// disks and links again, and one let go meanwhile would come back
// holding files the realm deleted.
#[tokio::test]
async fn a_release_said_of_a_machine_its_provider_doesnt_say_gone_keeps_nothing() {
    for (link, said) in [
        (
            "echo 'mycelium-stopped: osprey-place is TERMINATED' >&2\nexit 1",
            "says it is stopped",
        ),
        (
            "echo \"lend: osprey-place isn't a place made here\" >&2\nexit 1",
            "says nothing of that",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = osprey_beside(dir.path(), link);
        assert_eq!(
            maker_says(&shared, ("osprey-place", "released", BY), made::PERSON).await,
            Ok((
                false,
                format!(
                    "osprey, no make of this node's book, is let go only on its provider's \
                     word that it is gone, and its provider, asked now, {said}, so nothing is \
                     kept"
                )
            )),
            "even the person's word is no proof: {said}"
        );
        assert_eq!(
            let_go_for_good(&shared),
            Vec::<String>::new(),
            "the book lets nothing go"
        );
        assert!(
            !dir.path().join("made.jsonl").exists(),
            "and no line is written"
        );
    }
}

// The node dials only a place a link over its own provider's way
// named a machine at, so the word is no way to have it run its
// provider at a place of the asker's choosing.
#[tokio::test]
async fn a_release_said_of_a_place_no_link_named_a_machine_at_is_refused_as_it_was() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let asked = dir.path().join("asked");
    let link = format!("echo \"$2\" >> '{}'\nexit 1", asked.display());
    let shared = osprey_beside(dir.path(), &link);

    assert_eq!(
        maker_says(&shared, ("wren-place", "released", BY), made::PERSON).await,
        no_make_at("wren-place"),
        "no machine is known at the place"
    );
    assert!(!asked.exists(), "and its provider is asked nothing");
}
