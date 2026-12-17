//! What the session of a lane a worker beside relayed is told of
//! who asked it, from that machine's sprout to this one's answer:
//! the cell whose session asked and the machine whose node said so,
//! of a lane its asker named this machine for, and of one begun for
//! a cell's need, which names no machine and is placed here.

use super::beside::{a_machine, skiff_beside_machines, sprouts};
use super::counted::{newest_booked, sent_to_tern};
use super::placed::{asked_beside, at_home_and_full};
use super::relayed_asker::{SKIFFS_CELL, ends_and_shows};
use super::*;
use crate::node::starts::Kept;

/// What a need's own harness has its session sprout: the words a
/// cell begun for a need no live cell holds is told, as they open.
const A_NEEDS_WORDS: &str = "A need no live cell holds started this session (need \
                             4UHC5Q/k3strl01.0a0a0a0a0a0a), with nobody's word: 4UHC5Q put it to \
                             the network at 2026-11-24T07:00:00Z, as a question, and no cell its \
                             node lists works on any word of what it is about.";

/// What the session of the lane `start` begins on the worker `name`,
/// made in `far`, is answered when it asks who started its hold.
/// Skiff relays `start` there over a link its key proved, asked by
/// that link's own end, and the machine lists the session the start
/// says asked it as present on skiff. The lane's session asks from
/// the hold this process runs below, so the line the relay left in
/// the book is kept as that hold's start, whole.
async fn told_on(far: &Path, name: &str, start: &Start) -> Value {
    let (mut taking, _given, _cut) = a_machine(far, name);
    ends_and_shows(&mut taking, far, start);
    // It names a folder, so held strict it may still begin.
    let folder = far.join("worker").join("src");
    fs::create_dir_all(&folder).expect("a folder of the sessions'");
    let named = Start {
        folder: Some(folder),
        ..start.clone()
    };
    let began = taking.relayed_over("skiff", named, true).await;
    assert!(
        matches!(began, Ok(Response::Started(_))),
        "wanted skiff's lane begun on {name}: {began:?}"
    );
    let line: Kept = serde_json::from_value(newest_booked(far)).expect("a line of the book's");
    let admitted = taking.starts.admit(line).expect("it may start");
    let landed = Ok((name.to_owned(), "5e551011".to_owned()));
    taking.starts.keep(admitted, landed, 0);
    let pid = i32::try_from(std::process::id()).expect("a process id");
    let client = (pid, crate::node::started_at(Some(pid), &taking.processes));
    serde_json::to_value(own::started(&taking, client)).expect("an answer")
}

/// Asks that `answer`, what a lane's session was told of who started
/// its hold, names skiff's cell as asking the start skiff relayed,
/// of the `words` skiff's node hashed, and nobody else: `by` as this
/// machine counted it, toward no cell; `asked` that cell, when this
/// machine counted the start, those words and that skiff said so,
/// and no other key; and nothing of the asking hold.
fn names_skiffs_cell(answer: &Value, words: Option<&str>) {
    let own = &answer["Ok"]["StartedOwn"];
    assert_eq!(
        (&own["by"], &own["relayed_from"]),
        (&json!("unknown"), &json!("skiff")),
        "wanted a relay from skiff counted toward no cell here: {answer}"
    );
    let asked = json!({
        "by": {"cell": SKIFFS_CELL},
        "at": own["at"],
        "words": words,
        "from": "skiff",
    });
    assert_eq!(
        own["asked"], asked,
        "wanted the cell skiff's node proved asked, never the person, and that skiff said so: \
         {answer}"
    );
    assert!(
        own["at"].as_i64().is_some_and(|at| at > 0) && words.is_some(),
        "wanted when this machine counted it and a hash of what it was handed: {answer}"
    );
    for key in ["asked_of", "typed", "behind"] {
        assert_eq!(
            own.get(key),
            None,
            "wanted no `{key}` of skiff's asking hold: {answer}"
        );
    }
}

// A session that sprouts a lane on a worker beside its own asks its
// node, which proves which session asks by the hold the kernel
// names and says that cell and that session in the start it relays.
// The lane's session, asking its own node who started it, was told
// `by` unknown and nothing more, so its harness could write no asker
// on its hypha. It is told the cell that asked, and that the machine
// beside said so.
#[tokio::test]
async fn the_session_of_a_lane_sprouted_from_a_worker_beside_is_told_which_cell_asked() {
    let start = sent_to_tern().await;
    let said = start.asked.clone().expect("skiff says who asked");
    let far = tempfile::tempdir().expect("a temporary folder");

    let answer = told_on(far.path(), "tern", &start).await;

    names_skiffs_cell(&answer, said.words.as_deref());
}

// A need no live cell holds starts a cell of its own with nobody's
// word: the asking session's harness sprouts it, naming no machine,
// and from a hold in its sessions' home on a full cloud machine the
// node places it on a worker beside. The cell so begun asked who
// started it and was told nobody, so its hypha named no asker and
// its end was the person's to hear of. It is told the cell whose
// need it was, and that the machine beside said so.
#[tokio::test]
async fn the_session_begun_for_a_cells_need_on_a_worker_beside_is_told_which_cell_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    at_home_and_full(&mut skiff, dir.path());
    let sprouted = match sprouts(&skiff, json!({"words": [A_NEEDS_WORDS]})).await {
        Ok(sprouted) => sprouted,
        Err(why) => panic!("a need's lane placed beside skiff begins there: {why}"),
    };
    let start = asked_beside(&sprouted, &tern, &wren);
    let said = start.asked.clone().expect("skiff says who asked");
    let told_first = start.command.join(" ");
    assert!(
        told_first.contains("A need no live cell holds started this session"),
        "wanted the need's own words handed to its lane: {told_first}"
    );
    let far = tempfile::tempdir().expect("a temporary folder");

    let answer = told_on(far.path(), &sprouted.machine, &start).await;

    names_skiffs_cell(&answer, said.words.as_deref());
}
