//! A session a worker machine holds as the word of a machine it has
//! left: the machine that made this one tells a stub of it on its
//! new machine, and what the old one said stands in the stub's way
//! for as long as no link reaches the old one to say the session
//! ended there. A machine released never links again, so what it
//! said would stand for good: the maker's stub takes its place once
//! the worker has seen that machine out of reach for ten minutes
//! and no link with it stood or was let in within them.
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
/// answers that it is, which is so `when`. A link that never comes
/// to it fails the case here, in those words.
async fn through_keeps_until(lines: &mut FarsLines, when: &str, so: impl Fn() -> bool) {
    for _ in 0..60 {
        if so() {
            return;
        }
        through_keeps(lines, 1).await;
    }
    assert!(
        so(),
        "wanted {when} within sixty keeps, and sixty passed without it"
    );
}

/// What skiff's log said past its first `before` lines of letting a
/// word go for its maker's.
fn let_go_said(before: usize) -> Vec<String> {
    said_past(before, ": let wren's word of it go for tern's")
}

/// What skiff's log said past its first `before` lines of a word of
/// lane-1 it tried to let go and got an error for.
fn error_said(before: usize) -> Vec<String> {
    said_past(before, "letting go of wren's word of lane-1")
}

/// Holds skiff to wren's word of lane-1 standing, to having
/// refused `far`'s stub of it once, which is the stub put and not
/// one dropped before the store was asked, and to having said
/// nothing of a word let go: `when` says what came before.
fn assert_left(skiff: &Memory, before: usize, far: &str, when: &str) {
    assert_eq!(
        lane_held(skiff),
        held_as("wren", None),
        "whose word skiff holds of lane-1 {when}"
    );
    let refused = said_past(before, &format!("refused lane-1 from {far}"));
    assert_eq!(
        refused.len(),
        1,
        "how often skiff's log says it refused {far}'s word of lane-1 {when}: {refused:?}"
    );
    assert_eq!(
        let_go_said(before),
        [] as [String; 0],
        "what skiff's log says of letting a word of lane-1 go {when}"
    );
}

