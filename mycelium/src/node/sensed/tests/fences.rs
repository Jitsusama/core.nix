//! An agents' machine's ask that says the fence each unit's cell runs in
//! there, as the end of a link to a machine this node made hands it: a unit
//! of a cell in an agent's fence or none is told where the table names it,
//! and one of a strict cell, or with no fence said, only where the table
//! opens it to every cell, as every unit was before a machine said any. One
//! of a source the node lists of itself, which no table names, is told
//! whatever its cell's fence. One its source says stays on this machine is
//! `fences/staying.rs`'s.

use super::machines::{OSPREY, SKIFF, asked_by_its_link};
use super::*;
use crate::wire::Request;

mod staying;

/// What `shared` answers wren asking of `units` of `source`, each
/// at the fence `fences` says, as the request's words carry them.
fn asks_of(shared: &Shared<Memory>, source: &str, units: &[&str], fences: &Value) -> Reply {
    let asked = json!({"RoomSenses": {"room": "wren", "source": source,
                                      "units": units, "fences": fences}});
    shared.answer(serde_json::from_value::<Request>(asked).expect("an ask reads"))
}

/// What `shared` answers wren asking of `units` of changes, each at
/// the fence `fences` says.
fn asks_fenced(shared: &Shared<Memory>, units: &[&str], fences: &Value) -> Reply {
    asks_of(shared, "changes", units, fences)
}

// A row of 10 December 2026: a room's cells were told only what home's
// table opens to every cell, however loosely they ran, since home saw
// no fence of theirs; so a cell with no fence on a room couldn't sense
// a repository the table opens to such cells alone.
#[tokio::test]
async fn a_unit_asked_at_the_fence_its_machines_cell_runs_in_is_judged_at_it() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    tray.stand(&one(&[SKIFF, OSPREY]), 1_000);
    let skiffs = json!({"unit": format!("{SKIFF}/3"), "fields": {"draft": "no"}});
    let ospreys = json!({"unit": format!("{OSPREY}/4"), "fields": {"draft": "no"}});
    assert_eq!(found(tray, &[skiffs, ospreys], 2).moved, 2, "both held");

    let answer = asks_fenced(&shared, &[SKIFF, OSPREY], &json!({SKIFF: "none"}));

    let Ok(Response::MachineSensed { lines, shut, .. }) = answer else {
        panic!("a room's ask is answered what it senses: {answer:?}");
    };
    assert_eq!(
        lines,
        [json!({"unit": format!("{SKIFF}/3"), "fields": {"draft": "no"}, "ends": false})],
        "skiff, open to cells with no fence, is told for a cell the room says runs in none"
    );
    assert_eq!(
        shut,
        [OSPREY],
        "osprey, open to an agent's fence, is shut where no fence is said for it"
    );
}

// A row of 11 December 2026: a lane on a room, in an agent's fence and
// lent the room's sign-in to the forge, wanted a change of a repository
// home's table opens to its unfenced cells alone. Its room's own table
// opened the repository to every cell there, and home refused it, as
// though a fence on a room reached what that fence reaches at home.
#[tokio::test]
async fn a_unit_home_reads_is_told_to_a_machines_cell_whatever_fence_it_runs_in() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    tray.stand(&one(&[SKIFF]), 1_000);
    let skiffs = json!({"unit": format!("{SKIFF}/3"), "fields": {"draft": "no"}});
    assert_eq!(found(tray, &[skiffs], 1).moved, 1, "skiff's is held");

    let answer = asks_fenced(&shared, &[SKIFF], &json!({SKIFF: "fence"}));

    let Ok(Response::MachineSensed { lines, shut, .. }) = answer else {
        panic!("a room's ask is answered what it senses: {answer:?}");
    };
    assert_eq!(
        (lines, shut),
        (
            vec![json!({"unit": format!("{SKIFF}/3"), "fields": {"draft": "no"}, "ends": false})],
            Vec::<String>::new()
        ),
        "skiff, open here to unfenced cells alone, is told for a room's fenced cell, \
         since what a fence reaches on a room is the room's own table's to say"
    );
}

// A cell that runs strictly fenced reads strangers' text, so home
// tells it no more on an agents' machine than it would here: only what its
// table opens to every cell, as before a machine said any fence.
#[tokio::test]
async fn a_unit_asked_for_a_machines_strict_cell_is_told_only_where_open_to_every_cell() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    tray.stand(&one(&[SKIFF, OSPREY]), 1_000);
    let skiffs = json!({"unit": format!("{SKIFF}/3"), "fields": {"draft": "no"}});
    let ospreys = json!({"unit": format!("{OSPREY}/4"), "fields": {"draft": "no"}});
    assert_eq!(found(tray, &[skiffs, ospreys], 2).moved, 2, "both held");

    let fences = json!({SKIFF: "strict", OSPREY: "strict"});
    let answer = asks_fenced(&shared, &[SKIFF, OSPREY], &fences);

    let Ok(Response::MachineSensed { lines, shut, .. }) = answer else {
        panic!("a room's ask is answered what it senses: {answer:?}");
    };
    assert_eq!(
        (lines, shut),
        (
            Vec::<Value>::new(),
            vec![OSPREY.to_owned(), SKIFF.to_owned()]
        ),
        "a cell that reads strangers' text is told no more on a room than here, so \
         what the table opens to looser cells alone is shut to it"
    );
}

