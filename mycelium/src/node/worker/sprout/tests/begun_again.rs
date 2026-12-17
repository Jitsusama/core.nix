//! A lane's end asked by a cell its own node began again.
//!
//! A cell sprouts a lane from the hold it runs in, and the book of
//! starts keeps that hold as the one the lane was sprouted from. A
//! hold lasts no longer than its program: once the node has begun the
//! cell's session again, as a regrow asks or after a boot, the cell
//! asks from another hold and the book still names the first. These
//! hold the node to ending the lane for it all the same, by what the
//! node alone keeps: that the first hold lies no more, what it wrote
//! of the session that hold held last, and its book's word that the
//! hold asked from is its own return of that very session. And to
//! refusing, in the words every hold that is no such start is
//! refused in, each hold that lacks one of the three.
//!
//! A node that starts again begins every session it kept again, the
//! lane's as the cell's, so the lane stands in a hold the book keeps
//! as sprouted from none. The last case holds the node to the same
//! three of the lane: the hold asked is its own return of the session
//! that the hold the cell sprouted held last.

use std::os::unix::fs::DirBuilderExt as _;

use super::beside::{a_machine, skiff_beside_machines, sprouts};
use super::ended::asks_socket;
use super::ends_with::goes_unasked;
use super::regrows::{
    asks_from_the_hold_beside, hangs_up, its_presence, keeps_its_line, looks_after,
    regrown_once_present,
};
use super::*;
use crate::hold::end::Asker;
use crate::node::Shared;
use crate::node::tests::{LetGo, P4343, holds_for_real};

/// The program of the hold a case has `01a1` begun again in, where
/// the case holds it itself.
const P6161: u32 = crate::stand_in::pid(6161).cast_unsigned();

/// Keeps in `machine`'s book a start 4UHC5Q asked `ago` minutes back,
/// in the agent fence, that went ahead and landed here as the hold
/// `held`, saying `more` of it.
fn booked(machine: &Shared<Memory>, held: &str, ago: i64, more: &Value) {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(ago);
    let mut line = json!({"at": at.as_millisecond(), "by": {"Agent": "fence"},
                          "started_by": "4UHC5Q"});
    for (key, value) in more.as_object().into_iter().flatten() {
        line[key] = value.clone();
    }
    let kept: crate::node::starts::Kept =
        serde_json::from_value(line).expect("a start as the book keeps it");
    let admitted = machine.starts.admit(kept).expect("it may start");
    let landed = Ok(("skiff".to_owned(), held.to_owned()));
    machine.starts.keep(admitted, landed, 0);
}

/// Keeps in `machine`'s book the start by which its node itself
/// brought the session `session` back in the hold `held`, `ago`
/// minutes back, as the node books its own begin of a session whose
/// line kept no starter.
fn returned(machine: &Shared<Memory>, held: &str, ago: i64, session: &str) {
    let own = json!({"resumes": session, "left_with_no_starter": session});
    booked(machine, held, ago, &own);
}

/// Lays in `dir`, beside the lines of skiff's holds, that the hold
/// `5e551011` held `session`, as its node writes it before it takes
/// that hold's line away.
fn kept_back(dir: &Path, session: &str) {
    kept_of(dir, "5e551011", session);
}

/// Lays in `dir`, beside the lines of skiff's holds, that the hold
/// `id` held `session`, as [`kept_back`] lays it of the cell's own.
fn kept_of(dir: &Path, id: &str, session: &str) {
    let folder = dir.join("comes-back");
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)
        .expect("the folder its lines are kept in");
    let said = json!({"session": session, "when": jiff::Timestamp::now().to_string()});
    fs::write(folder.join(format!("{id}.back")), said.to_string()).expect("what a node kept");
}

/// Has the session `01a1`, answering to `4UHC5Q`, stand on `machine`
/// in the hold whose program is `program`, and this process run below
/// that program, as the stand-in for `/proc` in `dir` says from here
/// on.
fn stands_below(machine: &Shared<Memory>, dir: &Path, program: u32) {
    let own = dir.join("proc").join(std::process::id().to_string());
    fs::write(own.join("status"), format!("Name:\tpi\nPPid:\t{program}\n"))
        .expect("its status is written");
    let mut says = its_presence();
    says["owner"] = json!({"pid": program});
    machine.store.start_here("01a1", says, true);
    machine.read_sessions();
}