/// Lets wren's word of lane-1 go, as wren's own link would as it
/// said the session ended, and holds skiff to keeping `lands`
/// after: the word skiff refused waited to be put again, and was.
async fn assert_waited(skiff: &Memory, lands: &Held) {
    skiff
        .remove_presence("lane-1", "wren")
        .expect("wren's word of lane-1 is let go");
    until_held(
        skiff,
        lands,
        "once wren's word went, which the word skiff refused waited for",
    )
    .await;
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

// A log read beside those of other machines has to say which
// machine let the word go: the maker's name and the gone machine's
// are the same in every worker's line.
#[tokio::test(start_paused = true)]
async fn a_word_let_go_is_said_naming_the_machine_that_held_it() {
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, 11 * MINUTE, 11 * MINUTE);
    let before = crate::lines::said().len();
    let _link = told_on(&skiff, HOME, "gull").await;
    let said = let_go_said(before);
    assert!(
        said.iter().any(|line| {
            line.contains("tern, which made skiff, says")
                && line.contains("whose word of it was held on skiff")
        }),
        "skiff's line of letting wren's word go names skiff as the machine tern made and \
         as the one that held the word: {said:?}"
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
    through_keeps_until(&mut lines, "skiff holding tern's word of lane-1", || {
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
    let when = "skiff's store asked three times to let wren's word go";
    through_keeps_until(&mut lines, when, || skiff.removes_failed() >= 3).await;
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

// The line of an error names the machine whose store wouldn't let
// the word go, for the same reader.
#[tokio::test(start_paused = true)]
async fn a_letting_go_that_ended_in_an_error_is_said_naming_its_machine() {
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, HOUR, HOUR);
    skiff.fail_removes(true);
    let before = crate::lines::said().len();
    let (_dir, (_end, mut lines, _writing)) = told_on(&skiff, HOME, "gull").await;
    let when = "skiff's store asked to let wren's word go";
    through_keeps_until(&mut lines, when, || skiff.removes_failed() >= 1).await;
    let said = error_said(before);
    assert!(
        (said.iter()).any(|line| line.contains("wren's word of lane-1, held on skiff, for")),
        "skiff's line of a letting go that ended in an error names skiff as the machine \
         that holds the word: {said:?}"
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
    let when = "skiff's store asked twice to let wren's word go";
    through_keeps_until(&mut lines, when, || skiff.removes_failed() >= 2).await;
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
    let when = "skiff's store asked for two claims more";
    through_keeps_until(&mut lines, when, || skiff.claims_tried() >= asked + 2).await;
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

/// Has tern, which made skiff, tell lane-1 as living on gull, and
/// holds skiff, once its link has said its machine twice after, to
/// wren's word standing and tern's refused once ([`assert_left`]),
/// and then to that word having waited ([`assert_waited`]): `so`
/// says what was so of wren. A machine is said at a keep and apart
/// from one ([`through_keeps`]), so the two rounds are no count of
/// keeps: what every run holds is the stub's telling.
async fn left_through_two_rounds(skiff: &Memory, so: &str) {
    let before = crate::lines::said().len();
    let (_dir, (_end, mut lines, _writing)) = told_on(skiff, HOME, "gull").await;
    through_keeps(&mut lines, 2).await;
    assert_left(
        skiff,
        before,
        "tern",
        &format!("two rounds after the machine that made skiff told it on gull, {so}"),
    );
    assert_waited(skiff, &held_as("tern", Some("gull"))).await;
}

// A machine in reach says of its own sessions what is so, and its
// link says an end as it comes: a stub naming another machine
// waits for that, however it was told.
#[tokio::test(start_paused = true)]
async fn a_makers_stub_leaves_a_word_held_in_reach() {
    let skiff = skiff_holding_wrens();
    let before = crate::lines::said().len();
    let _link = told_on(&skiff, HOME, "gull").await;
    assert_left(
        &skiff,
        before,
        "tern",
        "once the machine that made skiff told it on gull while wren was in reach",
    );
    assert_waited(&skiff, &held_as("tern", Some("gull"))).await;
}

// A link that drops marks its machine's sessions out of reach at
// once and is made again within seconds: a mark a minute short of one
// that lets a word go lets none go, at the stub's telling or at
// what puts the stub again while the link says its machine twice
// after it, a keep among them in most runs. Those move the link's
// clock and the mark is read by the machine's, so it is as old at
// each.
#[tokio::test(start_paused = true)]
async fn a_makers_stub_leaves_a_word_seen_out_of_reach_for_nine_minutes() {
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, 9 * MINUTE, 9 * MINUTE);
    left_through_two_rounds(&skiff, "wren nine minutes out of reach").await;
}

// A node that starts marks each machine no link carries out of
// reach since its last link, which may be hours back, and as seen
// so only since the start: the ten minutes are of time seen, so a
// machine that was linked as the node stopped has them to link
// again.
#[tokio::test(start_paused = true)]
async fn a_makers_stub_leaves_a_word_dropped_an_hour_ago_and_seen_gone_for_a_minute() {
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, HOUR, MINUTE);
    left_through_two_rounds(
        &skiff,
        "wren's link an hour gone and skiff's node a minute up",
    )
    .await;
}

// A machine linked again holds its claim from the moment it is let
// in, and says each of its sessions again after: until it has, a
// session's mark stands as old as it was. Its word is left to its
// link.
#[tokio::test(start_paused = true)]
async fn a_makers_stub_leaves_a_word_long_out_of_reach_whose_machine_is_linked_again() {
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, HOUR, HOUR);
    let _wrens = skiff
        .claim("wren")
        .expect("wren's claim can be asked for")
        .expect("no link holds wren's claim yet");
    left_through_two_rounds(
        &skiff,
        "wren an hour out of reach by its mark and its claim held as a link of its own \
         holds it",
    )
    .await;
}

// A link let in may drop before it has said each of its machine's
// sessions again, and the mark of one it didn't reach stands as old
// as it was: a machine let in a minute ago was in reach then, so its
// word is left until ten minutes have passed from that.
#[tokio::test(start_paused = true)]
async fn a_makers_stub_leaves_a_word_long_out_of_reach_whose_machine_was_let_in_a_minute_ago() {
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, HOUR, HOUR);
    skiff
        .mark_admitted("wren", now() - MINUTE)
        .expect("that a link with wren was let in is kept");
    left_through_two_rounds(
        &skiff,
        "wren an hour out of reach by its mark and a link with it let in a minute ago",
    )
    .await;
}

// A word held came over a link, and a link leaves a mark of when
// it was let in: where none reads, as one a fault hides, skiff can't
// tell that wren wasn't let in a minute ago, so its word is left.
#[tokio::test(start_paused = true)]
async fn a_makers_stub_leaves_a_word_long_out_of_reach_whose_machine_bears_no_mark_of_a_link() {
    let skiff = skiff_holding_wrens();
    let at = now();
    store::out_of_reach(&skiff, "wren", at - HOUR, Some(at - HOUR), at);
    left_through_two_rounds(
        &skiff,
        "wren an hour out of reach by its mark and no mark of a link with it kept",
    )
    .await;
}

// Only the machine that made this one places sessions on it and
// tells it where the others' live: an end that made nothing says a
// stub as any machine may, and takes no session by it, though the
// record names it.
#[tokio::test(start_paused = true)]
async fn a_stub_of_an_end_that_made_nothing_leaves_a_word_held_out_of_reach() {
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, HOUR, HOUR);
    let made_nothing = Far {
        made: false,
        ..HOME
    };
    let before = crate::lines::said().len();
    let _link = told_on(&skiff, made_nothing, "gull").await;
    assert_left(
        &skiff,
        before,
        "tern",
        "once tern, which says it made no machine, told it on gull",
    );
    assert_waited(&skiff, &held_as("tern", Some("gull"))).await;
}

