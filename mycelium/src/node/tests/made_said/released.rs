//! A release said once more. A maker's program whose word of a
//! release went unanswered says it again, and by then the book
//! holds no make standing at the place: where the newest line the
//! book keeps of the place is a release the node answers that
//! nothing more is kept, whoever asks, and any other word of the
//! place, as any word of a place the book never held, is refused.

use super::*;

/// A node on skiff whose book says tern, made at `tern-place`, is
/// released on its maker's word.
async fn tern_released(dir: &Path) -> Shared<Memory> {
    let (shared, _dialled) = made_and_heard(dir, &[("tern", "ASKER1")]);
    shared.unbook(&make_of("tern", "ASKER1"));
    let released = maker_says(&shared, ("tern-place", "released", BY), made::PERSON).await;
    assert_eq!(
        released,
        Ok((true, "tern was let go, and the book says so".to_owned())),
        "the first word is kept"
    );
    shared
}

/// What `shared` refuses a word of `place` with where its book
/// holds no make standing there.
fn no_make_at(place: &str) -> Result<(bool, String), String> {
    Err(format!(
        "skiff's book holds no make standing at \"{place}\", so nothing is kept of it: \
         `mycelium machines` lists the machines this node knows"
    ))
}

// The maker did nothing wrong by saying it twice, and no make
// stands to judge its asker by, so whoever asks is answered alike.
#[tokio::test]
async fn a_release_said_once_more_is_answered_as_not_kept_whoever_asks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = tern_released(dir.path()).await;
    for who in [made::PERSON, "ASKER1", "ASKER9", made::UNKNOWN] {
        assert_eq!(
            maker_says(&shared, ("tern-place", "released", BY), who).await,
            Ok((
                false,
                "tern is released already, so nothing more is kept".to_owned()
            )),
            "{who} says a release the book holds already"
        );
    }
    let book = fs::read_to_string(dir.path().join("made.jsonl")).expect("the book reads");
    assert_eq!(
        book.matches("\"released\"").count(),
        1,
        "the book says it once: {book}"
    );
    assert_eq!(
        crate::lines::said_holding(
            "ASKER9 said tern is released once more, and the book says so already, so \
             nothing is kept"
        )
        .len(),
        1,
        "and the log says who said it once more"
    );
}

// The answer tells of a release the book holds and of nothing
// else, so it is no way to ask what places there are.
#[tokio::test]
async fn a_release_said_of_a_place_the_book_never_held_is_refused_as_it_was() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = tern_released(dir.path()).await;
    assert_eq!(
        maker_says(&shared, ("wren-place", "released", BY), made::PERSON).await,
        no_make_at("wren-place"),
        "the book keeps a release, and none of this place"
    );
}

#[tokio::test]
async fn a_stop_or_a_start_said_of_a_make_released_is_refused_as_it_was() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = tern_released(dir.path()).await;
    for said in ["stopped", "started"] {
        assert_eq!(
            maker_says(&shared, ("tern-place", said, BY), made::PERSON).await,
            no_make_at("tern-place"),
            "{said} of a machine that is gone keeps and answers nothing"
        );
    }
}