/// What 4UHC5Q, asking from the hold `b0b0d1ce`, is refused of the
/// lane `held`: the words of every hold that is no start of its own.
fn no_lane_of_its(held: &str) -> Value {
    json!({"Err": format!(
        "this node's book names no lane held as {held}, here or on a room beside skiff, \
         that 4UHC5Q sprouted from b0b0d1ce, so nothing is ended: a cell ends a lane it \
         sprouted from the hold it still runs in with `mycelium holds <id> end`, the id \
         its sprout was answered; any other hold isn't this cell's to end: tell your \
         orchestrator, as a finding"
    )})
}

/// Each end the stand-in for a machine beside was asked, in order.
fn asked_of(ends: &Mutex<Vec<(String, Asker)>>) -> Vec<(String, Asker)> {
    ends.lock().expect("what it was asked").clone()
}

/// What skiff's worker socket answers this process's end of `held`.
async fn ends(machine: &Shared<Memory>, held: &str) -> Value {
    asks_socket(machine, &json!({"EndStarted": {"held": held}})).await
}

// On a cloud machine whose node had begun a cell's session again, the
// node told that cell a lane it sprouted had sat idle and to end it
// with `mycelium holds <id> end`, and that ask was refused: the book
// kept the lane as sprouted from the hold the session stood in
// before, and the cell asked from the one it came back in. So the
// lane stood on a machine that costs money and no cell could end it.
// The node itself regrows the session here, through its own socket,
// and the cell ends the lane from the hold the regrow began.
#[tokio::test]
async fn a_cell_its_node_regrew_ends_the_lane_it_sprouted_from_the_hold_it_stood_in_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, given, _) = a_machine(dir.path(), "skiff");
    let (holder, program) = holds_for_real(&machine.held, "c1c1c1c1");
    let _let_go = LetGo(vec![holder, program]);
    booked(
        &machine,
        "c1c1c1c1",
        30,
        &json!({"sprouted_from": "5e551011"}),
    );
    keeps_its_line(&mut machine, dir.path());
    hangs_up(&machine);
    asks_from_the_hold_beside(dir.path());
    looks_after(&machine, 46).await;
    let regrew = regrown_once_present(&machine, &given).await;
    assert_eq!(
        regrew["Ok"]["Regrew"]["ended"],
        json!("5e551011"),
        "the node regrows its session, ending the hold it sprouted the lane from: {regrew}"
    );
    let began = regrew["Ok"]["Regrew"]["started"]["held"]
        .as_str()
        .expect("the hold its regrow began")
        .to_owned();
    // Its pi stands in the hold the regrow began, as a holder keeps
    // one, and the node looks, as it does each minute.
    let keeps: crate::hold::Held = serde_json::from_value(json!({
        "id": began, "command": ["pi", "--session", "01a1"], "folder": dir.path(),
        "holder": std::process::id(), "pid": P6161, "parked": false,
        "since": jiff::Timestamp::now().to_string(),
    }))
    .expect("a hold's record");
    let record = serde_json::to_vec(&keeps).expect("a record");
    fs::write(machine.held.join(format!("{began}.json")), record).expect("its record is laid");
    fs::write(machine.held.join(format!("{began}.sock")), "").expect("its socket stands");
    stands_below(&machine, dir.path(), P6161);
    let sessions = machine.lock().state.sessions();
    machine.keep_holds(&sessions, jiff::Timestamp::now());

    let ended = ends(&machine, "c1c1c1c1").await;

    assert_eq!(
        ended,
        json!({"Ok": {"Ended": {"machine": "skiff", "held": "c1c1c1c1", "ending": "gently"}}}),
        "the cell ends the lane it sprouted before its node regrew it, asking from {began}"
    );
    assert!(
        !machine.held.join("c1c1c1c1.json").exists(),
        "and the lane is held no more"
    );
}

