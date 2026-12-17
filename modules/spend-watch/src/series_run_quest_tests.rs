//! The quest a piece is on where its own log names none: a run's, by the
//! session that started it; a session's bill in an hour its log has no
//! turn in, by that session. A quest's spans are summed from these, so a
//! piece left on no quest is spend its quest's cell never says.

use super::tests::{H, billed, fed_declared, history, read, run, settle, turn};
use super::{Inputs, Piece, Ratios};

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

/// The quest of each piece of the council's that `pieces` hold at `hour`.
fn council_at(pieces: &[Piece], hour: i64) -> Vec<Option<&str>> {
    let council = quests_at(pieces, hour)
        .into_iter()
        .filter(|(kind, _, _)| *kind == "subagent:council");
    council.map(|(_, quest, _)| quest).collect()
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

/// What `me` spent at an hour past `H`, on a model and a quest.
type Spent = (i64, &'static str, f64, Option<&'static str>);

// The hours don't say which quest a session had loaded as it started a
// run, so the run is on the named quest it spent most on in the last
// hour it spent in. Spend on no quest is weighed against none: a session
// that spent nine dollars before it loaded a quest and one after started
// that hour's council for the quest, and an id a log said as empty is
// none. A quest is weighed by the whole it spent that hour, on every
// model, its rows read together whatever their models' names. Where two
// tie the one whose id sorts last stands. And the last hour spent in is
// the one asked, however little was spent in it: an hour wholly on none
// answers none, though the hour before named a quest (round 000589, F1,
// F2, F7, F8, F9, F15, F21; #12483's round, F1, F8).
#[test]
fn a_run_is_on_the_named_quest_its_session_spent_most_on_in_the_last_hour_it_spent_in() {
    let cases: [(&str, &[Spent], Option<&str>); 6] = [
        (
            "nine dollars on none beside one on a quest",
            &[(2, "opus", 9.0, None), (2, "haiku", 1.0, Some("Q1"))],
            Some("Q1"),
        ),
        (
            "nine dollars under an empty id beside one on a quest",
            &[(2, "opus", 9.0, Some("")), (2, "haiku", 1.0, Some("Q1"))],
            Some("Q1"),
        ),
        (
            "a quest whose two rows, on models either side of another's, sum past its one",
            &[
                (2, "haiku", 3.0, Some("QA")),
                (2, "sonnet", 3.0, Some("QA")),
                (2, "opus", 5.0, Some("QB")),
            ],
            Some("QA"),
        ),
        (
            "two quests that tie",
            &[(2, "opus", 5.0, Some("QA")), (2, "haiku", 5.0, Some("QB"))],
            Some("QB"),
        ),
        (
            "a quest an hour before an hour wholly on none",
            &[(0, "opus", 10.0, Some("Q1")), (1, "opus", 1.0, None)],
            None,
        ),
        (
            "two hours spent in before the run's, the older the costlier",
            &[(0, "opus", 10.0, Some("Q1")), (1, "opus", 1.0, Some("Q2"))],
            Some("Q2"),
        ),
    ];
    // Every case is read before any is judged, so one that fails hides
    // none after it.
    let mut on = Vec::new();
    for (what, spent, _) in &cases {
        let history = history();
        for &(past, model, cost, quest) in *spent {
            turn(&history, "me", H + past, model, cost, quest);
        }
        turn(&history, "r1", H + 2, "opus", 4.0, None);
        run(&history, "council", "me", H + 2, 4.0, &["r1"]);
        let pieces = read(&history, H, H + 3).unwrap().pieces(&Ratios::default());
        let council = council_at(&pieces, H + 2);
        let council: Vec<Option<String>> = council.into_iter().map(owned).collect();
        on.push((*what, council));
    }
    let meant = cases.map(|(what, _, quest)| (what, vec![owned(quest)]));
    assert_eq!(
        on, meant,
        "a run isn't on the named quest its session spent most on in the last hour it \
         spent in"
    );
}

/// A quest's id, kept past the pieces that name it.
fn owned(quest: Option<&str>) -> Option<String> {
    quest.map(str::to_owned)
}

/// A turn of a log that has no header, kept under an empty session id,
/// naming a quest and a budget, and the row such a log leaves of its
/// session, naming a repo.
fn headerless(history: &crate::history::History, hour: i64) {
    history
        .db
        .execute(
            "INSERT INTO turns VALUES ('', ?1, ?2, 'opus', 'anthropic', 'agent', 'Q9',
             0, 0, 0, 0, 0, 10.0, 0, 0, NULL, 0, 0, NULL, 'delta')",
            rusqlite::params![crate::time::hour_start(hour), hour],
        )
        .unwrap();
    history
        .db
        .execute(
            "INSERT INTO sessions (id, cwd, repo, started) VALUES ('', '/y', 'theirs', 0)",
            [],
        )
        .unwrap();
}

