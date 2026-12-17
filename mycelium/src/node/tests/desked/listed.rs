//! The tests of which sessions a quest lists as its own, for a desk's
//! cell and for a claim alike: those its README lists as active, and
//! those a machine's own file beside it lists so,
//! `attachments/sessions-from-<machine>.json`, which a worker machine
//! writes in the README's place and which speaks only for a session
//! that runs on that machine.

use super::afar::asks_afar;
use super::*;

/// Writes what `machine` says of its own sessions of quest `id` beside
/// the quest's README, as `text`, and has the node read the quest
/// again.
fn says(stood: &Machine, id: &str, machine: &str, text: &str) {
    let folder = (stood.dir.path().join("quests").join(id)).join("attachments");
    fs::create_dir_all(&folder).expect("its folder");
    fs::write(folder.join(format!("sessions-from-{machine}.json")), text).expect("written");
    stood.reads(id);
}

/// A machine's file listing each of `sessions` by its id and status,
/// and naming `gone`, the sessions of the README's it took out.
fn listing(sessions: &[(&str, &str)], gone: &[&str]) -> String {
    let sessions: Vec<Value> = sessions
        .iter()
        .map(|(id, status)| serde_json::json!({"id": id, "cwd": "/work", "status": status}))
        .collect();
    serde_json::json!({"sessions": sessions, "gone": gone}).to_string()
}

/// One review asked of the person, which the desk's author wrote, fed
/// once by the desk's table; the lines the node then kept.
async fn fed_one(stood: &Machine) -> Vec<Line> {
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    stood.asked(&[("jsama/tern", 12, Some("osprey-dev"))], now);
    stood.feeds(&table, now).await;
    stood.lines()
}

// A worker machine writes no session into a README, which would leave
// its copy apart from the one the person's machine holds: it lists its
// sessions in a file of its own beside it. A node that read the README
// alone found a desk kept on one listing nobody (I7WA16, 16 December).
#[tokio::test]
async fn a_desks_cell_its_machines_own_file_lists_is_asked() {
    let stood = machine(
        &[(DESK, "work", &[], &[])],
        vec![on_quest("s-far", "DESK04", "osprey", "idle", DESK)],
    );
    says(
        &stood,
        DESK,
        "osprey",
        &listing(&[("s-far", "active")], &[]),
    );

    assert_eq!(
        fed_one(&stood).await,
        [asks_afar(unclaimed("jsama/tern#12"))],
        "a cell its README doesn't list and its machine's own file does is the desk's"
    );
}

#[tokio::test]
async fn a_cell_here_this_machines_own_file_lists_is_fed_its_claim_and_its_desk() {
    let stood = machine(
        &[
            (DESK, "work", &[], &[]),
            (OSPREY, "work", &["jsama/tern#12"], &[]),
        ],
        vec![
            on_quest("s-desk", "DESK01", "skiff", "idle", DESK),
            on_quest("s-claims", "OSPREY1", "skiff", "busy", OSPREY),
        ],
    );
    says(
        &stood,
        DESK,
        "skiff",
        &listing(&[("s-desk", "active")], &[]),
    );
    says(
        &stood,
        OSPREY,
        "skiff",
        &listing(&[("s-claims", "active")], &[]),
    );
    let table = stood.table(&desk_for("osprey-dev"));
    let now = jiff::Timestamp::now();
    let both = [
        ("jsama/tern", 12, Some("osprey-dev")),
        ("jsama/tern", 13, Some("osprey-dev")),
    ];
    stood.asked(&both, now);
    stood.feeds(&table, now).await;

    assert_eq!(
        stood.lines(),
        [
            line("github@skiff", "@OSPREY1", "fyi", claimed("jsama/tern#12")),
            line(
                "mycelium@skiff",
                "@DESK01",
                "question",
                unclaimed("jsama/tern#13"),
            ),
        ],
        "one list is read for a claim and for a desk: each cell is fed as one its README lists"
    );
}

#[tokio::test]
async fn only_a_sessions_own_machines_file_lists_it_and_only_as_active() {
    let stood = machine(
        &[(DESK, "work", &[], &[])],
        vec![
            on_quest("s-far", "DESK04", "osprey", "idle", DESK),
            // Listed by another machine's file than its own.
            on_quest("s-other", "DESK05", "osprey", "idle", DESK),
            // Listed by its machine's file as one that ended.
            on_quest("s-over", "DESK06", "osprey", "idle", DESK),
            // Its machine's file is no JSON.
            on_quest("s-tern", "DESK07", "tern", "idle", DESK),
        ],
    );
    says(
        &stood,
        DESK,
        "osprey",
        &listing(&[("s-far", "active"), ("s-over", "ended")], &[]),
    );
    says(
        &stood,
        DESK,
        "kestrel",
        &listing(&[("s-other", "active")], &[]),
    );
    says(&stood, DESK, "tern", "sessions:\n  - id: s-tern\n");

    assert_eq!(
        fed_one(&stood).await,
        [asks_afar(unclaimed("jsama/tern#12"))],
        "of the four, only the one its own machine's file lists as active is the desk's"
    );
}

#[tokio::test]
async fn a_readmes_session_its_machines_file_took_out_is_listed_no_more() {
    let stood = machine(
        &[(DESK, "work", &[], &["s-far", "s-stays"])],
        vec![
            on_quest("s-far", "DESK04", "osprey", "idle", DESK),
            on_quest("s-stays", "DESK05", "osprey", "idle", DESK),
        ],
    );
    says(&stood, DESK, "osprey", &listing(&[], &["s-far"]));
    // Another machine's file takes out none of this one's.
    says(&stood, DESK, "tern", &listing(&[], &["s-stays"]));

    assert_eq!(
        fed_one(&stood).await,
        [line(
            "mycelium@skiff",
            "@DESK05",
            "question",
            unclaimed("jsama/tern#12")
        )],
        "the one its machine took out is no cell of the desk, and the other still is"
    );
}

#[tokio::test]
async fn a_machines_file_past_its_bound_or_through_a_link_lists_nobody_and_the_bound_is_said_once()
{
    let stood = machine(
        &[(DESK, "work", &[], &[])],
        vec![
            on_quest("s-far", "DESK04", "osprey", "idle", DESK),
            on_quest("s-tern", "DESK07", "tern", "idle", DESK),
        ],
    );
    let long = listing(&[("s-far", "active")], &["x".repeat(70_000).as_str()]);
    says(&stood, DESK, "osprey", &long);
    let aside = stood.dir.path().join("aside.json");
    fs::write(&aside, listing(&[("s-tern", "active")], &[])).expect("written");
    let folder = (stood.dir.path().join("quests").join(DESK)).join("attachments");
    std::os::unix::fs::symlink(&aside, folder.join("sessions-from-tern.json")).expect("a link");
    for _ in 0..2 {
        stood.reads(DESK);
    }

    assert_eq!(
        fed_one(&stood).await,
        SILENT,
        "a file too long to be one, or read through a link, lists nobody"
    );
    let said = crate::lines::said_holding("sessions-from-osprey.json");
    assert_eq!(
        said.len(),
        1,
        "the file past its bound is said once, however often it is read: {said:?}"
    );
    assert!(
        said[0].contains(&long.len().to_string()),
        "and by its size: {said:?}"
    );
}
