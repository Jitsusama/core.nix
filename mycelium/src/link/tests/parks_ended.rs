//! A park of this machine's own that names no wake, once the hold it
//! parked in has ended: nothing is left to start it again, so its
//! node says it ended, and the machine it is told to judges its lane
//! as one that ended.
//!
//! Skiff holds the sessions and tells tern of them. Each parked as
//! process 4242 in the hold 5e551011, which began an hour ago.

use std::path::{Path, PathBuf};

use super::*;

/// The process each session here parked as.
const PID: u32 = 4242;

/// A minute, in milliseconds.
const MINUTE: i64 = 60 * 1_000;

/// The time `ago` milliseconds before now, as a presence and a hold
/// write it.
fn ago(ago: i64) -> String {
    jiff::Timestamp::from_millisecond(now() - ago)
        .expect("a time")
        .to_string()
}

/// A presence of `session` parked this boot by [`PID`], written
/// `written` milliseconds ago, naming `wake` where it names one.
fn parked(session: &str, written: i64, wake: Option<&str>) -> Value {
    let boot = store::folders::boot_id().unwrap_or_default();
    let mut body = json!({
        "session": session, "state": "parked", "at": ago(written),
        "addresses": ["PARKED"], "owner": {"pid": PID, "bootId": boot},
    });
    if let Some(wake) = wake {
        body["wake"] = json!(wake);
    }
    body
}

/// Keeps in `held` the end of the hold 5e551011, `ended`
/// milliseconds ago, whose program last ran as [`PID`], and gives
/// when that was.
fn hold_ended(held: &Path, ended: i64) -> String {
    let at = ago(ended);
    let outcome = hold::outcome::Outcome {
        id: "5e551011".to_owned(),
        command: vec!["pi".to_owned()],
        since: ago(60 * MINUTE),
        at: at.clone(),
        code: Some(0),
        signal: None,
        tail: Vec::new(),
        asked: false,
        typed: false,
        pid: Some(PID),
        counted: None,
    };
    hold::outcome::write(held, &outcome).expect("the end is kept");
    at
}

/// Skiff's end of its link with tern, as a node's own end on a
/// machine kept in `node`, which holds its sessions in `held` there:
/// what tern reads of it, once tern has said its hello, and what
/// tern writes to it, which hangs up as it goes.
async fn told_to_tern(skiff: &Memory, node: &Path) -> (FarsLines, FarsWriting) {
    let starting = starting_in(node);
    let (near, far) = tokio::io::duplex(1 << 16);
    let (reading, writing) = tokio::io::split(near);
    let skiff = skiff.clone();
    tokio::spawn(async move {
        let tern = connection(reading, writing);
        run(skiff, &realm("skiff"), tern, None, Some(starting)).await
    });
    let (far_reading, mut far_writing) = tokio::io::split(far);
    says(&mut far_writing, &opening("tern")).await;
    (BufReader::new(far_reading).lines(), far_writing)
}

/// What tern reads of skiff.
type FarsLines = tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>;

/// What tern writes to skiff.
type FarsWriting = WriteHalf<DuplexStream>;

/// What tern hears until skiff tells it of `session`.
async fn heard_of(lines: &mut FarsLines, session: &str) -> Vec<Frame> {
    heard_until(
        lines,
        |frame| matches!(frame, Frame::Presence { session: told, .. } if told == session),
    )
    .await
}

/// Starts nudge on `skiff`, so its end tells tern again, and what
/// tern hears until it hears of nudge.
async fn told_again(skiff: &Memory, lines: &mut FarsLines) -> Vec<Frame> {
    skiff.start_here("nudge", json!({"session": "nudge"}), true);
    heard_of(lines, "nudge").await
}

/// Whether `heard` tells that `session` ended.
fn ends(heard: &[Frame], session: &str) -> bool {
    (heard.iter()).any(|frame| matches!(frame, Frame::Ended { session: ended } if ended == session))
}