// A run with no recorded starter is looked up under an empty session
// id, and the turns of every log that has no header are kept under that
// id too. Read as a session's, they put the run on the quest and the
// budget a stranger's log last named, in every hour after it. No
// session is named so: the run is on no quest, in no repo, and draws on
// the default budget (round 000589, F14; #12483's round, F9). Nor is an
// agent named so: a run whose agents hold an empty id took every such
// log's turns as that agent's (F10, F15).
#[test]
fn a_run_with_no_recorded_starter_is_no_session_s_whatever_a_headerless_log_says() {
    let history = history();
    headerless(&history, H);
    turn(&history, "r1", H + 1, "opus", 4.0, None);
    run(&history, "council", "", H + 1, 5.0, &["r1", ""]);
    history
        .db
        .execute("UPDATE runs SET parent = NULL", [])
        .unwrap();
    let inputs = Inputs::read(&history, &fed_declared(), H, H + 2).unwrap();
    let pieces = inputs.pieces(&Ratios::default());
    let mut there: Vec<(&str, Option<&str>, &str, &str, f64)> = pieces
        .iter()
        .filter(|piece| piece.hour == H + 1)
        .map(|piece| {
            let (kind, budget) = (piece.kind.as_str(), piece.budget.as_str());
            let quest = piece.quest.as_deref();
            (kind, quest, budget, piece.repo.as_str(), piece.dollars)
        })
        .collect();
    there.sort_by(|one, other| other.4.total_cmp(&one.4));
    assert_eq!(
        there,
        [
            ("subagent:council", None, "proxy", "", 4.0),
            ("subagent:council", None, "proxy", "", 1.0),
        ],
        "a run with no recorded starter was put on the quest, the repo or the budget that a \
         log with no header named"
    );
    assert_eq!(
        quests_at(&pieces, H),
        [("agent", Some("Q9"), 10.0)],
        "a log with no header was read as an agent's of a run that named an empty id"
    );
}

// A run's agent can be billed in an hour its own log has no turn in, as
// any session can. Where its log named a quest by then the bill is that
// quest's, as its turns are; it was put on its run's, whatever its own
// log said. One whose log named none, or said an empty id, is on its
// run's (round 000589, F3, F10, F16, F22; #12483's round, F1).
#[test]
fn a_run_s_agent_billed_in_a_turnless_hour_is_on_the_quest_its_own_log_served() {
    let history = history();
    turn(&history, "me", H, "opus", 10.0, Some("Q1"));
    turn(&history, "r1", H, "opus", 4.0, None);
    turn(&history, "r2", H, "opus", 0.25, Some("Q2"));
    turn(&history, "r3", H, "opus", 0.25, Some(""));
    run(&history, "council", "me", H, 5.0, &["r1", "r2", "r3"]);
    billed(&history, "warehouse", H + 1, "pi", "opus", Some("r1"), 3.0);
    billed(&history, "warehouse", H + 1, "pi", "opus", Some("r2"), 2.0);
    billed(&history, "warehouse", H + 1, "pi", "opus", Some("r3"), 1.0);
    settle(&history, H + 2);
    let pieces = read(&history, H, H + 2).unwrap().pieces(&Ratios::default());
    assert_eq!(
        quests_at(&pieces, H + 1),
        [
            ("subagent:council", Some("Q1"), 3.0),
            ("subagent:council", Some("Q2"), 2.0),
            ("subagent:council", Some("Q1"), 1.0),
        ],
        "a run's agent billed in an hour its log has no turn in isn't on the quest its own \
         log served, or one whose log named none, or an empty id, left its run's"
    );
}
