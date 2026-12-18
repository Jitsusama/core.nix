//! A start said of a machine made beside the node. The book holds
//! no make at the place, and a way the node was given reaches the
//! machine there: osprey, at `osprey-place`, which [`LENDER`]
//! reaches and a link over that way named. The word has each way
//! the node keeps to osprey dialled at once, moves no record and
//! sends no make to be dialled; where no kept way reaches the
//! machine it is refused as it was.

use super::released::no_make_at;
use super::*;

/// How long a case waits for what the word must bring about.
const PATIENCE: Duration = Duration::from_secs(30);

/// What the node answers a start it kept of osprey.
const DIALLED_NOW: &str = "osprey is no make of this node's book, but a way this node keeps \
                           reaches it, and that way is dialled now";

/// A node on skiff whose book holds no make, which keeps osprey as
/// the machine its provider's way to `osprey-place` reaches, with
/// what it sends to be dialled.
fn osprey_named(dir: &Path) -> (Shared<Memory>, Dialled) {
    let (shared, dialled) = made_and_heard(dir, &[]);
    shared
        .store
        .keep_named_over("lend osprey-place", "osprey")
        .expect("the name its way reached is kept");
    (shared, dialled)
}

// The harm this stands against: a machine a links file names was
// started by its provider's program, which told the node so that
// second, and the node refused the word for want of a make and
// dialled the machine minutes on, as the file was written again.
#[tokio::test(start_paused = true)]
async fn a_start_said_of_a_machine_beside_the_book_has_its_way_aside_dialled_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, mut dialled) = osprey_named(dir.path());
    let _way = shared.at_rest.kept(|| Some("osprey".to_owned()));
    let aside = shared.at_rest.aside().stands("osprey");

    assert_eq!(
        maker_says(&shared, ("osprey-place", "started", BY), "ASKER9").await,
        Ok((true, DIALLED_NOW.to_owned())),
        "the word is kept, though the book holds no make at the place"
    );
    tokio::time::timeout(PATIENCE, aside.named())
        .await
        .expect("the way that stood aside is dialled once more");
    assert!(
        shared.bringing.budget().watched("osprey").is_some(),
        "a way to osprey waiting out a drawn wait is dialled early"
    );
    assert_eq!(
        sent_to_dial(&mut dialled),
        Vec::<String>::new(),
        "no make is sent to be dialled, the book holding none"
    );
    let named = |one: &facts::Machine| one.name == "osprey";
    assert!(
        !shared.store.machines().iter().any(named),
        "no record is made or moved: osprey reads as its dial says"
    );
    assert_eq!(
        crate::lines::said_holding(
            "osprey, no make of the book's, is said started at \"osprey-place\", ASKER9 \
             saying it, so the way this node keeps to it is dialled now"
        )
        .len(),
        1,
        "the log says who said it, once"
    );
}

// A link the node let rest is dialled by the same word, as it is
// for whatever names its machine.
#[tokio::test(start_paused = true)]
async fn a_start_said_of_a_machine_beside_the_book_has_its_link_let_rest_dialled() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _dialled) = osprey_named(dir.path());
    let _way = shared.at_rest.kept(|| Some("osprey".to_owned()));
    shared.at_rest.ask("osprey", "nothing is on it");
    shared
        .at_rest
        .taken("osprey", 7)
        .expect("osprey is at rest");

    assert_eq!(
        maker_says(&shared, ("osprey-place", "started", BY), made::PERSON).await,
        Ok((true, DIALLED_NOW.to_owned())),
        "the word is kept"
    );
    assert!(
        !shared.at_rest.rests("osprey") && shared.at_rest.awaited("osprey"),
        "osprey is at rest no longer, and its link is on its way"
    );
}

// The maker did nothing wrong by saying a start of a machine whose
// link is up: nothing is dialled, and nothing is refused.
#[tokio::test(start_paused = true)]
async fn a_start_said_of_a_machine_beside_the_book_that_a_link_holds_dials_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _dialled) = osprey_named(dir.path());
    let _way = shared.at_rest.kept(|| Some("osprey".to_owned()));
    let claim = shared.store.claim("osprey").expect("the claim is tried");
    assert!(claim.is_some(), "a link holds osprey");

    assert_eq!(
        maker_says(&shared, ("osprey-place", "started", BY), made::PERSON).await,
        Ok((
            false,
            "osprey is linked already, so nothing more is dialled".to_owned()
        )),
        "nothing is kept, with no refusal"
    );
    assert_eq!(
        shared.bringing.budget().watched("osprey"),
        None,
        "and no way to osprey is dialled early"
    );
}

// A start said can't make a node dial what it doesn't keep a way
// to: a place no machine is known at, a machine no way kept now
// reaches and the name of the machine that keeps copies are each
// refused in the words a place the book never held is, and nothing
// is dialled for any of them.
#[tokio::test(start_paused = true)]
async fn a_start_said_of_a_place_no_kept_way_reaches_is_refused_and_dials_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, mut dialled) = made_and_heard(dir.path(), &[]);
    let osprey_place = ("osprey-place", "started", BY);
    assert_eq!(
        maker_says(&shared, osprey_place, made::PERSON).await,
        no_make_at("osprey-place"),
        "no machine is known at the place"
    );
    shared
        .store
        .keep_named_over("lend osprey-place", "osprey")
        .expect("the name its way reached is kept");
    assert_eq!(
        maker_says(&shared, osprey_place, made::PERSON).await,
        no_make_at("osprey-place"),
        "a way reached osprey there once, and none is kept now"
    );
    let _other = shared.at_rest.kept(|| Some("heron".to_owned()));
    assert_eq!(
        maker_says(&shared, osprey_place, made::PERSON).await,
        no_make_at("osprey-place"),
        "the one way kept reaches another machine"
    );
    let _way = shared.at_rest.kept(|| Some("osprey".to_owned()));
    let _aside = shared.at_rest.aside().stands("osprey");
    shared.store.tell_copies(Some("osprey"));
    assert_eq!(
        maker_says(&shared, osprey_place, made::PERSON).await,
        no_make_at("osprey-place"),
        "osprey is the name of the machine that keeps copies"
    );
    assert_eq!(
        shared.at_rest.aside().standing("osprey"),
        1,
        "the way aside stands still, dialled once more by none of these"
    );
    assert_eq!(
        shared.bringing.budget().watched("osprey"),
        None,
        "no way to osprey is dialled early"
    );
    assert_eq!(
        sent_to_dial(&mut dialled),
        Vec::<String>::new(),
        "and nothing is sent to be dialled"
    );
}