// An end's word that it made this machine is heard only over a
// link a key pinned to its name let in, and only of the machine the
// record of the maker names: tern by no such key, and osprey saying
// so where the record names tern, take no session by a stub.
#[tokio::test(start_paused = true)]
async fn a_stub_of_an_end_not_borne_out_as_the_maker_leaves_a_word_held_out_of_reach() {
    let osprey = Far {
        machine: "osprey",
        ..HOME
    };
    for far in [BY_NO_KEY, osprey] {
        let skiff = skiff_holding_wrens();
        wren_gone(&skiff, HOUR, HOUR);
        let before = crate::lines::said().len();
        let _link = told_on(&skiff, far, "gull").await;
        let how = if far.proved {
            ""
        } else {
            " over a link no pinned key let in"
        };
        assert_left(
            &skiff,
            before,
            far.machine,
            &format!(
                "once {}, saying it made skiff{how}, told it on gull, where skiff's record \
                 of its maker names tern",
                far.machine
            ),
        );
        assert_waited(&skiff, &held_as(far.machine, Some("gull"))).await;
    }
}

// On a machine whose record names no maker, the first end a pinned
// key proved that says it made the machine is kept as the maker,
// and the record marked as kept so: a machine beside this one may
// say that word before its maker does, so such an end takes no
// session by a stub.
#[tokio::test(start_paused = true)]
async fn a_stub_of_a_maker_kept_on_its_own_first_word_leaves_a_word_held_out_of_reach() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("kept");
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, HOUR, HOUR);
    let before = crate::lines::said().len();
    let _link = told_over(&skiff, &kept, HOME, "gull").await;
    let state = places_in(&kept).state;
    assert_eq!(
        std::fs::read_to_string(state.join("made-by"))
            .ok()
            .as_deref(),
        Some("tern"),
        "the machine skiff's record names as its maker, once tern said it made skiff \
         where the record named none"
    );
    assert!(
        state.join("said-made-by").exists(),
        "skiff's record of its maker, kept on tern's first word, bears no mark of it"
    );
    assert_left(
        &skiff,
        before,
        "tern",
        "once tern, kept as skiff's maker on its own first word, told it on gull",
    );
    assert_waited(&skiff, &held_as("tern", Some("gull"))).await;
}

// A hand that mends the record writes the maker's name to it with
// the node stopped, and a link SSH started outlives that stop: an
// end the record names no more takes no session by a stub, though
// it read as the maker when its link opened.
#[tokio::test(start_paused = true)]
async fn a_stub_of_an_end_the_record_names_no_more_leaves_a_word_held_out_of_reach() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("kept");
    made_by_tern(&kept);
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, HOUR, HOUR);
    let before = crate::lines::said().len();
    let (_end, _lines, mut writing) = skiff_linking(&skiff, (&kept, true), HOME).await;
    std::fs::write(places_in(&kept).state.join("made-by"), "osprey")
        .expect("the record of skiff's maker is written over");
    says(&mut writing, &[stub_on("gull")]).await;
    heard_saying(&skiff, &mut writing, "mark-1").await;
    assert_left(
        &skiff,
        before,
        "tern",
        "once tern told it on gull over a link that opened before skiff's record of its \
         maker came to name osprey",
    );
    assert_waited(&skiff, &held_as("tern", Some("gull"))).await;
}

// Only a stub takes a held word's place: the maker's own word of
// a session, said as one living on the maker, is refused as any
// machine's is.
#[tokio::test(start_paused = true)]
async fn a_makers_own_word_leaves_a_word_held_out_of_reach() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let kept = dir.path().join("kept");
    made_by_tern(&kept);
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, HOUR, HOUR);
    let before = crate::lines::said().len();
    let (_end, _lines, mut writing) = skiff_linking(&skiff, (&kept, true), HOME).await;
    let own = json!({"session": "lane-1", "addresses": [], "groups": []});
    says(&mut writing, &[lane_said(own)]).await;
    heard_saying(&skiff, &mut writing, "mark-1").await;
    assert_left(
        &skiff,
        before,
        "tern",
        "once the machine that made skiff said lane-1 as a session of its own",
    );
    assert_waited(&skiff, &held_as("tern", None)).await;
}

// A stub naming the machine held says what is held: it waits
// behind that machine's own word, out of reach or not, and no
// refusal of it is said.
#[tokio::test(start_paused = true)]
async fn a_makers_stub_naming_the_machine_held_out_of_reach_waits_behind_it() {
    let skiff = skiff_holding_wrens();
    wren_gone(&skiff, HOUR, HOUR);
    let before = crate::lines::said().len();
    let _link = told_on(&skiff, HOME, "wren").await;
    assert_eq!(
        lane_held(&skiff),
        held_as("wren", None),
        "whose word skiff holds of lane-1 once the machine that made skiff told it on \
         wren, as skiff holds it"
    );
    assert_eq!(
        let_go_said(before),
        [] as [String; 0],
        "what skiff's log says of letting a word of lane-1 go"
    );
    assert_eq!(
        said_past(before, "refused lane-1 from tern"),
        [] as [String; 0],
        "what skiff's log says it refused of tern's stub, which only waits"
    );
    assert_waited(&skiff, &held_as("tern", Some("wren"))).await;
}
