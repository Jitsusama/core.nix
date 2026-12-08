//! What the record of every end a node keeps can't know, beside
//! the cases of [`super::every_end`]: a presence the store left out
//! of a reading, and a record that began past the clock. And where
//! a fault made by hand in that record lived through those cases: a
//! file that says no beginning, an ask before the node looked, a
//! session that runs again with nothing new said, a mark that can't
//! be read, a look that changes nothing, a session coming back
//! through a turn, and a node started over a line that left at the
//! last time there is.

use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};

use super::every_end::{began, ended, looks, session};
use super::told_lost::{ended_here, started};
use super::*;

/// A time `days` ago, as a line of the file says one.
fn seen(days: i64) -> String {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(24 * days);
    at.to_string()
}

/// Lays `lines` as the file of ends kept in `dir`.
fn laid(dir: &Path, lines: &[Value]) {
    let said: String = lines.iter().map(|line| line.to_string() + "\n").collect();
    fs::write(dir.join("ends-work.jsonl"), said).expect("the file");
}

// Our round on #1687 (F1, F7, F15, F22): the store knows nothing of
// a session in two ways. A reading that came up short blinds the
// record; one that left a presence file out, as a file it may not
// open, gave up on or found cut short, is whole all the same, and
// its session is in no list: its kept end passed for ended still.
#[tokio::test]
async fn no_end_is_told_while_a_presence_is_left_out_of_the_reading() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    session(&store, "0e52", false, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    assert_eq!(ended(&skiff), ["0e51", "0e52"], "both ended");

    store.give_up_presences(&["0e52"]);
    skiff.read_sessions();
    assert!(ended(&skiff).is_empty(), "none as it is asked");
    looks(&skiff);
    assert!(ended(&skiff).is_empty(), "nor once the node looked");

    store.give_up_presences(&[]);
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51", "0e52"],
        "each is once every presence reads"
    );
}

// The same round (F5, F10, F19, F24): a record that says it began
// later than the node's clock reads notes no end until then, so the
// log says so as the node starts over it.
#[tokio::test]
async fn a_record_that_began_past_the_clock_is_said_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), -1);
    let store = Memory::default();
    let _skiff = started(dir.path(), &store);
    let said = crate::lines::said();
    assert!(
        said.iter()
            .any(|line| line.contains("later than this node's clock reads")),
        "the log says the record began past the clock: {said:?}"
    );
}

// The file every node held on 8 December 2026 says no beginning: it
// kept who ended and who left, and nothing says since when. None of
// it is kept, and the record begins as the node starts over it.
#[tokio::test]
async fn a_file_that_says_no_beginning_keeps_none_of_its_lines() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    laid(
        dir.path(),
        &[
            json!({"session": "0e58", "since": seen(1), "at": seen(1), "why": "ended"}),
            json!({"session": "0e59", "since": seen(1), "at": seen(1), "left": seen(1)}),
        ],
    );
    let store = Memory::default();
    let skiff = started(dir.path(), &store);
    assert!(
        ended(&skiff).is_empty(),
        "an end it says with no beginning is none this node knows"
    );
    let kept = fs::read_to_string(dir.path().join("ends-work.jsonl")).expect("the file");
    let first: Value = serde_json::from_str(kept.lines().next().unwrap_or_default())
        .expect("its first line reads");
    assert!(first["began"].is_string(), "it begins now: {kept}");
    assert!(!kept.contains("0e5"), "and keeps neither line: {kept}");
}

// A line kept says what was so when a node last looked, which may be
// a node that ran before this one: none is told until this one has
// looked for itself.
#[tokio::test]
async fn no_end_the_file_keeps_is_told_before_the_node_looks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    laid(
        dir.path(),
        &[
            json!({"began": seen(2)}),
            json!({"session": "0e58", "since": seen(1), "at": seen(1), "why": "ended"}),
        ],
    );
    let store = Memory::default();
    let processes = Processes::Folder("/nowhere/proc".into()).unattended();
    let skiff = holding_skiff(dir.path(), store.clone(), None, processes);
    assert!(ended(&skiff).is_empty(), "none before it looks");
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e58"], "and it is told once it has");
}

// A session that runs again with nothing new said, as one whose
// process was taken for gone and is back, stands: what it last said
// being as it was kept is not enough to say it ended still.
#[tokio::test]
async fn a_session_that_runs_again_with_nothing_new_said_is_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let at = json!({"at": seen(0)});
    session(&store, "0e51", false, 0, &at);
    let skiff = started(dir.path(), &store);
    assert_eq!(ended(&skiff), ["0e51"], "it ended");
    session(&store, "0e51", true, 0, &at);
    skiff.read_sessions();
    assert!(ended(&skiff).is_empty(), "it runs, so it is no end");
}