/// Skiff, holding lane-1 parked, as tern hears it once told of it.
struct Told {
    /// Where skiff keeps what it holds, gone with it.
    _dir: tempfile::TempDir,
    /// Skiff's folder of held sessions.
    held: PathBuf,
    /// Skiff's store.
    skiff: Memory,
    /// What tern reads of skiff.
    lines: FarsLines,
    /// What tern writes to skiff, kept so tern never hangs up.
    _tern: FarsWriting,
}

/// Skiff holding lane-1 parked by [`PID`], written `written`
/// milliseconds ago and naming a wake file where `wakes`, once tern
/// has heard of it.
async fn told_parked(written: i64, wakes: bool) -> Told {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = dir.path().join("node");
    let held = node.join("held");
    std::fs::create_dir_all(&held).expect("the folder of held sessions");
    let wake = dir.path().join("lane-1.wake");
    let wake = wakes.then(|| wake.to_str()).flatten();
    let skiff = Memory::default();
    skiff.start_here("lane-1", parked("lane-1", written, wake), false);
    let (mut lines, tern) = told_to_tern(&skiff, &node).await;
    heard_of(&mut lines, "lane-1").await;
    Told {
        _dir: dir,
        held,
        skiff,
        lines,
        _tern: tern,
    }
}

// A park that names no wake has only its hold to start it again. Once
// that hold has ended, and the session has written nothing since, a
// park still told stands on tern as parked for the rest of skiff's
// boot: tern never tells its lane lost, and its address stands for a
// session nobody can wake.
#[tokio::test]
async fn a_park_naming_no_wake_is_told_ended_once_its_hold_has_ended() {
    let mut told = told_parked(10 * MINUTE, false).await;

    let ended = hold_ended(&told.held, 5 * MINUTE);
    let heard = told_again(&told.skiff, &mut told.lines).await;
    let last = heard.iter().rev().find_map(|frame| match frame {
        Frame::Presence { session, body, .. } if session == "lane-1" => Some(body.clone()),
        _ => None,
    });
    assert!(
        ends(&heard, "lane-1"),
        "a park nothing is left to start stands on tern as parked: {heard:?}"
    );
    let last = last.expect("its last word goes before its end");
    assert_eq!(last["ended"], json!(ended), "it ended as its hold did");
    assert_eq!(
        last.get("state"),
        None,
        "and its last word says no park, so tern judges its lane as one that ended"
    );
}

// A hold's end moves no presence, so where nothing else on skiff
// moves, its link must see the end come by itself, or the park stands
// on tern as parked until some other session moves.
#[tokio::test]
async fn a_park_naming_no_wake_is_told_ended_with_nothing_else_moving() {
    let mut told = told_parked(10 * MINUTE, false).await;
    let settled = told_again(&told.skiff, &mut told.lines).await;
    assert!(!ends(&settled, "lane-1"), "its hold stands, so it stands");

    hold_ended(&told.held, 5 * MINUTE);
    let ended = |frame: &Frame| matches!(frame, Frame::Ended { session } if session == "lane-1");
    // The wait panics, saying what tern heard, where the end never comes.
    heard_until(&mut told.lines, ended).await;
}

/// Whether tern, told again once lane-1's hold has ended, hears that
/// lane-1 ended.
async fn ended_once_its_hold_has(mut told: Told) -> bool {
    hold_ended(&told.held, 5 * MINUTE);
    ends(&told_again(&told.skiff, &mut told.lines).await, "lane-1")
}

// A session that wrote after its hold ended was started again, by a
// hold or by hand, so its park is its own and no end of that hold's
// says it is over.
#[tokio::test]
async fn a_park_written_after_its_hold_ended_stands() {
    let told = told_parked(MINUTE, false).await;
    assert!(
        !ended_once_its_hold_has(told).await,
        "a park written after its hold ended stands on tern"
    );
}

// A park that names a wake is started again by whatever writes that
// file, so the end of the hold it parked in leaves it standing.
#[tokio::test]
async fn a_park_naming_a_wake_stands_once_its_hold_has_ended() {
    let told = told_parked(10 * MINUTE, true).await;
    assert!(
        !ended_once_its_hold_has(told).await,
        "a park naming a wake stands on tern"
    );
}
