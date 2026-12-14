//! A piece of a document past one answer, as the node's log says it.

use super::super::Documents;
use super::{KESTRL, PLAN, kept};
use crate::wire::Hypha;

/// What tern is answered asking `documents` for the piece of kestrel's
/// plan that begins `begins` bytes in, saying `hash` where it says
/// one. This build has no ask for a piece, so the plan is asked for
/// whole.
fn piece(documents: &Documents, begins: u64, hash: Option<&str>) -> Result<Hypha, String> {
    let _ = (begins, hash);
    documents.got("tern", KESTRL, PLAN)
}

// The log says who asked for which piece and how it went, with where
// the piece began, and never a word of what the plan holds. One line
// a piece: a read of seventeen pieces is seventeen lines, and a piece
// asked twice inside a minute is said once.
#[test]
fn the_log_says_a_piece_with_where_it_began_and_nothing_of_the_text() {
    let plan = "hovering low\n".repeat(40_000);
    let (_dir, documents) = kept("---\nstatus: active\n---\n", &plan);
    let said = crate::lines::said_holding;

    let first = piece(&documents, 0, None).expect("the first piece");
    let held = serde_json::to_value(&first.document).expect("JSON");
    let text = held["Piece"]["text"].as_str().unwrap_or_default();
    let hash = held["Piece"]["hash"].as_str().unwrap_or_default();
    let read = u64::try_from(text.len()).expect("a length");
    let second = piece(&documents, read, Some(hash));
    assert!(second.is_ok(), "the second piece is sent: {second:?}");
    let again = piece(&documents, read, Some(hash));
    assert!(again.is_ok(), "and sent again when asked again: {again:?}");
    let refused = piece(&documents, read, Some("another"));
    assert!(
        refused.is_err(),
        "a hash the plan doesn't have: {refused:?}"
    );

    for begins in [0, read] {
        let sent = format!(
            "tern asked for {KESTRL}'s {PLAN}, of which the piece from byte {begins} was sent"
        );
        let lines = said(&sent);
        assert_eq!(
            lines.len(),
            1,
            "the piece from byte {begins}, once: {lines:?}"
        );
    }
    let unsent = format!(
        "tern asked for {KESTRL}'s {PLAN}, of which no piece was sent: it was written since \
         its first piece was read"
    );
    let lines = said(&unsent);
    assert_eq!(lines.len(), 1, "the piece refused, once: {lines:?}");
    let told = said("hovering");
    assert!(told.is_empty(), "nothing of the plan's text: {told:?}");
}
