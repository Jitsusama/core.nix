//! Whether one session asked the start that began another, as the
//! book answers it: by the machine and the id together, of the
//! starts that began new work alone, never yes of a line that says
//! no asking session, and for as long as it holds the line.

use super::names::present;
use super::*;
use crate::node::starts::Began;
use crate::wire::Asked;

/// The hold on tern the start these cases ask of landed as.
const BEGUN: (&str, &str) = ("tern", "h-begun");

/// A start at `at` whose line says the session `asker` asked it,
/// where it names one: an agent's asked at this node's own
/// sockets, or, relayed here from `from`, one taken as its
/// maker's, which the book keeps as the person's.
fn saying(asker: Option<&str>, from: Option<&str>, at: i64) -> Kept {
    let by = from.map_or(By::Agent(Kind::Fence), |_| By::Person);
    let said = |asker: &str| Asked {
        by: Maker::Cell("OSPREY".to_owned()),
        at,
        words: Some("0".repeat(64)),
        surface: None,
        asking_session: Some(asker.to_owned()),
        gives: None,
        asker: None,
    };
    Kept {
        started_by: Some("OSPREY".to_owned()),
        relayed_from: from.map(str::to_owned),
        asked: asker.map(said),
        ..asked(by, at)
    }
}

/// A book whose one start, landed as [`BEGUN`], says `asker` asked
/// it from `from`, and began the session `s-begun`.
fn begun_by(asker: Option<&str>, from: Option<&str>) -> (tempfile::TempDir, Starts) {
    let (dir, starts) = book();
    started(&starts, saying(asker, from, NOW), BEGUN.0, BEGUN.1);
    present(&starts, &[("s-begun", Some(BEGUN))], NOW + 1);
    (dir, starts)
}

// A cell starts a session and reads what it said the same day: the
// line of that start says which session asked it, and the session
// it began names the hold the start landed as.
#[test]
fn a_session_a_starts_line_says_asked_it_began_the_session_of_its_hold() {
    let (_dir, starts) = begun_by(Some("s-asker"), None);

    assert_eq!(
        starts.began_by((None, "s-asker"), "s-begun"),
        Began::ByIt,
        "the start that began it says this session asked it, at this node's own sockets"
    );
    assert_eq!(
        starts.began_by((None, "s-other"), "s-begun"),
        Began::ByAnother,
        "and it says so of no other session"
    );
    assert_eq!(
        starts.began_by((None, "s-asker"), "s-unheard"),
        Began::NotKnown,
        "and that session began none its line does not keep"
    );
}

// A line that keeps nothing of who asked says no asking session:
// that answers nothing, and never yes.
#[test]
fn a_start_that_says_no_asking_session_answers_not_known() {
    let (_dir, starts) = begun_by(None, None);

    assert_eq!(
        starts.began_by((None, "s-asker"), "s-begun"),
        Began::NotKnown,
        "its line says no asking session"
    );
    assert_eq!(
        starts.began_by((None, "s-asker"), "s-unheard"),
        Began::NotKnown,
        "and the book holds no start that began a session it never heard of"
    );
}

// A line may keep who asked and name no session among it, as one
// an older build wrote does: it answers nothing either.
#[test]
fn a_line_that_says_who_asked_and_no_asking_session_answers_not_known() {
    let (_dir, starts) = book();
    let mut unproved = saying(Some("s-asker"), None, NOW);
    let said = unproved.asked.as_mut().expect("the line says who asked");
    said.asking_session = None;
    started(&starts, unproved, BEGUN.0, BEGUN.1);
    present(&starts, &[("s-begun", Some(BEGUN))], NOW + 1);

    assert_eq!(
        starts.began_by((None, "s-asker"), "s-begun"),
        Began::NotKnown,
        "its line says who asked and names no session among it"
    );
}

// Two machines may each hold a session of one id, so a line says a
// session asked it only with the machine whose node counted it.
#[test]
fn a_session_of_the_same_id_on_another_machine_is_another() {
    let (_dir, starts) = begun_by(Some("s-asker"), Some("osprey"));
    let by = |from| starts.began_by((from, "s-asker"), "s-begun");

    assert_eq!(
        by(Some("osprey")),
        Began::ByIt,
        "osprey's node counted the start and says its session asked it"
    );
    assert_eq!(
        by(Some("wren")),
        Began::ByAnother,
        "wren's session of that id asked none of it"
    );
    assert_eq!(
        by(None),
        Began::ByAnother,
        "nor did one that asks at this node's own sockets"
    );
}

