//! A maker's word of a make whose machine's name is another's to
//! keep: a later make's of that name, booked or in the book alone,
//! or the machine's that keeps copies. Such a word moves nothing
//! kept under the name, and a release of it is the book's alone.

use super::*;

/// Says each word of the older make of tern, the one at
/// `tern-place`, while a later make of the name stands stopped on
/// [`BY`], and holds that none moves the name: the start and the
/// stop keep nothing, the machine reads stopped on the same words,
/// nothing is dialled, and the release is the book's alone.
async fn the_older_make_moves_nothing(shared: &Shared<Memory>, dialled: &mut Dialled) {
    let unmoved = "a later make of tern stands at another place, so this word of \"tern-place\" \
                   changes nothing";
    for said in ["started", "stopped"] {
        assert_eq!(
            maker_says(shared, ("tern-place", said, "another hand"), "").await,
            Ok((false, unmoved.to_owned())),
            "{said} of the older make keeps nothing"
        );
    }
    let tern = record_of(shared, "tern");
    assert_eq!(tern.state, Readiness::Stopped, "it reads stopped still");
    assert_eq!(
        tern.stopped.map(|stopped| stopped.by).as_deref(),
        Some(BY),
        "on the words said of the later make"
    );
    assert!(sent_to_dial(dialled).is_empty(), "and nothing is dialled");
    assert_eq!(
        maker_says(shared, ("tern-place", "released", BY), made::PERSON).await,
        Ok((
            true,
            "the book says the make of tern at \"tern-place\" is released, and the later make \
             of tern stands as it was"
                .to_owned()
        )),
        "a release of the older make is the book's alone"
    );
    assert!(
        shared.store.left_at("tern").is_none(),
        "and its machine is said left by nothing"
    );
}

// A machine's name may be made again at another place while the
// older make's line stands in the book, and the node books the later
// one though the book never kept its line: a word of the older one
// must move nothing of the machine the later one keeps.
#[tokio::test]
async fn a_makers_word_of_a_make_a_later_one_of_its_name_stands_over_moves_nothing_of_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, mut dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    let mut later = make_of("tern", "ASKER1");
    later.place = "tern-later".to_owned();
    shared.book_for(&later);
    // What keeps the later make linked hears its machine stopped.
    shared.stops(&later, jiff::Timestamp::now(), BY);
    the_older_make_moves_nothing(&shared, &mut dialled).await;
    let standing = shared.book.standing().expect("the book reads").made;
    assert!(
        standing.is_empty(),
        "and the book holds the older make no more"
    );
}

// The book holds a later make of a name though nothing books it,
// as where what kept it linked ended on a stop: the name and its
// stop are that make's, and a word of the older one moves neither.
#[tokio::test]
async fn a_makers_word_of_an_older_make_moves_nothing_of_a_later_one_nothing_keeps_linked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, mut dialled) = made_and_heard(dir.path(), &[("tern", "ASKER1")]);
    shared.unbook(&make_of("tern", "ASKER1"));
    let mut later = make_of("tern", "ASKER1");
    later.place = "tern-later".to_owned();
    shared.book.made(&later).expect("the later make is kept");
    assert_eq!(
        maker_says(&shared, ("tern-later", "stopped", BY), "").await,
        Ok((true, "tern reads stopped on its maker's word".to_owned())),
        "the later make's machine is said stopped"
    );
    the_older_make_moves_nothing(&shared, &mut dialled).await;
    let standing = shared.book.standing().expect("the book reads").made;
    let places: Vec<&str> = standing.iter().map(|made| made.place.as_str()).collect();
    assert_eq!(
        places,
        ["tern-later"],
        "and the later make stands in the book"
    );
}

// A make may stand in the book under the name of the machine that
// keeps copies, where its provider named it so and didn't release
// it: nothing kept under that name is such a make's to move.
#[tokio::test]
async fn a_makers_word_of_a_make_under_the_copies_machines_name_moves_nothing_kept_under_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, mut dialled) = made_and_heard(dir.path(), &[("gull", "ASKER1")]);
    shared.unbook(&make_of("gull", "ASKER1"));
    shared.store.tell_copies(Some("gull"));
    let copies = "gull is the name of the machine that keeps copies of the quests this machine \
                  shares";
    assert_eq!(
        maker_says(&shared, ("gull-place", "stopped", BY), "").await,
        Ok((
            false,
            format!("{copies}, so nothing is kept of a make under it")
        )),
        "a stop keeps nothing"
    );
    assert_eq!(
        record_of(&shared, "gull").state,
        Readiness::Ready,
        "the machine that keeps copies reads as it did"
    );
    assert_eq!(
        maker_says(&shared, ("gull-place", "released", BY), made::PERSON).await,
        Ok((
            true,
            format!(
                "the book says the make of gull at \"gull-place\" is released, and nothing \
                 else is kept of it, since {copies}"
            )
        )),
        "a release is the book's alone"
    );
    let standing = shared.book.standing().expect("the book reads").made;
    assert!(standing.is_empty(), "which holds the make no more");
    assert!(
        shared.store.left_at("gull").is_none(),
        "and the machine that keeps copies is said left by nothing"
    );
    assert!(
        sent_to_dial(&mut dialled).is_empty(),
        "and nothing is dialled"
    );
}
