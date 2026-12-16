//! The quest a piece is on where its own log names none: a run's, by the
//! session that started it; a session's bill in an hour its log has no
//! turn in, by that session. A quest's spans are summed from these, so a
//! piece left on no quest is spend its quest's cell never says.

use super::tests::{H, billed, history, read, run, settle, turn};
use super::{Piece, Ratios};

/// The quest of each piece `pieces` hold at `hour`, beside its kind and
/// its dollars, in the order of their dollars.
fn quests_at(pieces: &[Piece], hour: i64) -> Vec<(&str, Option<&str>, f64)> {
    let mut there: Vec<(&str, Option<&str>, f64)> = pieces
        .iter()
        .filter(|piece| piece.hour == hour)
        .map(|piece| (piece.kind.as_str(), piece.quest.as_deref(), piece.dollars))
        .collect();
    there.sort_by(|one, other| other.2.total_cmp(&one.2));
    there
}

// A council asked for by a turn at 13:59 starts at 14:00, and the session
// that asked says nothing more until it returns. The run is that
// session's work on the quest it last spent on: read by the run's own
// hour alone it was on none, and in no quest's spans.
#[test]
fn a_run_begun_in_an_hour_its_session_said_nothing_in_is_on_the_quest_it_last_served() {
    let history = history();
    turn(&history, "me", H, "opus", 10.0, Some("Q1"));
    turn(&history, "r1", H + 2, "opus", 4.0, None);
    turn(&history, "r2", H + 2, "opus", 0.25, Some("Q2"));
    run(&history, "council", "me", H + 2, 5.0, &["r1", "r2"]);
    let pieces = read(&history, H, H + 3).unwrap().pieces(&Ratios::default());
    assert_eq!(
        quests_at(&pieces, H + 2),
        [
            ("subagent:council", Some("Q1"), 4.0),
            // What of the run's cost no log of it covers.
            ("subagent:council", Some("Q1"), 0.75),
            // An agent whose own log names a quest stays on it.
            ("subagent:council", Some("Q2"), 0.25),
        ],
        "a run begun in an hour its session has no turn in isn't on the quest that session \
         last served, or an agent's own quest gave way to it"
    );
}

// A session that served two quests in the hour it started a run in: the
// hours don't say which it had loaded at the run's start, so the run is
// on the one it spent most on in that hour, where it was on whichever
// id sorts last.
#[test]
fn a_run_begun_in_an_hour_its_session_served_two_quests_is_on_the_one_it_spent_most_on() {
    let history = history();
    turn(&history, "me", H, "opus", 9.0, Some("QA"));
    turn(&history, "me", H, "haiku", 1.0, Some("QB"));
    turn(&history, "r1", H + 1, "opus", 4.0, None);
    run(&history, "council", "me", H, 4.0, &["r1"]);
    let pieces = read(&history, H, H + 2).unwrap().pieces(&Ratios::default());
    assert_eq!(
        quests_at(&pieces, H + 1),
        [("subagent:council", Some("QA"), 4.0)],
        "a run begun in an hour its session served two quests isn't on the one that session \
         spent most on"
    );
}

// A session with no turn at or before the hour its run began served no
// quest the hours know of: the run is on none, never on one it took up
// after.
#[test]
fn a_run_begun_before_its_session_s_first_turn_is_on_no_quest() {
    let history = history();
    turn(&history, "me", H + 1, "opus", 10.0, Some("Q1"));
    turn(&history, "r1", H, "opus", 4.0, None);
    run(&history, "council", "me", H, 4.0, &["r1"]);
    let pieces = read(&history, H, H + 2).unwrap().pieces(&Ratios::default());
    assert_eq!(
        quests_at(&pieces, H),
        [("subagent:council", None, 4.0)],
        "a run begun before its session's first turn was put on a quest that session took \
         up after"
    );
}

// A session's bill can fall in an hour its log has no turn in, near an
// hour's edge or under a call that ran long. The session never left its
// quest, so the bill is that quest's: on none, the quest's spans read
// short of its own session's. A bill before the session's first turn is
// on no quest the hours know of.
#[test]
fn a_logged_session_s_bill_in_a_turnless_hour_is_on_the_quest_it_last_served() {
    let history = history();
    turn(&history, "s1", H + 1, "opus", 10.0, Some("Q1"));
    turn(&history, "s1", H + 1, "haiku", 1.0, Some("Q2"));
    billed(&history, "warehouse", H, "pi", "haiku", Some("s1"), 2.0);
    billed(&history, "warehouse", H + 3, "pi", "haiku", Some("s1"), 4.0);
    settle(&history, H + 4);
    let pieces = read(&history, H, H + 4).unwrap().pieces(&Ratios::default());
    assert_eq!(
        quests_at(&pieces, H + 3),
        [("agent", Some("Q1"), 4.0)],
        "a logged session's bill in an hour past its last turn isn't on the quest it spent \
         most on in the last hour it spent in"
    );
    assert_eq!(
        quests_at(&pieces, H),
        [("agent", None, 2.0)],
        "a bill before a session's first turn was put on a quest it took up after"
    );
}

// A session whose turns in the billed hour all list at nothing has no
// share to split its bill by, so the bill stands alone: on the quest
// those turns name.
#[test]
fn a_bill_in_an_hour_its_session_s_turns_list_at_nothing_is_on_their_quest() {
    let history = history();
    turn(&history, "s1", H, "opus", 0.0, Some("Q1"));
    billed(&history, "warehouse", H, "pi", "opus", Some("s1"), 4.0);
    settle(&history, H + 1);
    let pieces = read(&history, H, H + 1).unwrap().pieces(&Ratios::default());
    assert_eq!(
        quests_at(&pieces, H),
        [("agent", Some("Q1"), 4.0)],
        "a bill in an hour its session's turns list at nothing isn't on the quest they name"
    );
}
