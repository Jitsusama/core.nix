//! Who a machine says started a lane a worker beside relayed to it:
//! the cell its book's line keeps as asking, said in its listing and
//! to its links where a key proved the relay, and weighed by nothing.

use super::beside::a_machine;
use super::counted::{newest_booked, sent_to_tern};
use super::relayed_asker::{SKIFFS_CELL, ends_and_shows};
use super::*;
use crate::node::starts::Kept;

/// The hold tern's own session runs in, as [`a_machine`] makes it.
const HELD: &str = "5e551011";

/// The session of the lane stood in that hold, and its address.
const LANE: (&str, &str) = ("01b2", "LANE01");

/// Tern, made in `far`, once skiff relayed `start` to it as `proven`
/// says, asked by that link's own end, with the session the start
/// says asked it listed on skiff: the line the relay left in tern's
/// book, as `kept` leaves it, is kept as the start of [`HELD`], and
/// the lane's session stands there, in that hold.
async fn tern_taking(
    far: &Path,
    start: &Start,
    proven: bool,
    kept: impl FnOnce(&mut Kept),
) -> Shared<Memory> {
    let (mut tern, _given, _cut) = a_machine(far, "tern");
    ends_and_shows(&mut tern, far, start);
    // It names a folder, so held strict it may still begin.
    let folder = far.join("worker").join("src");
    fs::create_dir_all(&folder).expect("a folder of the sessions'");
    let named = Start {
        folder: Some(folder),
        ..start.clone()
    };
    let began = tern.relayed_over("skiff", named, proven).await;
    assert!(
        matches!(began, Ok(Response::Started(_))),
        "wanted skiff's lane begun on tern: {began:?}"
    );
    let mut line: Kept = serde_json::from_value(newest_booked(far)).expect("a line of the book's");
    kept(&mut line);
    let admitted = tern.starts.admit(line).expect("it may start");
    tern.starts
        .keep(admitted, Ok(("tern".to_owned(), HELD.to_owned())), 0);
    let mut standing = presence(LANE.0, LANE.1);
    standing["owner"] = json!({"pid": P4242});
    tern.store.start_here(LANE.0, standing, true);
    tern.read_sessions();
    tern
}

/// Who `tern` says started the lane in [`HELD`]: as its listing names
/// the lane's session, and as it answers a link's end that asks.
fn said_started(tern: &Shared<Memory>) -> (Option<String>, Value) {
    let sessions = tern.lock().state.sessions();
    let lane = sessions.iter().find(|one| one.id == LANE.0);
    let lane = lane.expect("the lane's session is listed");
    assert_eq!(
        (lane.machine.as_str(), lane.held.as_deref()),
        ("tern", Some(HELD)),
        "wanted the lane's session listed in the relay's hold"
    );
    let answered = tern.started_by(vec![HELD.to_owned()]);
    (
        lane.started_by.clone(),
        serde_json::to_value(answered).expect("an answer"),
    )
}

// A cell that sprouts a lane on a worker beside its own is named its
// starter by its own machine's book alone. The machine the lane began
// on counted it toward no cell, so its listing and its links said
// nobody started it, and every machine but the asker's read the lane
// as nobody's. That machine's line keeps the cell its sibling's node
// proved asked, so it says that cell: in its listing and to a link's
// end that asks. Nothing weighs the word: the book names no starter
// of the hold, so no end, no reopening and no limit goes by it.
#[tokio::test]
async fn a_machine_says_the_cell_a_worker_beside_relayed_a_lane_for_as_its_starter() {
    let start = sent_to_tern().await;
    let far = tempfile::tempdir().expect("a temporary folder");

    let tern = tern_taking(far.path(), &start, true, |_| {}).await;

    let (listed, answered) = said_started(&tern);
    assert_eq!(
        listed.as_deref(),
        Some(SKIFFS_CELL),
        "wanted the lane listed as started by the cell skiff's node said asked"
    );
    assert_eq!(
        answered,
        json!({"StartedBy": {HELD: SKIFFS_CELL}}),
        "wanted a link's end answered that cell as the hold's starter"
    );
    assert_eq!(
        tern.starts.starters().of("tern", HELD),
        None,
        "wanted the book to name no starter of it, so nothing weighs the word"
    );
}

/// How many findings of idle lanes `tern` has said.
fn told_idle(tern: &Shared<Memory>) -> usize {
    let store = &tern.store;
    let said = store.message_ids(0);
    let said = said.iter().filter_map(|id| store.message(id));
    said.filter_map(|body| crate::mesh::message(&body))
        .filter(|told| told.text.contains("sat idle"))
        .count()
}

