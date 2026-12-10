//! What a node does with the time another machine's word of a
//! session says it was written, where that time is behind: a link
//! paces what it relays, so a word may read up to ten minutes older
//! than its machine last wrote it, and one from before this machine
//! booted reads as no standing at all. Each case here holds one
//! thing the node does by that time as the code stands, right or
//! not: when a going is dated, whether a lane reads as gone on,
//! how long a session that left may still speak here, and since
//! when a lane sat idle.

use super::every_end::{began, ended, looks, session};
use super::told_lost::{booked, lane_on, lane_saying, looks_in, runs_here, started, told_lost};
use super::*;

/// A day, in minutes.
const A_DAY: i64 = 24 * 60;

/// Skiff's node over `dir` and the store it reads, its book saying
/// OAR001, who runs here, started on tern the lanes held there as
/// each of `held`, each lane `LANE0n` of session `0f0n` in their
/// order, its word written as many minutes back as is given with
/// it, and each let go by tern before the node started.
fn gone_before_it_started(dir: &Path, held: &[(&str, i64)]) -> (Shared<Memory>, Memory) {
    let store = Memory::default();
    runs_here(&store, "OAR001");
    for (nth, (held, minutes)) in (1..).zip(held) {
        booked(dir, "tern", held, &json!({}));
        let (id, address) = (format!("0f0{nth}"), format!("LANE0{nth}"));
        lane_on(&store, (&id, &address), ("tern", held), *minutes);
        store.remove_presence(&id, "tern").expect("let go");
    }
    (started(dir, &store), store)
}

/// Which of LANE01 and LANE02 the findings `told` name, in order.
fn named(told: &[String]) -> Vec<&'static str> {
    (["LANE01", "LANE02"].into_iter())
        .filter(|lane| told.iter().any(|text| text.contains(lane)))
        .collect()
}

// A going from before a node's first look is dated by when its
// machine last wrote its word, so one whose word reads ten minutes
// back has settled as the node starts and is told with no wait,
// where one written that minute waits its ten.
#[tokio::test]
async fn a_going_before_a_nodes_first_look_settles_from_when_its_word_was_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store) = gone_before_it_started(dir.path(), &[("f1", 10), ("f2", 0)]);
    assert_eq!(
        named(&told_lost(&store)),
        ["LANE01"],
        "the one written ten minutes back is told as the node starts"
    );
    looks_in(&skiff, 9);
    assert_eq!(
        named(&told_lost(&store)),
        ["LANE01"],
        "and the one written that minute still waits nine minutes on"
    );
    looks_in(&skiff, 11);
    assert_eq!(
        named(&told_lost(&store)),
        ["LANE01", "LANE02"],
        "which is told once ten have passed since its word"
    );
}

// The same date is held to the day a loss is told within: a going
// from before the first look whose word reads more than a day back
// is told at no look, whenever its machine let it go.
#[tokio::test]
async fn a_going_before_a_nodes_first_look_written_over_a_day_back_is_never_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = [("f1", A_DAY + 1), ("f2", A_DAY - 60)];
    let (skiff, store) = gone_before_it_started(dir.path(), &held);
    assert_eq!(
        named(&told_lost(&store)),
        ["LANE02"],
        "the one written inside the day is told, the other is not"
    );
    for minutes in [1, 11, A_DAY] {
        looks_in(&skiff, minutes);
    }
    assert_eq!(
        named(&told_lost(&store)),
        ["LANE02"],
        "nor at any look after"
    );
}

/// How many losses the starter of the lane `0c01` is told of where
/// it stood on tern as `t1`, its word there written `behind`
/// minutes back, with heron's own word of it written five minutes
/// back, and tern let it go and then heron did; and whether its
/// going from tern was kept as a move on.
fn told_once_tern_then_heron_let_go(behind: i64) -> (usize, bool) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "t1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let lane = ("0c01", "LANE01");
    lane_on(&store, lane, ("tern", "t1"), behind);
    let skiff = started(dir.path(), &store);
    store.remove_presence("0c01", "tern").expect("let go");
    lane_saying(&store, lane, ("heron", "h1"), 5, &json!({}));
    looks_in(&skiff, 1);
    store.remove_presence("0c01", "heron").expect("let go");
    for minutes in [2, 13, 14] {
        looks_in(&skiff, minutes);
    }
    let kept = fs::read_to_string(dir.path().join("lost-asked-work.jsonl")).expect("its file");
    let moved_on = (kept.lines())
        .any(|line| line.contains("\"session\"") && line.contains("\"machine\":\"tern\""));
    (told_lost(&store).len(), moved_on)
}

// Whether a lane went on to another machine is read by which word
// was written later. A word of it where it went that reads ten
// minutes back is older than one heron wrote five minutes back, so
// the lane reads as gone on to heron and its starter is told of no
// loss on tern; with tern's word written after heron's it is.
#[tokio::test]
async fn a_lane_whose_word_reads_behind_anothers_went_on_there_and_is_no_loss() {
    assert_eq!(
        told_once_tern_then_heron_let_go(10),
        (0, true),
        "read ten minutes back, its going from tern is a move on to heron: none told"
    );
    assert_eq!(
        told_once_tern_then_heron_let_go(4),
        (1, false),
        "written after heron's, it went nowhere, and is told once heron's word is gone"
    );
}

