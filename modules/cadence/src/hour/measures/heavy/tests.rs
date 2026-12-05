use jiff::Timestamp;
use serde_json::json;

use super::*;

const NOW: i64 = 1_796_476_000;

fn at(seconds: i64) -> String {
    Timestamp::from_second(seconds)
        .expect("a time the tests name")
        .to_string()
}

/// A line of the queue's record: a run of `kind` by `session` that was
/// given its turn `ran` seconds before it ended, `ago` seconds back.
fn outcome(kind: &str, session: &str, what: &str, ran: i64, ago: i64) -> String {
    json!({
        "kind": kind, "session": session, "what": what,
        "asked": at(NOW - ago - ran - 5),
        "started": at(NOW - ago - ran),
        "ended": at(NOW - ago),
    })
    .to_string()
}

/// The work realm listing each of `cells`, an id and its address.
fn listed(cells: &[(&str, &str)]) -> Vec<(String, String)> {
    let sessions: Vec<Value> = cells
        .iter()
        .map(|(id, address)| json!({"id": id, "address": address, "machine": "here"}))
        .collect();
    vec![(
        "work".to_owned(),
        json!({"Ok": {"Sessions": sessions}}).to_string(),
    )]
}

fn read(outcomes: &[String], cells: &[(&str, &str)]) -> Measure {
    heavy(Some(&outcomes.join("\n")), &listed(cells), NOW, "ORCH")
}

#[test]
fn a_build_or_vm_check_of_a_minute_that_ended_this_hour_is_laid_to_its_cell() {
    let waited = json!({
        "kind": "build", "session": "id-a", "what": "gave up waiting",
        "asked": at(NOW - 900), "ended": at(NOW - 600),
    });
    let read = read(
        &[
            outcome("build", "id-a", "nix build .#thing", 60, 10),
            // A two-hour gate counts once, in the hour it ends.
            outcome("vm-check", "id-b", "bash gate.sh check HEAD", 7203, 3599),
            // Each near miss: a second short, a kind that is no load, a
            // turn never given, an end an hour back, and one yet to come.
            outcome("build", "id-a", "short", 59, 10),
            outcome("world-walk", "id-a", "git push", 600, 10),
            waited.to_string(),
            outcome("build", "id-c", "an hour back", 600, 3600),
            outcome("build", "id-a", "yet to end", 600, -1),
        ],
        &[("id-a", "AAAAAA"), ("id-b", "BBBBBB"), ("id-c", "CCCCCC")],
    );
    assert_eq!(
        (read.now.to_string(), read.target, read.owner.as_str()),
        ("2".to_owned(), Some(0.0), "ORCH"),
        "the heavy runs of the hour were miscounted, or not held to none: {:?}",
        read.behind
    );
    assert_eq!(
        read.behind,
        [
            "AAAAAA ran nix build .#thing for 1 min · AAAAAA",
            "BBBBBB ran bash gate.sh check HEAD for 120 min · BBBBBB",
        ],
        "a run wasn't laid to the cell whose session started it, or a near miss was counted"
    );
    assert_eq!(
        (read.key.as_str(), read.class, read.says.as_str()),
        (
            KEY,
            Class::Cells,
            "heavy runs started on this machine that ended in the last hour: builds and VM \
             checks of a minute or more in the queue's record, which holds none still going \
             or started outside it"
        ),
        "the card doesn't say what the record can't show"
    );
}

#[test]
fn a_step_that_only_sends_its_work_elsewhere_is_left_out_and_said() {
    let read = read(
        &[
            outcome(
                "build",
                "id-a",
                "(elsewhere run check -- pnpm test",
                113,
                10,
            ),
            outcome("build", "id-a", "  elsewhere run x", 70, 20),
            // Left out of nothing: sent in the hour before, a step that
            // sends only part of its work, and a word that opens alike.
            outcome("build", "id-a", "elsewhere run old", 70, 3700),
            outcome("build", "id-a", "cd x && elsewhere run y", 70, 30),
            outcome("build", "id-a", "elsewhere runs-here", 70, 40),
        ],
        &[("id-a", "AAAAAA")],
    );
    assert_eq!(
        read.behind,
        [
            "AAAAAA ran cd x && elsewhere run y for 1 min · AAAAAA",
            "AAAAAA ran elsewhere runs-here for 1 min · AAAAAA",
        ],
        "a step that only sends its work elsewhere was counted, or one that doesn't was left out"
    );
    assert!(
        read.now.to_string() == "2"
            && read
                .says
                .ends_with("started outside it (2 that only sent work elsewhere left out)"),
        "those left out weren't said, or one of the hour before was: {}",
        read.says
    );
}