// Whoever brings a session back began none: the start that began it
// is the one that says it began new work, wherever it runs by now.
#[test]
fn a_start_that_brought_the_session_back_began_it_for_nobody() {
    let (_dir, starts) = begun_by(Some("s-asker"), None);
    let back = Kept {
        resumes: Some("s-begun".to_owned()),
        ..saying(Some("s-other"), None, NOW + 2)
    };
    started(&starts, back, LIVE.0, LIVE.1);
    present(&starts, &[("s-begun", Some(LIVE))], NOW + 3);

    assert_eq!(
        starts.began_by((None, "s-asker"), "s-begun"),
        Began::ByIt,
        "the session that asked its first start began it"
    );
    assert_eq!(
        starts.began_by((None, "s-other"), "s-begun"),
        Began::ByAnother,
        "and the one that brought it back did not"
    );
}

// Where the start that began a session has left the book and one
// that brought it back keeps it, nothing says who began it.
#[test]
fn a_session_only_a_start_that_brought_it_back_keeps_is_not_known() {
    let (_dir, starts) = book();
    let back = Kept {
        resumes: Some("s-begun".to_owned()),
        ..saying(Some("s-other"), None, NOW)
    };
    started(&starts, back, LIVE.0, LIVE.1);
    present(&starts, &[("s-begun", Some(LIVE))], NOW + 1);

    assert_eq!(
        starts.began_by((None, "s-other"), "s-begun"),
        Began::NotKnown,
        "the one start that keeps it began no new work"
    );
}

// A book from before a session was held to the hold it named first
// may keep one session on the starts of two holds. Yes is said only
// where each start that began it says the same.
#[test]
fn starts_that_disagree_on_who_asked_are_never_a_yes() {
    let keeping = |asker: Option<&str>, at: i64| Kept {
        session: vec!["s-begun".to_owned()],
        ..saying(asker, None, at)
    };
    let both = |first: Option<&str>, second: Option<&str>| {
        let (_dir, starts) = book();
        started(&starts, keeping(first, NOW), BEGUN.0, BEGUN.1);
        started(&starts, keeping(second, NOW + 1), LIVE.0, LIVE.1);
        starts.began_by((None, "s-asker"), "s-begun")
    };

    assert_eq!(
        both(Some("s-asker"), Some("s-asker")),
        Began::ByIt,
        "each start that began it says the session"
    );
    assert_eq!(
        both(Some("s-asker"), None),
        Began::NotKnown,
        "one of them says no asking session"
    );
    assert_eq!(
        both(Some("s-asker"), Some("s-other")),
        Began::ByAnother,
        "one of them says another session"
    );
    assert_eq!(
        both(None, Some("s-other")),
        Began::ByAnother,
        "one says another session, whatever the other leaves unsaid"
    );
}

// The word is the line's, so a node started again answers the same
// from its file.
#[test]
fn a_book_read_back_says_who_asked_as_it_did() {
    let (dir, starts) = begun_by(Some("s-asker"), Some("osprey"));
    drop(starts);

    let again = Starts::at(dir.path().join("starts.jsonl"));

    assert_eq!(
        again.began_by((Some("osprey"), "s-asker"), "s-begun"),
        Began::ByIt,
        "the file says the asking session, the machine and the session begun"
    );
}

// The answer holds while the book holds the line: past its bound
// while a session names the hold, and not known once the line went.
#[test]
fn who_asked_is_answered_for_as_long_as_the_book_holds_the_line() {
    let (_dir, starts) = begun_by(Some("s-asker"), None);
    crowded(&starts);
    lives(&starts, &[BEGUN], LATER);
    lives(&starts, &[BEGUN], LATER + HOUR);
    assert_eq!(
        starts.began_by((None, "s-asker"), "s-begun"),
        Began::ByIt,
        "past the bound, while a session names its hold"
    );

    lives(&starts, &[], LATER + HOUR + DAY - 1);
    assert_eq!(
        starts.began_by((None, "s-asker"), "s-begun"),
        Began::ByIt,
        "a second short of a day unnamed the line stands"
    );
    lives(&starts, &[], LATER + HOUR + DAY);

    assert_eq!(
        starts.began_by((None, "s-asker"), "s-begun"),
        Began::NotKnown,
        "a day after its hold was last named the line is gone"
    );
}