// What lets a cell in a new hold end its earlier lane is what the
// node alone keeps of both holds, and never the cell's address, which
// its session says of itself. So each hold that lacks one of the
// three is refused as any hold that is no start of the cell's is: one
// the book keeps no start of, as a hand's is; one a cell's own start
// began on that session; the node's own return of another session; a
// first hold the node kept as holding another session, or kept
// nothing of; and a first hold that lies here still. With all three
// the lane beside is asked to end for the cell, whether the session's
// line kept no starter of it or one.
#[tokio::test]
async fn a_cell_in_a_new_hold_ends_its_earlier_lane_only_by_what_its_node_keeps_of_both_holds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, _given, _book) = skiff_beside_machines(dir.path());
    machine.carries = dir.path().join("carries.jsonl");
    let tern = machine.asks.ending_as("tern", "7e7e7e7e", None);
    let wren = machine.asks.ending_as("wren", "3e3e3e3e", None);
    for on in ["tern", "wren"] {
        let asked = json!({"words": ["Look"], "on": on, "zone": "areas/rows"});
        sprouts(&machine, asked).await.expect("it sprouts beside");
    }
    let first = fs::read(machine.held.join("5e551011.json")).expect("its first hold's record");

    // Its first hold is gone and its session stands in another.
    goes_unasked(&machine, "5e551011");
    asks_from_the_hold_beside(dir.path());
    stands_below(&machine, dir.path(), P4343);
    kept_back(dir.path(), "01a1");
    assert_eq!(
        ends(&machine, "7e7e7e7e").await,
        no_lane_of_its("7e7e7e7e"),
        "from a hold the book keeps no start of"
    );
    booked(&machine, "b0b0d1ce", 20, &json!({"resumes": "01a1"}));
    assert_eq!(
        ends(&machine, "7e7e7e7e").await,
        no_lane_of_its("7e7e7e7e"),
        "from a hold a cell's own start began on its session"
    );
    returned(&machine, "b0b0d1ce", 10, "0ther1");
    assert_eq!(
        ends(&machine, "7e7e7e7e").await,
        no_lane_of_its("7e7e7e7e"),
        "from a hold the node began another session again in"
    );
    returned(&machine, "b0b0d1ce", 0, "01a1");
    kept_back(dir.path(), "0ther1");
    assert_eq!(
        ends(&machine, "7e7e7e7e").await,
        no_lane_of_its("7e7e7e7e"),
        "where the node kept its first hold as holding another session"
    );
    fs::remove_file(dir.path().join("comes-back").join("5e551011.back")).expect("it is unkept");
    assert_eq!(
        ends(&machine, "7e7e7e7e").await,
        no_lane_of_its("7e7e7e7e"),
        "where the node kept nothing of its first hold"
    );
    kept_back(dir.path(), "01a1");
    fs::write(machine.held.join("5e551011.json"), first).expect("its first hold lies again");
    assert_eq!(
        ends(&machine, "7e7e7e7e").await,
        no_lane_of_its("7e7e7e7e"),
        "where a hold lies here still as its first"
    );
    assert_eq!(asked_of(&tern), Vec::new(), "and tern is asked nothing");

    fs::remove_file(machine.held.join("5e551011.json")).expect("its first hold is gone");
    assert_eq!(
        ends(&machine, "7e7e7e7e").await,
        json!({"Ok": {"Ended": {"machine": "tern", "held": "7e7e7e7e", "ending": "gently"}}}),
        "with all three, the lane it sprouted from its first hold is ended for it"
    );
    assert_eq!(
        asked_of(&tern),
        vec![("7e7e7e7e".to_owned(), Asker::Starter("4UHC5Q".to_owned()))],
        "asked of tern for that cell, as its start's starter"
    );

    // A session that had a starter comes back with it, and its line
    // in the book says that in place of the session it left with.
    let with_starter = json!({"resumes": "01a1", "left_started_by": "KESTRL"});
    booked(&machine, "b0b0d1ce", 0, &with_starter);
    let ended = ends(&machine, "3e3e3e3e").await;
    assert_eq!(
        ended["Ok"]["Ended"]["held"], "3e3e3e3e",
        "the node's return of a session that had a starter is its own as well: {ended}"
    );
    assert_eq!(asked_of(&wren).len(), 1, "asked of wren once");
}

