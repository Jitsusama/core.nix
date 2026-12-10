//! What the machine that keeps copies answers and says over the
//! link it dials this machine by, and what becomes of each: a
//! refusal is said on to its asker as that machine's own words, cut
//! and escaped; an answer to no ask out, and a word of a quest's
//! file, are let go and said; and an answer for another quest, or
//! with no view, is the asker's to refuse.
//!
//! Apart from [`super::copies_in_alone`], which holds what crosses
//! that link, so neither file is past what one reads at a sitting.

use super::copies_in_alone::{QUEST, skiff_asking};
use super::*;

// The security seat's remainder: a refusal that machine answers
// went to its asker as it was said, so how long it was and what
// was in it were that machine's to choose, and it could open or
// end as a refusal this machine's node reads for more than its
// words.
#[tokio::test]
async fn a_refusal_the_machine_that_dials_in_answers_is_said_on_cut_and_escaped_as_its_own() {
    let [asked_none, _] = NO_QUEST_ASKED;
    let long = format!(
        "{}a line\nof its own \u{202e}turned, {} {asked_none}",
        crate::wire::NOTHING_STARTED,
        "w".repeat(5000)
    );
    for (words, cut) in [(long.as_str(), true), ("tern holds no such quest", false)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (asks, mut lines, mut far_writing) = skiff_asking(dir.path()).await;
        let view = asks.hypha_within("tern", (QUEST, Some("open"), "WALGIT"), PATIENCE);
        let mut view = std::pin::pin!(view);
        let crossed = tokio::select! {
            biased;
            heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Hypha { .. })) => heard,
            answer = &mut view => panic!("the open view was answered before it crossed: {answer:?}"),
        };
        let Some(Frame::Hypha { ask, .. }) = crossed.last() else {
            panic!("a quest's open view crosses: {crossed:?}");
        };
        let refusal = Frame::Started {
            ask: *ask,
            reply: Err(words.to_owned()),
        };
        says(&mut far_writing, &[refusal]).await;
        let refused = match within_patience(&mut view).await {
            Some(Ok(Err(why))) => why,
            other => panic!("the asker is answered: {other:?}"),
        };
        assert!(
            refused.starts_with("tern refused a quest's open view asked of it, in its own words")
                && refused.ends_with("what it answers is said on as its words and no more"),
            "its refusal is said on between words of this end's, so it opens and ends as \
             nothing a node reads a refusal for: {refused}"
        );
        assert_eq!(
            refused.contains(", cut short here ("),
            cut,
            "and is said cut only where it is: {refused}"
        );
        assert!(
            !refused.chars().any(crate::declared::escaped),
            "no control character of it is said on: {refused}"
        );
        let said = if cut {
            "(nothing started: a line\\nof its own \\u{202e}turned, www"
        } else {
            "(tern holds no such quest)"
        };
        assert!(
            refused.contains(said),
            "what opens it is said as that machine's words, each control escaped: {refused}"
        );
        assert!(
            refused.chars().count() < 500,
            "and no more than its first characters: {} in all",
            refused.chars().count()
        );
    }
}
