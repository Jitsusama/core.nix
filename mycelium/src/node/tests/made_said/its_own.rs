//! That what a node keeps of a make while it runs is that make's
//! own. A place is made at again once its make is released, while
//! what kept the older make linked may yet be letting it go, and two
//! makes of one name may stand: a mark kept by the place alone, or
//! an asking found by the name alone, would answer for another make.

use super::*;

/// A node on skiff whose book holds tern at `tern-place`, booked no
/// more, and gull made at that place since, with what it sends to
/// be dialled and tern's make.
fn gull_made_where_tern_stands(dir: &Path) -> (Shared<Memory>, Dialled, Made) {
    let (shared, dialled) = made_and_heard(dir, &[("tern", "ASKER1")]);
    let tern = make_of("tern", "ASKER1");
    shared.unbook(&tern);
    let mut gull = make_of("gull", "ASKER1");
    gull.place = "tern-place".to_owned();
    shared.book.made(&gull).expect("the newer make is kept");
    (shared, dialled, tern)
}

// What kept the older make linked is letting it go, waiting on its
// provider, as a word comes of the make kept since at its place.
#[tokio::test]
async fn a_word_of_a_place_made_at_again_is_not_left_to_what_lets_the_older_make_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, mut dialled, tern) = gull_made_where_tern_stands(dir.path());
    shared.keeper_leaves(&tern, jiff::Timestamp::now(), &mut || ());
    assert_eq!(
        maker_says(&shared, ("tern-place", "started", BY), "").await,
        Ok((true, "gull is dialled now".to_owned())),
        "it is tern this node lets go, and the word is of gull"
    );
    assert_eq!(sent_to_dial(&mut dialled), ["gull"], "so gull is dialled");
}

#[tokio::test]
async fn a_word_of_a_place_made_at_again_is_not_taken_for_the_older_makes_dial() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, mut dialled, tern) = gull_made_where_tern_stands(dir.path());
    shared.dial_made(tern, Arc::new(Notify::new()));
    assert_eq!(
        maker_says(&shared, ("tern-place", "started", BY), "").await,
        Ok((true, "gull is dialled now".to_owned())),
        "it is tern whose dial is on its way, and the word is of gull"
    );
    assert_eq!(
        sent_to_dial(&mut dialled),
        ["tern", "gull"],
        "so gull is dialled too"
    );
}

// Two makes of a name may stand, and this node asks the provider of
// the older to start it: a start said meanwhile of the newer is no
// word of the make that asking dials as it ends.
#[tokio::test]
async fn a_start_said_while_this_node_asks_for_an_older_make_of_the_name_is_dialled() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let let_end = dir.path().join("let-end");
    let ends = format!(
        "while [ ! -e '{}' ]; do sleep 0.05; done\nexit 0",
        let_end.display()
    );
    let (skiff, mut dials) = skiff_with_osprey_stopped(dir.path(), &ends);
    let standing = skiff.book.standing().expect("the book reads").made;
    let older = standing.first().expect("osprey's make stands").clone();
    let mut newer = older.clone();
    newer.place = "osprey-later".to_owned();
    skiff.book.made(&newer).expect("the newer make is kept");
    let provider = older.provider.clone();
    let mut asked = skiff.started_again(&older, provider, "ASKER1".to_owned());
    assert_eq!(
        maker_says(&skiff, ("osprey-later", "started", BY), "").await,
        Ok((true, "osprey is dialled now".to_owned())),
        "the asking is of the older make, so it dials none of this one"
    );
    let sent: Vec<String> = std::iter::from_fn(|| dials.try_recv().ok())
        .map(|(made, _)| made.place)
        .collect();
    assert_eq!(sent, ["osprey-later"], "and the newer make is dialled");
    assert_eq!(
        starts_kept(&skiff),
        0,
        "with no start kept beside an asking that isn't its own"
    );
    fs::write(&let_end, "").expect("the provider is let end");
    let ended = tokio::time::timeout(PATIENCE, asked.wait_for(Option::is_some)).await;
    assert!(
        matches!(ended, Ok(Ok(_))),
        "the asking of the older make ends"
    );
}
