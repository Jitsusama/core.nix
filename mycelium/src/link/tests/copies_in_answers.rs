//! What the machine that keeps copies answers and says over the
//! link it dials this machine by, and what becomes of each: a
//! refusal is said on to its asker as that machine's own words, cut
//! and escaped; an answer to no ask out, and a word of a quest's
//! file, are let go and said; and an answer for another quest, or
//! with no view, is the asker's to refuse.
//!
//! Apart from [`super::copies_in_alone`], which holds what crosses
//! that link, so neither file is past what one reads at a sitting.

use super::copies_in::machine_of;
use super::copies_in_alone::{QUEST, answered, let_go_since, skiff_asking, skiff_dialled_by_tern};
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

/// A word of a quest's file such as an end that shares says, which
/// tern says here though nothing of a quest crosses this link.
fn share_said() -> Frame {
    Frame::Share(Say::Want {
        quest: QUEST.to_owned(),
        file: "README.md".to_owned(),
        at: None,
    })
}

/// What skiff's end says and logs where tern says its hello, its
/// machine and then `frame`, and goes: the kinds of frame skiff
/// said, and the log's lines of a frame let go.
async fn said_and_let_go(shares: Option<Places>, frame: Frame) -> (Vec<&'static str>, Vec<String>) {
    let before = crate::lines::said().len();
    let (skiff_end, far_reading, mut far_writing) =
        skiff_dialled_by_tern(Memory::default(), shares, None);
    let hello = Frame::Hello(realm("tern").hello());
    says(&mut far_writing, &[hello, machine_of("tern"), frame]).await;
    let mut lines = BufReader::new(far_reading).lines();
    let mut heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    far_writing.shutdown().await.expect("the far end closes");
    heard.extend(heard_until(&mut lines, |_| false).await);
    let ended = skiff_end.await.expect("skiff's end ran");
    let kinds: Vec<&'static str> = heard.iter().map(tally::kind).collect();
    assert!(
        ended.is_ok() && kinds.contains(&"Machine"),
        "the link came up: {kinds:?}, {ended:?}"
    );
    (kinds, let_go_since(before))
}

// A hand mutant of the change that made this rule lived: an answer
// to no ask this end has out, taken, showed nowhere its test read,
// which went on to send an answer of another shape. Here that
// machine says the one answer and goes, so the one line is all
// there is to read.
#[tokio::test]
async fn an_answer_to_no_ask_out_is_let_go_and_said_where_that_machine_says_nothing_after() {
    let (kinds, let_go) = said_and_let_go(None, answered(77, Some("what it reads"))).await;
    assert!(
        kinds.iter().all(|kind| ["Hello", "Machine"].contains(kind)),
        "nothing is said back of it: {kinds:?}"
    );
    assert_eq!(let_go.len(), 1, "one line, of the one frame: {let_go:?}");
    assert!(
        let_go[0].contains("said a frame of the kind Started, which is let go unanswered"),
        "which says its kind: {let_go:?}"
    );
}

// The tests' keeper's row: no case had that machine SAY a word of
// a quest's file, which an end that shares would answer.
#[tokio::test]
async fn a_word_of_a_quests_file_the_machine_that_dials_in_says_is_let_go_and_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let given = quests_given_to_tern(dir.path(), &[QUEST]);
    let (kinds, let_go) = said_and_let_go(Some(given), share_said()).await;
    assert!(
        kinds.iter().all(|kind| ["Hello", "Machine"].contains(kind)),
        "no word of a quest answers it, though the quest is given to it: {kinds:?}"
    );
    assert_eq!(let_go.len(), 1, "one line, of the one frame: {let_go:?}");
    assert!(
        let_go[0].contains("said a frame of the kind Share, which is let go unanswered"),
        "which says its kind: {let_go:?}"
    );
}

