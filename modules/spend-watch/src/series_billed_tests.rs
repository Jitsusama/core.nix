//! A bill that names a session with no turn in the billed hour: what the
//! piece it makes is called, whichever of the three ways the session is
//! known. A logged session's stays its own; a session no log here knows
//! is elsewhere's; a run's agent's is its run's, under the session that
//! started it, on the budget the bill says.

use super::tests::{H, billed, budgeted, fed_declared, history, read, run, settle, turn};
use super::{Inputs, Piece, Ratios, Source};

/// What a piece is called and holds: its session, kind, persona, model,
/// tool, budget and dollars.
fn called(piece: &Piece) -> (&str, &str, &str, &str, &str, &str, f64) {
    (
        piece.session.as_str(),
        piece.kind.as_str(),
        piece.persona.as_str(),
        piece.model.as_str(),
        piece.tool.as_str(),
        piece.budget.as_str(),
        piece.dollars,
    )
}

/// The one piece `pieces` hold at `hour`.
fn only(pieces: &[Piece], hour: i64) -> &Piece {
    let there: Vec<&Piece> = pieces.iter().filter(|piece| piece.hour == hour).collect();
    assert_eq!(
        there.len(),
        1,
        "the hour holds {} pieces, not the bill's one: {there:?}",
        there.len()
    );
    there[0]
}

// A session's bill can fall in the hour after its last turn, near an
// hour's edge. Its log is here, so the piece is that session's own work,
// on the model the bill names: called elsewhere's or nobody's, it would
// drop out of what the session spent.
#[test]
fn a_logged_session_billed_in_an_hour_it_said_nothing_in_keeps_its_bill() {
    let history = history();
    turn(&history, "s1", H, "opus", 10.0, Some("Q1"));
    billed(&history, "warehouse", H + 1, "pi", "haiku", Some("s1"), 4.0);
    settle(&history, H + 2);
    let pieces = read(&history, H, H + 2).unwrap().pieces(&Ratios::default());
    let piece = only(&pieces, H + 1);
    assert_eq!(
        called(piece),
        ("s1", "agent", "", "haiku", "pi", "default", 4.0),
        "a logged session's bill in a turnless hour isn't its own agent's"
    );
    assert_eq!(
        piece.source,
        Source::Warehouse,
        "a settled hour's bill wasn't called the warehouse's"
    );
}

// A session no log here knows is another machine's, or a one-shot run's:
// its bill is elsewhere's, on the model the bill names.
#[test]
fn a_session_no_log_knows_is_billed_elsewhere_on_its_bill_s_model() {
    let history = history();
    turn(&history, "s1", H, "opus", 10.0, Some("Q1"));
    billed(
        &history,
        "warehouse",
        H + 1,
        "pi",
        "haiku",
        Some("gone"),
        3.0,
    );
    settle(&history, H + 2);
    let pieces = read(&history, H, H + 2).unwrap().pieces(&Ratios::default());
    assert_eq!(
        called(only(&pieces, H + 1)),
        ("elsewhere", "elsewhere", "", "haiku", "pi", "default", 3.0),
        "a gone session's bill isn't elsewhere's on the bill's model"
    );
}

// A run's agent keeps a session of its own, and the warehouse bills that
// session. Billed in an hour the agent's log has no turn in, the bill is
// the run's work under the session that started it, and on the budget
// the bill says, whatever that session drew on as the run began.
#[test]
fn a_run_s_agent_billed_in_a_turnless_hour_is_its_run_s_on_the_bill_s_budget() {
    let history = history();
    budgeted(&history, "me", H, "anthropic", Some("delta"), 10.0);
    run(&history, "council", "me", H, 5.0, &["r1"]);
    billed(&history, "warehouse", H + 1, "pi", "opus", Some("r1"), 2.0);
    settle(&history, H + 2);
    let pieces = Inputs::read(&history, &fed_declared(), H, H + 2)
        .unwrap()
        .pieces(&Ratios::default());
    assert_eq!(
        called(only(&pieces, H + 1)),
        (
            "me",
            "subagent:council",
            "critic",
            "opus",
            "pi",
            "proxy",
            2.0
        ),
        "a run's agent's bill isn't its run's, under its session, on the bill's budget"
    );
}