/// A unit home's table names in no list, in these tests.
const KAYAK: &str = "changes/git.example/jsama/kayak";

// An agents' machine's word of a loose fence reaches only what home's table
// names: a unit it names nowhere is shut however loosely its cell runs.
#[tokio::test]
async fn a_unit_home_names_nowhere_is_shut_to_a_machines_cell_however_loose() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    for fence in ["fence", "none"] {
        let answer = asks_fenced(&shared, &[KAYAK], &json!({KAYAK: fence}));

        let Ok(Response::MachineSensed { lines, shut, .. }) = answer else {
            panic!("a room's ask is answered what it senses: {answer:?}");
        };
        assert_eq!(
            (lines, shut),
            (Vec::<Value>::new(), vec![KAYAK.to_owned()]),
            "kayak, in no list of the table, is shut to a cell said to run {fence}"
        );
    }
}

// A unit home's table opens to an agent's fence is told to an agents'
// machine's cell said to run in one, or in none.
#[tokio::test]
async fn a_unit_open_to_a_fence_is_told_to_a_machines_fenced_or_unfenced_cell() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    let tray = &shared.sensing.tray;
    tray.stand(&one(&[OSPREY]), 1_000);
    let ospreys = json!({"unit": format!("{OSPREY}/4"), "fields": {"draft": "no"}});
    assert_eq!(found(tray, &[ospreys], 1).moved, 1, "osprey's is held");
    // Each ask reads from the start of what is held, so the second
    // is told the line the first was told.
    for fence in ["fence", "none"] {
        let answer = asks_fenced(&shared, &[OSPREY], &json!({OSPREY: fence}));

        let Ok(Response::MachineSensed { lines, shut, .. }) = answer else {
            panic!("a room's ask is answered what it senses: {answer:?}");
        };
        let told = json!({"unit": format!("{OSPREY}/4"), "fields": {"draft": "no"}, "ends": false});
        assert_eq!(
            (lines, shut),
            (vec![told], Vec::<String>::new()),
            "osprey, open to an agent's fence, is told for a cell said to run {fence}"
        );
    }
}

/// Every machine the node of these tests lists, as a unit.
const LISTED: &str = "machines/skiff";

// A row of 18 December 2026: a session on a worker machine, in an agent's
// fence, sensed the machines its maker lists, to be told once one ran a
// newer build, and its maker said the unit shut to a cell so fenced, while
// a strict cell there was told. What a node lists of itself was open by
// the strictest fence's reading alone, which asks whose the source is; the
// looser one read the table's lists, which never name it.
#[tokio::test]
async fn what_home_lists_of_itself_is_told_to_a_machines_cell_whatever_fence_it_runs_in() {
    let dir = tempfile::tempdir().expect("a folder");
    let shared = asked_by_its_link(dir.path());
    for fence in ["fence", "none", "strict"] {
        let answer = asks_of(&shared, "machines", &[LISTED], &json!({LISTED: fence}));

        let Ok(Response::MachineSensed { shut, .. }) = answer else {
            panic!("a machine's ask is answered what it senses: {answer:?}");
        };
        assert_eq!(
            shut,
            Vec::<String>::new(),
            "the machines home lists, which no table names, are shut to no cell, and so to \
             none said to run {fence}"
        );
    }
    let wren = json!({"unit": format!("{LISTED}/wren"), "fields": {"reach": "ready"}});
    let now = jiff::Timestamp::now().as_millisecond();
    let said = (shared.sensing.tray).found("machines", std::slice::from_ref(&wren), now);
    assert_eq!(
        said.map(|found| found.moved),
        Ok(1),
        "a machine home lists is kept for the machine that asked of them"
    );

    let answer = asks_of(&shared, "machines", &[LISTED], &json!({LISTED: "fence"}));

    let Ok(Response::MachineSensed { lines, shut, .. }) = answer else {
        panic!("a machine's ask is answered what it senses: {answer:?}");
    };
    let told: Vec<(&Value, &Value)> = (lines.iter())
        .map(|line| (&line["unit"], &line["fields"]["reach"]))
        .collect();
    assert_eq!(
        (told, shut),
        (
            vec![(&json!(format!("{LISTED}/wren")), &json!("ready"))],
            Vec::<String>::new()
        ),
        "and a fenced cell's machine is told how that machine stands"
    );
}