// Another hand mutant lived: a word of a quest let cross where
// that machine dials in. None is handed to that link's writer, so
// the rule is asked here itself.
#[test]
fn a_word_of_a_quest_crosses_neither_way_where_that_machine_dials_in() {
    let share = share_said();
    for way in [copies::Way::Said, copies::Way::Heard] {
        assert!(
            !copies::crosses(&share, copies::Side::DialledIn, way),
            "none crosses the link that machine dialled, {way:?}"
        );
        assert!(
            copies::crosses(&share, copies::Side::Dialled, way),
            "and each crosses the link this node dialled it by, {way:?}"
        );
    }
}

// The tests' keeper's row: the asker's own reading of an answer
// was held by no case over this link. A record of another quest,
// and one with no view where a view was asked, are refused there.
#[tokio::test]
async fn a_record_of_another_quest_or_with_no_view_is_refused_by_its_asker() {
    for (id, view) in [
        ("QEST-20261124-OTHER1", Some("what it reads")),
        (QUEST, None),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (asks, mut lines, mut far_writing) = skiff_asking(dir.path()).await;
        let asked = asks.hypha_within("tern", (QUEST, Some("open"), "WALGIT"), PATIENCE);
        let mut asked = std::pin::pin!(asked);
        let crossed = tokio::select! {
            biased;
            heard = heard_until(&mut lines, |frame| matches!(frame, Frame::Hypha { .. })) => heard,
            answer = &mut asked => panic!("the open view was answered before it crossed: {answer:?}"),
        };
        let Some(Frame::Hypha { ask, .. }) = crossed.last() else {
            panic!("a quest's open view crosses: {crossed:?}");
        };
        let document = view.map(|view| crate::wire::Document::Said(view.to_owned()));
        let record = json!({"id": id});
        let answer = Frame::Started {
            ask: *ask,
            reply: Ok(Response::Hypha(Box::new(crate::wire::Hypha {
                record,
                document,
            }))),
        };
        says(&mut far_writing, &[answer]).await;
        let refused = match within_patience(&mut asked).await {
            Some(Ok(Err(why))) => why,
            other => panic!("the asker refuses it: {other:?}"),
        };
        assert_eq!(
            refused, "tern answered another quest or document than was asked",
            "{id} with {view:?} is no answer to the view asked"
        );
    }
}

// The tests' keeper's row: only the view named `open`, letter for
// letter, crosses. One named in other letters, with a space, or
// another view is answered here as any other ask is.
#[tokio::test]
async fn a_view_named_in_other_letters_or_another_view_is_answered_here_and_crosses_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (asks, mut lines, mut far_writing) = skiff_asking(dir.path()).await;
    for view in ["Open", "open ", " open", "whole", ""] {
        let asked = asks.hypha_within("tern", (QUEST, Some(view), "WALGIT"), PATIENCE);
        let refused = match within_patience(asked).await {
            Some(Ok(Err(why))) => why,
            other => panic!("the view {view:?} is answered here, at once: {other:?}"),
        };
        assert!(
            refused.contains("is asked a quest's open view and nothing else")
                && refused.ends_with(NO_QUEST_ASKED[0]),
            "the view {view:?} is refused in the fixed words: {refused}"
        );
    }
    far_writing.shutdown().await.expect("the far end closes");
    let after = heard_until(&mut lines, |_| false).await;
    let kinds: Vec<&str> = after.iter().map(tally::kind).collect();
    assert!(
        !kinds.contains(&"Hypha"),
        "and none of them crossed: {kinds:?}"
    );
}

/// The most of that machine's words that are said on, as the page
/// says it: held here as the number itself, so a bound moved in the
/// program is a test red.
const MOST: usize = 200;

/// That machine's words as `said` holds them, between this end's.
fn its_words(said: &str) -> &str {
    let opens = said.find('(').expect("its words open") + 1;
    let ends = said.rfind("): it is the machine").expect("its words end");
    &said[opens..ends]
}

