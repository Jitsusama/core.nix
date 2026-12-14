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