#[test]
fn a_cell_with_heavy_runs_two_hours_running_is_told_to_the_orchestrator_too() {
    let read = read(
        &[
            outcome("build", "id-a", "this hour", 120, 10),
            outcome("build", "id-a", "this hour again", 120, 20),
            outcome("vm-check", "id-a", "the hour before", 120, 3700),
            // One hour alone tells nobody else: the hour before only,
            // this hour only, and one two hours back.
            outcome("build", "id-b", "before only", 120, 3700),
            outcome("build", "id-c", "now only", 120, 30),
            outcome("build", "id-c", "long ago", 120, 7200),
        ],
        &[("id-a", "AAAAAA"), ("id-b", "BBBBBB"), ("id-c", "CCCCCC")],
    );
    assert_eq!(
        read.behind,
        [
            "AAAAAA ran this hour for 2 min · AAAAAA",
            "AAAAAA ran this hour again for 2 min · AAAAAA",
            "CCCCCC ran now only for 2 min · CCCCCC",
            "AAAAAA started heavy runs here two hours running: 2 this hour, 1 the hour before \
             · ORCH",
        ],
        "a cell that repeated wasn't told to the orchestrator, or one that didn't was"
    );
    assert_eq!(
        read.now.to_string(),
        "3",
        "the line for a cell that repeated was counted as a run"
    );
}

#[test]
fn a_run_whose_session_is_known_by_no_address_is_laid_to_the_orchestrator() {
    let unnamed = json!({
        "kind": "build", "what": "nix build",
        "started": at(NOW - 400), "ended": at(NOW - 100),
    });
    let outcomes = [
        outcome("build", "id-gone", "nix flake check", 300, 10),
        outcome("build", "id-gone", "nix flake check", 300, 3700),
        unnamed.to_string(),
        // Listed with no address, so known by none.
        outcome("build", "id-bare", "cargo test", 300, 20),
    ];
    let bare = json!({"Ok": {"Sessions": [{"id": "id-bare", "address": ""}]}});
    let sessions = [
        ("home".to_owned(), "not json".to_owned()),
        ("work".to_owned(), bare.to_string()),
    ];
    let read = heavy(Some(&outcomes.join("\n")), &sessions, NOW, "ORCH");
    assert_eq!(
        read.behind,
        [
            "a session known by no address, id-gone, ran nix flake check for 5 min · ORCH",
            "a session the record doesn't name ran nix build for 5 min · ORCH",
            "a session known by no address, id-bare, ran cargo test for 5 min · ORCH",
        ],
        "a run of a session with no address wasn't laid to the orchestrator, or was said to repeat"
    );
}

#[test]
fn a_step_is_said_on_one_line_cut_short() {
    let long = format!("nix\tbuild\n- BBBBBB ran  {} · BBBBBB", "x".repeat(80));
    let read = read(
        &[
            outcome("build", "id-a", &long, 60, 10),
            outcome("build", "id-a", " \n ", 60, 20),
        ],
        &[("id-a", "AAAAAA")],
    );
    assert_eq!(
        read.behind,
        [
            format!(
                "AAAAAA ran nix build - BBBBBB ran {}… for 1 min · AAAAAA",
                "x".repeat(37)
            ),
            "AAAAAA ran a step the record doesn't name for 1 min · AAAAAA".to_owned(),
        ],
        "a step's words started a line of their own, named another owner, or ran long"
    );
}

#[test]
fn a_record_unread_is_unjudged_and_one_holding_no_run_is_none() {
    let unread = heavy(None, &listed(&[]), NOW, "ORCH");
    assert_eq!(
        (unread.now.to_string(), unread.target),
        ("0".to_owned(), None),
        "a record unread was judged as holding no run"
    );
    assert!(
        unread
            .says
            .ends_with("started outside it (its record unread)"),
        "a record unread wasn't said: {}",
        unread.says
    );
    let quiet = heavy(Some("not json\n"), &listed(&[]), NOW, "ORCH");
    assert_eq!(
        (quiet.now.to_string(), quiet.target, quiet.behind.len()),
        ("0".to_owned(), Some(0.0), 0),
        "a record holding no heavy run wasn't judged in"
    );
}