// The cell a machine says started a relayed lane may come to run on
// that machine itself, carried there since it asked. The machine
// then told it the lane sat idle and to end it by its hold, an end
// its book refuses, since the book names no starter of that hold:
// the notice read the starter the listing says. A cell is told of
// an idle lane by the starter the book counted, so a cell that is
// only said its starter is told of none.
#[tokio::test]
async fn a_cell_only_said_a_relayed_lanes_starter_is_told_nothing_of_its_idling() {
    let start = sent_to_tern().await;
    let far = tempfile::tempdir().expect("a temporary folder");
    let tern = tern_taking(far.path(), &start, true, |_| {}).await;
    // The cell runs on tern now, and the lane has sat idle 45 minutes.
    let now = jiff::Timestamp::now();
    let mut cell = presence("0ce1", SKIFFS_CELL);
    cell["at"] = json!(now.to_string());
    cell["state"] = json!("listening");
    tern.store.start_here("0ce1", cell, true);
    let ended = now - jiff::SignedDuration::from_mins(45);
    let mut idle = presence(LANE.0, LANE.1);
    idle["owner"] = json!({"pid": P4242});
    idle["at"] = json!(now.to_string());
    idle["state"] = json!("idle");
    idle["usage"] = json!({"turns": {"last": {"at": ended.to_string()}}});
    tern.store.start_here(LANE.0, idle, true);
    tern.read_sessions();

    tern.tell_idle();

    assert_eq!(
        said_started(&tern).0.as_deref(),
        Some(SKIFFS_CELL),
        "wanted the idle lane still listed as started by the cell that asked"
    );
    assert_eq!(
        told_idle(&tern),
        0,
        "wanted that cell, which the book names no starter, told nothing of the lane"
    );
}

// What a machine says of who started a relayed lane gives that cell
// nothing it lacked. Its book reads the cell as starting nothing
// here, which is what an end asked at its socket goes by, and a
// node other than the one that relayed the start is refused the
// lane's end for that cell, as it is for any.
#[tokio::test]
async fn a_cell_only_said_a_relayed_lanes_starter_is_granted_no_end_by_it() {
    let start = sent_to_tern().await;
    let far = tempfile::tempdir().expect("a temporary folder");
    let tern = tern_taking(far.path(), &start, true, |_| {}).await;

    let sessions = tern.lock().state.sessions();
    assert!(
        !tern.started_here(HELD, SKIFFS_CELL, &sessions),
        "wanted tern's book to read the cell as starting nothing here"
    );
    let mut wrens = tern.clone();
    wrens.vouched = Some(Arc::new(Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    let ended = wrens.end_start(HELD, "wren", SKIFFS_CELL).await;
    let refused = ended.expect_err("wanted wren's node refused the end of skiff's relay");
    assert!(
        refused.contains("relayed from wren"),
        "wanted it refused as no start wren relayed: {refused}"
    );
}

/// A relay whose lane is said no starter: what it is, whether a key
/// proved it, and how its line is left.
type Unsaid = (&'static str, bool, fn(&mut Kept));

/// A line as the relay left it.
fn as_left(_: &mut Kept) {}

/// `line`, saying no key proved its relay.
fn unproven(line: &mut Kept) {
    line.relay_proven = false;
}

/// `line`, saying its start brought the lane's session back.
fn bringing_back(line: &mut Kept) {
    line.resumes = Some(LANE.0.to_owned());
}

/// `line`, shaped as the arrival of a carried session.
fn arriving(line: &mut Kept) {
    line.arrives = true;
}

// The cell a line keeps as asking is said its hold's starter only
// where the line holds that word proven and its start began new
// work. A relay no key proved keeps nothing of who asked, a line
// that says its relay unproven names a cell no machine vouched for,
// and a start that brought a session back or in asked for no cell,
// whoever its line names. Of each the machine says no starter.
#[tokio::test]
async fn a_machine_says_no_starter_of_a_relay_unproven_or_one_that_began_no_new_work() {
    let start = sent_to_tern().await;
    let cases: [Unsaid; 4] = [
        ("a relay no key proved", false, as_left),
        ("a line that says its relay unproven", true, unproven),
        ("a line that brings a session back", true, bringing_back),
        ("a line shaped as a carry's arrival", true, arriving),
    ];
    for (which, proven, kept) in cases {
        let far = tempfile::tempdir().expect("a temporary folder");

        let tern = tern_taking(far.path(), &start, proven, kept).await;

        assert_eq!(
            said_started(&tern),
            (None, json!({"StartedBy": {}})),
            "{which}: wanted no starter said of the lane's hold"
        );
    }
}
