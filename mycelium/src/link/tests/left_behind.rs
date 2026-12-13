//! A session a worker machine holds as the word of a machine it has
//! left: the machine that made this one tells a stub of it on its
//! new machine, and what the old one said stands in the stub's way
//! for as long as no link reaches the old one to say the session
//! ended there. A machine released never links again, so the worker
//! listed the session on a machine that is gone and refused its
//! maker's word of it at each making of their link.
//!
//! Skiff is a worker machine tern made. Wren and gull are machines
//! beside it. Skiff holds lane-1 as wren's word, and tern tells a
//! stub of lane-1 as living on another machine. How long wren has
//! been out of reach is read by the machine's own clock, which no
//! case here moves: a keep moves only the link's.

use super::*;

/// An hour, in milliseconds.
const HOUR: i64 = 60 * 60 * 1_000;

/// What the far end of skiff's link reads skiff's frames from.
type FarsLines = tokio::io::Lines<BufReader<ReadHalf<DuplexStream>>>;

/// Whose word of lane-1 a store holds, and the machine that word
/// names it as living on, where it is a stub.
type Held = (Option<String>, Option<String>);

/// Lane-1 held as `whose` word, a stub naming `names` where it
/// names one.
fn held_as(whose: &str, names: Option<&str>) -> Held {
    (Some(whose.to_owned()), names.map(str::to_owned))
}

/// Skiff, holding lane-1 as wren's own word.
fn skiff_holding_wrens() -> Memory {
    let skiff = Memory::default();
    skiff
        .put_presence("lane-1", "wren", &json!({"session": "lane-1"}))
        .expect("wren's own word is kept");
    skiff
}

/// Marks wren as out of reach of `skiff` since `dropped`
/// milliseconds ago, when its link last stood by the mark a link
/// leaves, which skiff's node has seen for the last `seen` of them.
fn wren_gone(skiff: &Memory, dropped: i64, seen: i64) {
    let at = now();
    skiff
        .mark_linked("wren", at - dropped)
        .expect("when wren's link last stood is kept");
    store::out_of_reach(skiff, "wren", at - dropped, Some(at - seen), at);
}

/// A stub of lane-1 as living on `machine`, as a node tells of a
/// session living through another of its links.
fn stub_on(machine: &str) -> Frame {
    lane_said(json!({
        "session": "lane-1", "addresses": [], "groups": [], "relayedFrom": machine,
    }))
}

/// The frame that says `body` of lane-1.
fn lane_said(body: Value) -> Frame {
    Frame::Presence {
        session: "lane-1".to_owned(),
        body,
        leases: None,
        held: None,
        started_by: None,
        held_before: Vec::new(),
        returning: None,
    }
}

/// The machine skiff holds lane-1 under, and the machine that word
/// names it as living on, where it is a stub.
fn lane_held(skiff: &Memory) -> Held {
    let held = (skiff.presences().into_iter()).find(|one| one.session == "lane-1");
    let Some(held) = held else {
        return (None, None);
    };
    let names = held.body.get("relayedFrom").and_then(Value::as_str);
    (held.elsewhere.clone(), names.map(str::to_owned))
}

/// Skiff's end of a link with `far`, its shares kept in `kept`:
/// `far` has told a stub of lane-1 as living on `machine`, and
/// skiff has taken a frame it said after.
async fn told_over(skiff: &Memory, kept: &std::path::Path, far: Far, machine: &str) -> SkiffsLink {
    let (end, lines, mut writing) = skiff_linking(skiff, (kept, true), far).await;
    says(&mut writing, &[stub_on(machine)]).await;
    heard_saying(skiff, &mut writing, "mark-1").await;
    (end, lines, writing)
}

/// [`told_over`] on a machine whose record of its maker, laid as
/// it was made, names tern. The folder the record is kept in comes
/// with the link.
async fn told_on(skiff: &Memory, far: Far, machine: &str) -> (tempfile::TempDir, SkiffsLink) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("kept");
    made_by_tern(&kept);
    let link = told_over(skiff, &kept, far, machine).await;
    (dir, link)
}

/// Waits on skiff's changes until it holds lane-1 as `want`, which
/// is so `when`.
async fn until_held(skiff: &Memory, want: &Held, when: &str) {
    let mut changes = skiff.changes().expect("a memory store tells its changes");
    let waited = tokio::time::timeout(PATIENCE, async {
        while lane_held(skiff) != *want {
            changes.changes.recv().await;
        }
    })
    .await;
    assert!(
        waited.is_ok(),
        "whose word skiff holds of lane-1, and where it says it lives, {when}: {:?}, \
         where {want:?} was to be",
        lane_held(skiff)
    );
}