/// Another machine's own word of the session `id`, running there,
/// written at `at`.
fn word_elsewhere(store: &Memory, id: &str, machine: &str, at: &str) {
    let says = json!({"session": id, "addresses": [id.to_ascii_uppercase()],
                      "groups": [], "busy": false, "at": at});
    store.start_elsewhere(id, machine, says);
}

/// The time `minutes` back, as a presence says one.
fn back(minutes: i64) -> String {
    (jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes)).to_string()
}

// A word another machine wrote before this machine booted says no
// standing there, and a session seen ended here that it names is
// still no end: whatever another machine says of it keeps it one
// that left.
#[tokio::test]
async fn a_session_ended_here_is_no_end_under_a_word_elsewhere_from_before_this_boot() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    for id in ["0e51", "0e53"] {
        session(&store, id, false, 0, &json!({}));
    }
    let skiff = started(dir.path(), &store);
    assert_eq!(ended(&skiff), ["0e51", "0e53"], "each ended");

    word_elsewhere(&store, "0e51", "kestrel", "2025-01-01T00:00:00Z");
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e53"], "the one kestrel names left");
    looks(&skiff);
    assert_eq!(ended(&skiff), ["0e53"], "and stays so at the next look");
}

// How long a session that left may still say something here is
// counted from when the other machine's word says it was written: a
// quarter of an hour. So of two that say something here again as
// they end, once that machine has forgotten both, the one whose
// word there read sixteen minutes back came back and ended here,
// and the one whose word read six minutes back is still one that
// left.
#[tokio::test]
async fn a_session_that_left_may_speak_here_a_quarter_hour_from_the_word_elsewhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    for id in ["0e51", "0e52"] {
        session(&store, id, false, 20, &json!({}));
    }
    let skiff = started(dir.path(), &store);
    assert_eq!(ended(&skiff), ["0e51", "0e52"], "each ended");
    word_elsewhere(&store, "0e51", "kestrel", &back(16));
    word_elsewhere(&store, "0e52", "kestrel", &back(6));
    looks(&skiff);
    assert_eq!(ended(&skiff), [""; 0], "each left for kestrel");

    // Kestrel forgets both, and each says something here as it ends.
    for id in ["0e51", "0e52"] {
        store.remove_presence(id, "kestrel").expect("its word goes");
        session(&store, id, false, 0, &json!({}));
    }
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51"],
        "the one that spoke later than a quarter hour from kestrel's word ended here"
    );
}

/// The findings of idle lanes `store` holds.
fn told_idle(store: &Memory) -> Vec<String> {
    (store.message_ids(0).iter())
        .filter_map(|id| store.message(id))
        .filter_map(|body| mesh::message(&body))
        .map(|told| told.text)
        .filter(|text| text.contains("sat idle"))
        .collect()
}

// A lane elsewhere that says neither when its last turn ended nor
// since when it stands is idle from when its word was written: one
// whose word reads thirty-five minutes back is told as idle past
// the half hour, and one whose word reads twenty-five is not.
#[tokio::test]
async fn a_lane_elsewhere_with_no_mark_of_a_turn_is_idle_from_when_its_word_was_written() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    runs_here(&store, "OAR001");
    for (id, address, held, minutes) in [("0f01", "LANE01", "f1", 35), ("0f02", "LANE02", "f2", 25)]
    {
        booked(dir.path(), "tern", held, &json!({}));
        lane_on(&store, (id, address), ("tern", held), minutes);
    }
    let _skiff = started(dir.path(), &store);
    assert_eq!(
        named(&told_idle(&store)),
        ["LANE01"],
        "the one whose word reads past the half hour, and not the other"
    );
}

/// How each session of `skiff`'s records says it stands, by its id:
/// none where its record says no standing.
fn shown_standing(skiff: &Shared<Memory>) -> BTreeMap<String, Option<String>> {
    use crate::daemon::Holds as _;
    (skiff.records("session").unwrap_or_default().into_values())
        .filter_map(|record| {
            let said = record.value();
            let standing = said.get("standing").and_then(Value::as_str);
            Some((
                said.get("id")?.as_str()?.to_owned(),
                standing.map(str::to_owned),
            ))
        })
        .collect()
}

// A session another machine says runs is shown as running only
// where its word was written since this machine booted: one whose
// word is from before the boot has a record that says no standing,
// though its machine may say it runs still and only its time is
// behind.
#[tokio::test]
async fn a_session_elsewhere_whose_word_is_from_before_this_boot_is_shown_no_standing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    word_elsewhere(&store, "0e51", "kestrel", "2025-01-01T00:00:00Z");
    word_elsewhere(&store, "0e52", "kestrel", &back(0));
    let skiff = started(dir.path(), &store);
    let shown = shown_standing(&skiff);
    assert_eq!(
        (shown.get("0e51"), shown.get("0e52")),
        (Some(&None), Some(&Some("running".to_owned()))),
        "each has a record, and the one written since the boot alone says it runs"
    );
}