// On that cloud machine the node had started again, and begun again
// every session it kept: the cell's, and the lane's too. So the hold
// the node told the cell to end was the one the lane came back in,
// which the book keeps as sprouted from no hold, and the end was
// refused though the cell asked from the hold its own session came
// back in. The lane is still the cell's by the same three things the
// node alone keeps, said of the lane: the hold it sprouted lies no
// more, the node kept that hold as holding the lane's session, and
// the book keeps the hold asked as the node's own return of that
// session, with the cell its starter still. Each hold that lacks one
// is refused as any hold that is no start of the cell's is.
#[tokio::test]
async fn a_cell_ends_the_lane_its_node_began_again_as_it_began_the_cell() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut machine, _given, _) = a_machine(dir.path(), "skiff");
    machine.carries = dir.path().join("carries.jsonl");
    // The cell sprouted the lane from its first hold, as c1c1c1c1.
    let sprouted = json!({"sprouted_from": "5e551011"});
    booked(&machine, "c1c1c1c1", 30, &sprouted);
    // Both holds are gone. The cell's session stands in another, the
    // node's own return of it, and the lane's is held as d2d2d2d2.
    goes_unasked(&machine, "5e551011");
    asks_from_the_hold_beside(dir.path());
    stands_below(&machine, dir.path(), P4343);
    kept_back(dir.path(), "01a1");
    returned(&machine, "b0b0d1ce", 25, "01a1");
    let (holder, program) = holds_for_real(&machine.held, "d2d2d2d2");
    let _let_go = LetGo(vec![holder, program]);
    kept_of(dir.path(), "c1c1c1c1", "1a4e");
    assert_eq!(
        ends(&machine, "d2d2d2d2").await,
        no_lane_of_its("d2d2d2d2"),
        "a hold the book keeps no start of, as a hand's is"
    );
    booked(&machine, "d2d2d2d2", 20, &json!({"resumes": "1a4e"}));
    assert_eq!(
        ends(&machine, "d2d2d2d2").await,
        no_lane_of_its("d2d2d2d2"),
        "a hold a cell's own start began on the lane's session"
    );
    let others = json!({"resumes": "1a4e", "left_started_by": "KESTRL"});
    booked(&machine, "d2d2d2d2", 15, &others);
    assert_eq!(
        ends(&machine, "d2d2d2d2").await,
        no_lane_of_its("d2d2d2d2"),
        "the node's return of a session another cell started"
    );
    let its = json!({"resumes": "1a4e", "left_started_by": "4UHC5Q"});
    booked(&machine, "d2d2d2d2", 10, &its);
    kept_of(dir.path(), "c1c1c1c1", "0ther1");
    assert_eq!(
        ends(&machine, "d2d2d2d2").await,
        no_lane_of_its("d2d2d2d2"),
        "where the node kept the hold it sprouted as holding another session"
    );
    fs::remove_file(dir.path().join("comes-back").join("c1c1c1c1.back")).expect("it is unkept");
    assert_eq!(
        ends(&machine, "d2d2d2d2").await,
        no_lane_of_its("d2d2d2d2"),
        "where the node kept nothing of the hold it sprouted"
    );
    kept_of(dir.path(), "c1c1c1c1", "1a4e");
    fs::write(machine.held.join("c1c1c1c1.sock"), "").expect("its socket stands");
    assert_eq!(
        ends(&machine, "d2d2d2d2").await,
        no_lane_of_its("d2d2d2d2"),
        "where a hold lies here still as the one it sprouted"
    );
    assert!(
        machine.held.join("d2d2d2d2.json").exists(),
        "and the lane is held through each"
    );

    fs::remove_file(machine.held.join("c1c1c1c1.sock")).expect("that hold is gone");
    let ended = ends(&machine, "d2d2d2d2").await;

    assert_eq!(
        ended,
        json!({"Ok": {"Ended": {"machine": "skiff", "held": "d2d2d2d2", "ending": "gently"}}}),
        "with all three of the lane and of the cell, the lane is ended for it"
    );
    assert!(
        !machine.held.join("d2d2d2d2.json").exists(),
        "and the lane is held no more"
    );
}
