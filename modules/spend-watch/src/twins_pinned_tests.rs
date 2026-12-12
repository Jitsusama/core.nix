//! What `held_elsewhere` asks, pinned clause by clause: how many copies
//! are asked, what makes a turn another's twin, the second a session
//! began, the plans its two asks are answered by, and what a history
//! that can't be asked says.

use super::tests::{FORKED, Said, all_let_go, counted, holding, put, put_as};
use super::{ASKED, TWIN, WENT, held_elsewhere};
use crate::history::History;

// The oldest copy asked is the thirty-second newest: a twin of it alone
// is found, as one of the thirty-third is not.
#[test]
fn the_oldest_of_the_copies_asked_is_found_by_its_twin() {
    let began = 40.0 * 60.0;
    for (copies, found) in [(32, true), (33, false)] {
        let mut turns: Vec<(&str, u32)> = vec![("s1", 0)];
        turns.extend((0..copies).map(|minute| ("s2", minute)));
        let history = holding(&[("s1", -60.0), ("s2", began)], &turns);
        assert_eq!(
            counted(&history, "s2", began),
            found,
            "whether a twin of the oldest of {copies} copies is found: the 32 newest \
             aren't what is asked"
        );
    }
}

// A twin is the same turn: made the same second, on the same model, of
// the same kind, with the same tokens in and out. Another session's
// turn of that second that differs in any of them is another turn, and
// says nothing of what the fork copied.
#[test]
fn a_turn_of_the_same_second_said_otherwise_is_no_twin() {
    let others: [Said; 4] = [
        ("n", "person", 1, 1),
        ("m", "side", 1, 1),
        ("m", "person", 2, 1),
        ("m", "person", 1, 2),
    ];
    for other in others {
        let history = holding(&[("s1", 0.0), ("s2", FORKED)], &[("s2", 1)]);
        put_as(&history, "s1", 1, other);
        assert!(
            !counted(&history, "s2", FORKED),
            "a turn of the same second said as {other:?}, where the copy is on m, a \
             person's, one token in and one out, was taken as its twin"
        );
    }
}

// A session's own turns are from the second it began on, so a twin made
// at that very second is its own, held or let go.
#[test]
fn a_turn_made_the_second_its_session_began_is_its_own() {
    let held = holding(&[("s1", 60.0), ("s2", FORKED)], &[("s1", 1), ("s2", 1)]);
    assert!(
        counted(&held, "s2", FORKED),
        "a twin made the second its session began is taken as a copy that session made"
    );
    let gone = holding(&[("s1", 300.0), ("s2", FORKED)], &[("s1", 5)]);
    all_let_go(&gone);
    put(&gone, "s2", 5);
    assert!(
        counted(&gone, "s2", FORKED),
        "the latest turn a session let go, made the second it began, is taken as a \
         copy that session made"
    );
}

/// The steps the history would answer `ask` by, a line each.
fn plan(history: &History, ask: &str, with: &[&dyn rusqlite::ToSql]) -> String {
    let steps: Vec<String> = history
        .db
        .prepare(&format!("EXPLAIN QUERY PLAN {ask}"))
        .expect("the plan is asked")
        .query_map(with, |row| row.get(3))
        .expect("the plan is read")
        .map(|step| step.expect("a step is read"))
        .collect();
    steps.join("\n")
}

/// What a plan reads whole, by the name each is asked under: every
/// scan but that of the copies picked out, and of the one row asked.
fn read_whole(plan: &str) -> Vec<&str> {
    plan.lines()
        .filter(|step| step.starts_with("SCAN"))
        .filter_map(|step| step.split_whitespace().last())
        .filter(|read| !["ROW", "copied"].contains(read))
        .collect()
}

// Each ask is made of every waiting fork twice a pass, over a history
// of millions of turns and tens of thousands of sessions, so neither
// may read the turns or the sessions whole: the copies are a fork's
// newest by the index every turn is unique by, a twin is found by the
// second it was made, and a session by its id. What went is kept a row
// a session, with no index by its latest turn, and is read whole.
#[test]
fn neither_ask_reads_the_turns_or_the_sessions_whole() {
    let history = holding(&[("s1", 0.0), ("s2", FORKED)], &[("s1", 1), ("s2", 1)]);
    all_let_go(&history);
    let twin = plan(&history, TWIN, &[&"s2", &FORKED, &ASKED]);
    let went = plan(&history, WENT, &[&"s2", &FORKED]);
    let none: Vec<&str> = Vec::new();
    assert_eq!(read_whole(&twin), none, "a twin is asked for so:\n{twin}");
    assert_eq!(
        read_whole(&went),
        ["gone"],
        "the latest turn let go is asked for so:\n{went}"
    );
    for by in [
        "INDEX turns_once",
        "INDEX turns_at",
        "sqlite_autoindex_sessions_1",
    ] {
        assert!(
            twin.contains(by),
            "a twin is asked for without {by}:\n{twin}"
        );
    }
    for by in ["INDEX turns_once", "sqlite_autoindex_sessions_1"] {
        assert!(
            went.contains(by),
            "the latest turn let go is asked for without {by}:\n{went}"
        );
    }
}

// A history that can't be asked says so: "none is" would leave a fork
// waiting, counted for what it copied, with no word of why.
#[test]
fn a_history_that_can_t_be_asked_says_so() {
    let history = holding(&[("s1", 0.0), ("s2", FORKED)], &[("s1", 1), ("s2", 1)]);
    history
        .db
        .execute_batch("DROP TABLE sessions")
        .expect("the sessions are dropped");
    let said = held_elsewhere(&history, "s2", FORKED);
    assert!(
        matches!(&said, Err(why) if why.contains("sessions")),
        "a history with no sessions to ask doesn't say what it couldn't ask: {said:?}"
    );
}

// A history that has let nothing go has no table of what went. That is
// no fault: it is asked of what it holds alone.
#[test]
fn a_history_that_let_nothing_go_is_asked_of_what_it_holds_alone() {
    let history = holding(&[("s2", FORKED)], &[("s2", 1)]);
    assert_eq!(
        crate::aged::holds(&history, "table", "aged_sessions"),
        Ok(false),
        "a history that let nothing go holds a table of what went"
    );
    assert_eq!(
        held_elsewhere(&history, "s2", FORKED),
        Ok(false),
        "a history with no table of what went can't be asked for a twin"
    );
}