/// Skiff's link through its keeps, sixty at most, until `so`
/// answers that it is.
async fn through_keeps_until(lines: &mut FarsLines, so: impl Fn() -> bool) {
    for _ in 0..60 {
        if so() {
            return;
        }
        through_keeps(lines, 1).await;
    }
}

/// What skiff's log said past its first `before` lines of letting a
/// word go for its maker's.
fn let_go_said(before: usize) -> Vec<String> {
    said_past(before, "tern, which made this machine, says")
}

/// What skiff's log said past its first `before` lines of a word of
/// lane-1 it tried to let go and got an error for.
fn error_said(before: usize) -> Vec<String> {
    said_past(before, "letting go of wren's word of lane-1")
}

#[tokio::test(start_paused = true)]
async fn a_makers_stub_takes_the_place_of_a_word_held_out_of_reach() {
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, 11 * MINUTE, 11 * MINUTE);
    let before = crate::lines::said().len();
    let _link = told_on(&skiff, HOME, "gull").await;
    assert_eq!(
        lane_held(&skiff),
        held_as("tern", Some("gull")),
        "whose word skiff holds of lane-1, and where it says it lives, once the machine \
         that made skiff told it on gull and skiff had seen wren out of reach for eleven minutes"
    );
    let said = let_go_said(before);
    assert_eq!(
        said.len(),
        1,
        "how often skiff's log says it let wren's word of lane-1 go: {said:?}"
    );
    assert!(
        [
            "lane-1",
            "lives on gull",
            "wren's word",
            "seen out of reach for 11 min"
        ]
        .iter()
        .all(|words| said[0].contains(words)),
        "skiff's line names the session, where it lives now, whose word went and how long \
         its machine was seen out of reach: {said:?}"
    );
    assert_eq!(
        said_past(before, "refused lane-1 from tern"),
        [] as [String; 0],
        "what skiff's log says it refused of tern's word of lane-1"
    );
}

// A stub told while the old machine was in reach waits among the
// unkept, and a machine marked out of reach moves presence: the
// stub is put again then, and lands where the mark is old enough.
#[tokio::test(start_paused = true)]
async fn a_makers_stub_that_waited_lands_once_the_word_is_long_out_of_reach() {
    let skiff = skiff_holding_wrens();
    let before = crate::lines::said().len();
    let _link = told_on(&skiff, HOME, "gull").await;
    wren_gone(&skiff, HOUR, HOUR);
    until_held(
        &skiff,
        &held_as("tern", Some("gull")),
        "once wren, in reach as tern told lane-1 on gull, came to be an hour out of reach",
    )
    .await;
    let said = let_go_said(before);
    assert_eq!(
        said.len(),
        1,
        "how often skiff's log says it let wren's word of lane-1 go: {said:?}"
    );
}

// A mark that comes to be ten minutes old moves no presence: only
// a keep puts the waiting stub again then. The store here lets no
// word go until two keeps have passed, by when the link has taken
// every change the telling made, and telling it to let them go
// again tells no change: what lands the stub after is a keep.
#[tokio::test(start_paused = true)]
async fn a_makers_stub_that_waited_lands_at_a_keep_with_no_presence_moving() {
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, HOUR, HOUR);
    skiff.fail_removes(true);
    let (_dir, (_end, mut lines, _writing)) = told_on(&skiff, HOME, "gull").await;
    through_keeps(&mut lines, 2).await;
    assert!(
        skiff.removes_failed() >= 2,
        "how often skiff's store was asked to let wren's word go and wouldn't, {}: once \
         at the telling and again at a put after it, by when the link has taken the \
         change the telling made",
        skiff.removes_failed()
    );
    skiff.fail_removes(false);
    through_keeps_until(&mut lines, || {
        lane_held(&skiff).0.as_deref() == Some("tern")
    })
    .await;
    assert_eq!(
        lane_held(&skiff),
        held_as("tern", Some("gull")),
        "whose word skiff holds of lane-1, and where it says it lives, an hour of keeps \
         after its store came to let wren's word go, no presence having moved since"
    );
}

// What the old machine said may itself be a stub, of a session it
// heard of through a link of its own: it goes as its own word does,
// whichever machine the maker's stub names.
#[tokio::test(start_paused = true)]
async fn a_makers_stub_takes_the_place_of_a_stub_its_machine_told() {
    let skiff = Memory::default();
    let told = json!({"session": "lane-1", "relayedFrom": "gull"});
    skiff
        .put_presence("lane-1", "wren", &told)
        .expect("wren's stub is kept");
    wren_gone(&skiff, HOUR, HOUR);
    let _link = told_on(&skiff, HOME, "wren").await;
    assert_eq!(
        lane_held(&skiff),
        held_as("tern", Some("wren")),
        "whose word skiff holds of lane-1, and where it says it lives, once the machine \
         that made skiff told it on wren, whose stub of it on gull skiff held, an hour out \
         of reach"
    );
}