// A relay taken as an agent's keeps which session asked on the
// relaying node's word alone, which any session there can have its
// node say. The book's reading answers nothing by it: such a line
// says no asking session, whatever it keeps.
#[test]
fn a_relay_taken_as_an_agents_says_no_asking_session_to_the_books_reading() {
    let (_dir, starts) = book();
    let relayed = Kept {
        by: By::Agent(Kind::Fence),
        ..saying(Some("s-asker"), Some("osprey"), NOW)
    };
    started(&starts, relayed, BEGUN.0, BEGUN.1);
    present(&starts, &[("s-begun", Some(BEGUN))], NOW + 1);

    assert_eq!(
        (
            starts.began_by((Some("osprey"), "s-asker"), "s-begun"),
            starts.began_as_by((Some("osprey"), "s-asker"), BEGUN)
        ),
        (Began::NotKnown, Began::NotKnown),
        "wanted the session an agent's relay names answered not known, of the session and the hold"
    );
    assert_eq!(
        starts.began_as_by((Some("osprey"), "s-other"), BEGUN),
        Began::NotKnown,
        "wanted no other session answered as another by a line that says none"
    );
}

/// What `starts` answers of whether the session `pair` names, with
/// the machine whose node says it asks, asked the start that began
/// the hold `hold`.
fn began_as(starts: &Starts, pair: (Option<&str>, &str), hold: (&str, &str)) -> Began {
    starts.began_as_by(pair, hold)
}

// A presence is its writer's word, and which sessions a start keeps
// is what presences said. Which hold a start landed as is the
// book's own word, so a caller that knows by other means which hold
// a session began in asks of the hold: the same three answers, by
// the machine and the id together.
#[test]
fn the_start_that_began_a_hold_says_who_asked_it_whatever_sessions_it_keeps() {
    let (_dir, starts) = begun_by(Some("s-asker"), Some("osprey"));
    let by = |from, asker| began_as(&starts, (from, asker), BEGUN);

    assert_eq!(
        by(Some("osprey"), "s-asker"),
        Began::ByIt,
        "wanted the start that landed as the hold to say osprey's session asked it"
    );
    assert_eq!(
        by(Some("osprey"), "s-other"),
        Began::ByAnother,
        "wanted no other session of osprey's said to have asked it"
    );
    assert_eq!(
        by(Some("wren"), "s-asker"),
        Began::ByAnother,
        "wanted wren's session of that id said to have asked none of it"
    );
    assert_eq!(
        by(None, "s-asker"),
        Began::ByAnother,
        "wanted one that asks at this node's own sockets said to have asked none of it"
    );
}

// A hold no start the book holds landed as, and one whose start
// says no asking session, answer nothing, and never yes.
#[test]
fn a_hold_whose_start_says_no_asking_session_or_that_no_start_began_is_not_known() {
    let (_dir, starts) = begun_by(None, Some("osprey"));
    let pair = (Some("osprey"), "s-asker");

    assert_eq!(
        began_as(&starts, pair, BEGUN),
        Began::NotKnown,
        "wanted a start that says no asking session to answer nothing"
    );
    assert_eq!(
        began_as(&starts, pair, LIVE),
        Began::NotKnown,
        "wanted a hold no start landed as to answer nothing"
    );
}

// The start that began a hold is the one that says it began new
// work there: one that brought a session back into the hold began
// it for nobody, and a hold of the same id on another machine is
// another hold.
#[test]
fn only_the_start_of_new_work_that_landed_as_the_hold_says_who_began_it() {
    let (_dir, starts) = begun_by(Some("s-asker"), None);
    let back = Kept {
        resumes: Some("s-begun".to_owned()),
        ..saying(Some("s-other"), None, NOW + 2)
    };
    started(&starts, back, BEGUN.0, BEGUN.1);
    let beside = saying(Some("s-other"), None, NOW + 3);
    started(&starts, beside, "wren", BEGUN.1);

    assert_eq!(
        began_as(&starts, (None, "s-asker"), BEGUN),
        Began::ByIt,
        "wanted the session that asked the hold's first start to have begun it"
    );
    assert_eq!(
        began_as(&starts, (None, "s-other"), BEGUN),
        Began::ByAnother,
        "wanted the one that brought a session back there to have begun none of it"
    );
    assert_eq!(
        began_as(&starts, (None, "s-asker"), ("wren", BEGUN.1)),
        Began::ByAnother,
        "wanted the hold of that id on wren to be another's"
    );
}