// Machine security's cases (20de1259): a mark of a park that is no
// small plain file, and park markers the node can't list, each say
// nothing of who is parked, so none is told until they read again.
#[tokio::test]
async fn a_mark_or_the_markers_that_cant_be_read_stop_every_end_until_they_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    let held = dir.path().join("held");
    fs::create_dir_all(&held).expect("the holds' folder");
    let mut skiff = started(dir.path(), &store);
    skiff.parked = dir.path().join("parked");
    fs::create_dir_all(&skiff.parked).expect("the markers' folder");
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e51"], "it is told while all reads");

    let mark = held.join("5e551053.kept");
    fs::write(&mark, "0".repeat(4097)).expect("a mark past what one holds");
    looks(&skiff);
    assert!(ended(&skiff).is_empty(), "none while a mark is too long");
    fs::remove_file(&mark).expect("the mark goes");
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51"],
        "and it is told again once it reads"
    );

    let shut = fs::Permissions::from_mode(0o000);
    fs::set_permissions(&skiff.parked, shut).expect("the markers shut");
    looks(&skiff);
    let told = ended(&skiff);
    let open = fs::Permissions::from_mode(0o700);
    fs::set_permissions(&skiff.parked, open).expect("the markers open");
    assert!(told.is_empty(), "none while the markers can't be listed");
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51"],
        "and it is told again once they can"
    );
}

// A look that changes nothing writes nothing: the file is the one it
// was, not one written again to say the same.
#[tokio::test]
async fn a_look_that_changes_nothing_leaves_the_file_as_it_stood() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    let file = dir.path().join("ends-work.jsonl");
    let stood = fs::metadata(&file).expect("the file").ino();
    looks(&skiff);
    looks(&skiff);
    assert_eq!(
        fs::metadata(&file).expect("the file").ino(),
        stood,
        "it was put whole no second time"
    );
}

// A session coming back through a turn stands to the look as to the
// ask: the look forgets it, so nothing kept says it ended once its
// turn is done and before its pi says it runs.
#[tokio::test]
async fn a_look_forgets_a_session_coming_back_through_a_turn() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e55", false, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    let file = dir.path().join("ends-work.jsonl");
    let kept = fs::read_to_string(&file).expect("the file");
    assert!(kept.contains("0e55"), "it is kept as ended: {kept}");
    let sessions = skiff.lock().state.sessions();
    let _asked = {
        let mut inner = skiff.lock();
        inner
            .turns
            .ask("0e55", &sessions, tokio::time::Instant::now())
    };
    looks(&skiff);
    let kept = fs::read_to_string(&file).expect("the file");
    assert!(!kept.contains("0e55"), "the look forgot it: {kept}");
}

// Our round on #1687 (council 000007, F9): a line that left is
// written with the latest its session could have spoken here, which
// another machine's word can put at the last time there is. A node
// started again over that line reads it, and stops at nothing.
#[tokio::test]
async fn a_node_starts_over_a_line_that_left_at_the_last_time_there_is() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let held = dir.path().join("held");
    let mut let_go = LetGo::default();
    let (holder, program) = holds_for_real(&held, "5e551072");
    let_go.0.extend([holder, program]);
    let says = json!({"session": "0e72", "addresses": ["0E72"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string(),
                      "owner": {"pid": std::process::id()},
                      "wake": held.join("5e551072.wake")});
    store.start_here("0e72", says, true);
    let skiff = started(dir.path(), &store);
    fs::remove_file(held.join("5e551072.json")).expect("its record goes");
    ended_here(
        dir.path(),
        "5e551072",
        0,
        &json!({"code": 0, "asked": true}),
    );
    store
        .remove_own_presence("0e72")
        .expect("its presence goes");
    let there = json!({"session": "0e72", "addresses": ["0E72"], "groups": [],
                       "busy": false, "state": "listening",
                       "at": jiff::Timestamp::MAX.to_string()});
    store.start_elsewhere("0e72", "kestrel", there);
    looks(&skiff);
    let file = dir.path().join("ends-work.jsonl");
    let kept = fs::read_to_string(&file).expect("the file");
    let line = (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|line| line["session"] == "0e72")
        .unwrap_or_else(|| panic!("the one that went on is kept: {kept}"));
    assert_eq!(
        line["until"],
        jiff::Timestamp::MAX.to_string(),
        "as having left by the last time there is: {line}"
    );
    drop(skiff);

    let again = started(dir.path(), &store);
    assert!(
        ended(&again).is_empty(),
        "and a node started over it reads on"
    );
    let kept = fs::read_to_string(&file).expect("the file");
    assert!(kept.contains("0e72"), "keeping the line: {kept}");
}