// A removal the store refuses leaves the word where it was, and the
// stub is put again as presence moves and at each keep: the log
// says the error once, not at each.
#[tokio::test(start_paused = true)]
async fn a_word_the_store_wont_let_go_stands_and_the_error_is_said_once() {
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, HOUR, HOUR);
    skiff.fail_removes(true);
    let before = crate::lines::said().len();
    let (_dir, (_end, mut lines, _writing)) = told_on(&skiff, HOME, "gull").await;
    through_keeps_until(&mut lines, || skiff.removes_failed() >= 3).await;
    assert!(
        skiff.removes_failed() >= 3,
        "how often skiff tried to let wren's word of lane-1 go through an hour of keeps: {}",
        skiff.removes_failed()
    );
    assert_eq!(
        lane_held(&skiff),
        held_as("wren", None),
        "whose word skiff holds of lane-1 while its store lets no word go"
    );
    let said = error_said(before);
    assert_eq!(
        said.len(),
        1,
        "how often skiff's log says letting wren's word go ended in an error: {said:?}"
    );
    assert_eq!(
        let_go_said(before),
        [] as [String; 0],
        "what skiff's log says of a word it let go, where none went"
    );
}

// A stub told while the old machine was in reach has been refused
// already by the time a removal is first tried for it: the error
// of that removal is said all the same, and once.
#[tokio::test(start_paused = true)]
async fn a_removal_that_fails_for_a_stub_that_waited_is_said_once() {
    let skiff = skiff_holding_wrens();
    let before = crate::lines::said().len();
    let (_dir, (_end, mut lines, _writing)) = told_on(&skiff, HOME, "gull").await;
    skiff.fail_removes(true);
    wren_gone(&skiff, HOUR, HOUR);
    through_keeps_until(&mut lines, || skiff.removes_failed() >= 2).await;
    assert!(
        skiff.removes_failed() >= 2,
        "how often skiff tried to let wren's word of lane-1 go through an hour of keeps, \
         wren gone since tern's stub was first refused: {}",
        skiff.removes_failed()
    );
    let said = error_said(before);
    assert_eq!(
        said.len(),
        1,
        "how often skiff's log says letting wren's word go ended in an error, the stub \
         having waited before any removal was tried: {said:?}"
    );
}

// The machine's claim is asked for before its word is let go, and
// a claim that can't be asked for is an error as a removal's is.
#[tokio::test(start_paused = true)]
async fn a_claim_that_cant_be_asked_for_leaves_the_word_and_is_said_once() {
    let skiff = skiff_holding_wrens();
    let before = crate::lines::said().len();
    let (_dir, (_end, mut lines, _writing)) = told_on(&skiff, HOME, "gull").await;
    let asked = skiff.claims_tried();
    skiff.fail_claims(true);
    wren_gone(&skiff, HOUR, HOUR);
    through_keeps_until(&mut lines, || skiff.claims_tried() >= asked + 2).await;
    assert!(
        skiff.claims_tried() >= asked + 2,
        "how often skiff asked for a claim through an hour of keeps, past the {asked} \
         asked before wren was gone: {}",
        skiff.claims_tried()
    );
    assert_eq!(
        lane_held(&skiff),
        held_as("wren", None),
        "whose word skiff holds of lane-1 while wren's claim can't be asked for"
    );
    let said = error_said(before);
    assert_eq!(
        said.len(),
        1,
        "how often skiff's log says letting wren's word go ended in an error, where its \
         claim couldn't be asked for: {said:?}"
    );
}

// The folders can let the word go and answer an error after, where
// the session's leases then can't be let go: the log says the
// error, and the refusal the stub's put met before it, and nothing
// of a word let go, and the stub lands as presence moves.
#[tokio::test(start_paused = true)]
async fn a_word_gone_by_a_removal_that_ended_in_an_error_leaves_the_stub_to_land() {
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, HOUR, HOUR);
    skiff.fail_removes_late(true);
    let before = crate::lines::said().len();
    let _link = told_on(&skiff, HOME, "gull").await;
    until_held(
        &skiff,
        &held_as("tern", Some("gull")),
        "once a removal let wren's word go and answered an error",
    )
    .await;
    let said = error_said(before);
    assert_eq!(
        said.len(),
        1,
        "how often skiff's log says letting wren's word go ended in an error: {said:?}"
    );
    assert_eq!(
        let_go_said(before),
        [] as [String; 0],
        "what skiff's log says of a word it let go, where the removal answered an error"
    );
    let refused = said_past(before, "refused lane-1 from tern");
    assert_eq!(
        refused.len(),
        1,
        "how often skiff's log says it refused tern's word of lane-1, whose put found \
         wren's word in its way before the removal: {refused:?}"
    );
}
