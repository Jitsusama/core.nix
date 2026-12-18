//! A cell parked through its node's worker socket, each a case of
//! `super`: one whose session runs as an account of its own, so the
//! node reads none of the harness's park markers and knows the park
//! only by its own marks beside the hold.

use super::parked::an_unfenced_cell;
use super::*;

/// The hold the cell runs in.
const HOLD: &str = "5e551011";

/// Has a holder, this process, hold [`HOLD`] in `held` with its
/// program running or `parked`: its record and its socket.
fn holds(held: &Path, parked: bool) {
    fs::create_dir_all(held).expect("the holds' folder is made");
    let record = json!({
        "id": HOLD, "command": ["pi"], "folder": "/",
        "holder": std::process::id(), "pid": if parked { 0 } else { 4242 },
        "parked": parked, "since": "2026-12-18T07:00:00Z",
    });
    fs::write(held.join(format!("{HOLD}.json")), record.to_string()).expect("its record");
    fs::write(crate::hold::socket(held, HOLD), "").expect("its socket");
}

/// The presence of CCCCCC as it says its park in [`HOLD`] of `held`,
/// sensing `said`: parked, and the hold's wake file named by the
/// node as what wakes it.
fn says_its_park(held: &Path, owner: (i32, u64), said: &[&str]) -> Value {
    let mut body = presence("CCCCCC", Some(owner), said);
    body["owner"]["host"] = json!("work-background");
    body["fence"] = json!("none");
    body["state"] = json!("parked");
    body["wake"] = json!(crate::hold::wake(held, HOLD));
    body
}

// On a worker machine a cell parks by asking its node to mark its
// hold, and only then says it parked and quits; the node marks which
// presence it keeps only once the connection closes. A gathering
// between the two found no park of the cell's and let its senses go,
// and from then on it was one that sensed nothing, so nothing it
// sensed woke it again: the node said none of its units was wanted.
#[tokio::test]
async fn a_cell_parking_through_its_node_keeps_its_senses_until_it_is_woken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its real path");
    let dir = dir.as_path();
    let (mut shared, open, both) = an_unfenced_cell_in_a_hold(dir).await;
    let held = shared.held.clone();
    let said = both.each_ref().map(String::as_str);
    let wanted = [format!("wanted:{SKIFF}/3"), format!("wanted:{TERN}/12")];

    let saying = says_its_park(&held, (70, 700), &said);
    fs::write(crate::hold::parked(&held, HOLD), "").expect("the node marks the park asked");
    shared.store.start_here("cccccc", saying.clone(), true);
    shared.gather_senses_once(&open).await;
    assert_eq!(
        covered(&shared.sensing),
        wanted,
        "said parked, its hold marked to park, it senses what it did before it quits"
    );

    holds(&held, true);
    let wake = crate::hold::wake(&held, HOLD);
    fs::write(wake.with_extension("kept"), "cccccc").expect("the node marks what it kept");
    shared.store.start_here("cccccc", saying, false);
    shared.gather_senses_once(&open).await;
    assert_eq!(
        covered(&shared.sensing),
        wanted,
        "parked, its presence kept for its hold, it senses all it did while it ran"
    );

    shared.held = dir.join("no-holds");
    shared.gather_senses_once(&open).await;
    assert_eq!(
        covered(&shared.sensing),
        [""; 0],
        "once its hold is gone, nothing it said stands"
    );
}

/// [`an_unfenced_cell`], its cell running in [`HOLD`] of the node's
/// folder of holds under `dir`.
async fn an_unfenced_cell_in_a_hold(dir: &Path) -> (Shared<Memory>, Open, [String; 2]) {
    let (mut shared, open, both) = an_unfenced_cell(dir).await;
    shared.held = dir.join("held");
    holds(&shared.held, false);
    (shared, open, both)
}