// The keeper of the tests' rows on the change that said a refusal
// on as that machine's own words: its test held the bound as fewer
// than 500 characters in all, so neither the 200, its edge, nor
// that an escape counts as the characters it is written in was
// held by anything.
#[test]
fn a_refusal_is_said_whole_at_two_hundred_characters_and_cut_at_the_next() {
    let whole = "w".repeat(MOST);
    let at = copies::refusal_said("tern", &whole);
    assert_eq!(
        (its_words(&at), at.contains(", cut short here")),
        (whole.as_str(), false),
        "two hundred characters are said whole"
    );
    let past = copies::refusal_said("tern", &format!("{whole}x"));
    assert_eq!(
        (its_words(&past), past.contains(", cut short here")),
        (whole.as_str(), true),
        "and one more is cut to the two hundred, and said cut"
    );
    let none = copies::refusal_said("tern", "");
    assert_eq!(
        (its_words(&none), none.contains(", cut short here")),
        ("", false),
        "a refusal of no words is said as none, whole"
    );
}

#[test]
fn a_refusals_escapes_count_as_the_characters_they_are_written_in() {
    let breaks = |many: usize| copies::refusal_said("tern", &"\n".repeat(many));
    let half = MOST / 2;
    let at = breaks(half);
    assert_eq!(
        (its_words(&at), at.contains(", cut short here")),
        ("\\n".repeat(half).as_str(), false),
        "a hundred line breaks are two hundred characters as escaped, said whole"
    );
    let past = breaks(half + 1);
    assert_eq!(
        (its_words(&past), past.contains(", cut short here")),
        ("\\n".repeat(half).as_str(), true),
        "and one more is cut"
    );
    // An escape that would pass the bound is left out whole, never
    // said in part.
    let nearly = "w".repeat(MOST - 1);
    let turned = copies::refusal_said("tern", &format!("{nearly}\u{202e}"));
    assert_eq!(
        (its_words(&turned), turned.contains(", cut short here")),
        (nearly.as_str(), true),
        "a mark whose escape is longer than what is left goes whole"
    );
    let parted = copies::refusal_said("tern", "a line\u{2028}parted");
    assert_eq!(
        its_words(&parted),
        "a line\\u{2028}parted",
        "a separator of lines is escaped as a control character is"
    );
}

/// Skiff's end of a link tern dialled plainly, by its own key and
/// with no word of copies, at a node told no name, with a node's
/// asks behind it, once both have said hello and their machines.
async fn skiff_asking_plainly(
    dir: &std::path::Path,
) -> (starts::Asks, FarLines, WriteHalf<DuplexStream>) {
    let asks = starts::Asks::default();
    let there: starts::There = Arc::new(|_: &str, words: &[String]| words.to_vec());
    let starting = Starting {
        asking: Some(Asking::Kept(asks.clone(), there)),
        ..steering(dir)
    };
    let (near, far_end) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let proven = Proven {
        by: member("skiff"),
        far: "tern".to_owned(),
    };
    tokio::spawn(async move {
        let end = connection(reading, writing);
        run(Memory::default(), &proven, end, None, Some(starting)).await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far_end);
    let hello = Frame::Hello(realm("tern").hello());
    says(&mut far_writing, &[hello, machine_of("tern")]).await;
    let mut lines = BufReader::new(far_reading).lines();
    heard_until(&mut lines, |frame| matches!(frame, Frame::Machine(_))).await;
    (asks, lines, far_writing)
}

// A hand mutant of that change lived: the wrap laid on any end's
// refusal, where it is the dialled-in end of the machine that
// keeps copies alone that says one on as that machine's words. A
// machine linked plainly is this node's peer, and what it refuses
// an ask with is read by the node as it was said.
#[tokio::test]
async fn a_refusal_a_machine_linked_plainly_answers_is_handed_on_as_it_was_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (asks, mut lines, mut far_writing) = skiff_asking_plainly(dir.path()).await;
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
        reply: Err("tern holds no such quest; ask again".to_owned()),
    };
    says(&mut far_writing, &[refusal]).await;
    let refused = match within_patience(&mut view).await {
        Some(Ok(Err(why))) => why,
        other => panic!("the asker is answered: {other:?}"),
    };
    assert_eq!(
        refused, "tern holds no such quest; ask again",
        "a peer's refusal is its own, with no word of this end's about it"
    );
}
