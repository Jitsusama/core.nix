//! The order a node knows two goings of a lane in, which no clock
//! says: counted by its looks, kept through a look that read short
//! or told nothing, and never reading a true carry as a word from
//! before.

use super::told_lost::{booked, lane_saying, looks_in, runs_here, started, told_lost};
use super::*;

/// Stands the lane `0c01` in `store` on `machine`, held there as
/// `held`, its word saying it was written `minutes` after `from`.
fn stands(store: &Memory, (machine, held): (&str, &str), from: jiff::Timestamp, minutes: i64) {
    let at = from + jiff::SignedDuration::from_mins(minutes);
    let at = json!({"at": at.to_string()});
    lane_saying(store, ("0c01", "LANE01"), (machine, held), 0, &at);
}

/// Skiff's node over `dir`, its book saying OAR001, who runs here,
/// started the lane on tern as `t1`, with the store it reads and
/// the time the lane's first word says, standing on `first`.
fn carried(dir: &Path, first: (&str, &str)) -> (Shared<Memory>, Memory, jiff::Timestamp) {
    booked(dir, "tern", "t1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let from = jiff::Timestamp::now();
    stands(&store, first, from, 0);
    (started(dir, &store), store, from)
}

/// Whether skiff's file of relayed ends in `dir` keeps a going from
/// `machine` as a move on.
fn moved_on_from(dir: &Path, machine: &str) -> bool {
    let kept = fs::read_to_string(dir.join("lost-asked-work.jsonl")).expect("its file");
    let from = format!("\"machine\":\"{machine}\"");
    kept.lines()
        .any(|line| line.contains("\"session\"") && line.contains(&from))
}

// Our council 000146, 8 December 2026: the look a going was known at
// was this machine's clock as it looked. Set back between two looks,
// it put a later going before an earlier one, so a lane truly
// carried on, which stood under a minute where it landed, read as a
// word from before, and its starter was told it was lost where it
// left. Looks are counted.
#[tokio::test]
async fn a_true_carry_is_no_loss_where_it_left_though_this_clock_is_set_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, from) = carried(dir.path(), ("tern", "t1"));
    // Carried to heron: tern lets its word go, which a look knows.
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 5);
    // It stands on heron and ends there before the next look, which
    // comes under a clock set back three minutes.
    stands(&store, ("heron", "h1"), from, 1);
    store.remove_presence("0c01", "heron").expect("let go");
    looks_in(&skiff, 2);
    looks_in(&skiff, 16);
    looks_in(&skiff, 17);
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "it went on from tern: {told:?}");
}

// The same council: a going one look's list lacked was forgotten and
// known anew at the next, as after a look whose store could not
// read one machine's file of them. That put it after the going of
// the machine its lane was carried on to, with the same false loss.
#[tokio::test]
async fn a_going_one_looks_list_lacked_keeps_the_look_it_was_known_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, from) = carried(dir.path(), ("tern", "t1"));
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 1);
    stands(&store, ("heron", "h1"), from, 1);
    store.remove_presence("0c01", "heron").expect("let go");
    looks_in(&skiff, 2);
    // A look whose list lacks what went from tern.
    let sessions = skiff.lock().state.sessions();
    let short: Vec<Session> = (store.gone().iter())
        .filter_map(|one| mesh::session(one, "skiff"))
        .filter(|one| one.machine != "tern")
        .collect();
    assert_eq!(short.len(), 1, "heron's alone: {short:?}");
    let at = jiff::Timestamp::now() + jiff::SignedDuration::from_mins(3);
    let _ = skiff.lost.gone_since(short, &sessions, "skiff", at);
    looks_in(&skiff, 4);
    looks_in(&skiff, 15);
    looks_in(&skiff, 16);
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "it went on from tern: {told:?}");
}

// The same council: no going was taken in at a look that could not
// read the carries, so a lane carried from a machine whose clock
// runs ahead and lost where it landed, both in such a stretch, was
// known gone from both at one look and its starter never told.
#[tokio::test]
async fn the_order_of_goings_holds_through_a_look_that_cannot_read_the_carries() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    booked(dir.path(), "tern", "t1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let from = jiff::Timestamp::now();
    let ahead = from + jiff::SignedDuration::from_mins(2);
    let parked = json!({"at": ahead.to_string(), "state": "parked"});
    lane_saying(&store, ("0c01", "LANE01"), ("heron", "h0"), 0, &parked);
    let mut skiff = started(dir.path(), &store);
    // Carried to tern, as the carries can't be read: a folder stands
    // where their file is.
    store.remove_presence("0c01", "heron").expect("let go");
    stands(&store, ("tern", "t1"), from, 0);
    let unread = dir.path().join("no-file");
    fs::create_dir_all(&unread).expect("a folder");
    let carries = std::mem::replace(&mut skiff.carries, unread);
    assert!(skiff.carried_away().is_err(), "the carries read as none");
    looks_in(&skiff, 1);
    // They read again, and the lane is killed on tern.
    skiff.carries = carries;
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 2);
    looks_in(&skiff, 14);
    looks_in(&skiff, 15);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its loss on tern is told once: {told:?}");
    assert!(told[0].contains("on tern, held t1,"), "of tern: {told:?}");
}

// The same council: nothing held the half of the order that keeps a
// true carry from reading as a word from before. A lane that left
// heron, stood on tern and is back on heron under a fresh word went
// on from tern, though this node knew heron's first going before
// tern's: the fresh word is later than that going.
#[tokio::test]
async fn a_lane_back_where_it_first_left_under_a_fresh_word_went_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, from) = carried(dir.path(), ("heron", "h0"));
    store.remove_presence("0c01", "heron").expect("let go");
    stands(&store, ("tern", "t1"), from, 1);
    looks_in(&skiff, 1);
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 2);
    assert!(!moved_on_from(dir.path(), "tern"), "not seen yet");
    stands(&store, ("heron", "h2"), from, 3);
    looks_in(&skiff, 3);
    assert!(
        moved_on_from(dir.path(), "tern"),
        "a word later than heron's own going is no word from before"
    );
    looks_in(&skiff, 14);
    looks_in(&skiff, 15);
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "it went on from tern: {told:?}");
}

// And the same lane where its fresh word on heron has gone again
// before a look saw it stand: heron's going is said under another
// time, so it is known from that look, after tern's, and tern's
// going was carried on.
#[tokio::test]
async fn a_going_said_again_under_another_time_is_known_from_that_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, from) = carried(dir.path(), ("heron", "h0"));
    store.remove_presence("0c01", "heron").expect("let go");
    stands(&store, ("tern", "t1"), from, 1);
    looks_in(&skiff, 1);
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 2);
    stands(&store, ("heron", "h2"), from, 3);
    store.remove_presence("0c01", "heron").expect("let go");
    looks_in(&skiff, 3);
    looks_in(&skiff, 14);
    looks_in(&skiff, 15);
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "it went on from tern: {told:?}");
}

// And a plain carry with a look between its two goings: the later
// going is known at a later look, and only an earlier look makes a
// word one from before.
#[tokio::test]
async fn a_carry_with_a_look_between_its_goings_is_no_loss_where_it_left() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, from) = carried(dir.path(), ("tern", "t1"));
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 1);
    stands(&store, ("heron", "h1"), from, 1);
    store.remove_presence("0c01", "heron").expect("let go");
    looks_in(&skiff, 2);
    looks_in(&skiff, 14);
    looks_in(&skiff, 15);
    let told = told_lost(&store);
    assert_eq!(told.len(), 0, "it went on from tern: {told:?}");
}

/// What `store` says went, as skiff's node reads it.
fn gone_in(store: &Memory) -> Vec<Session> {
    (store.gone().iter())
        .filter_map(|one| mesh::session(one, "skiff"))
        .collect()
}

/// What `store` says went from heron and from tern.
fn from_heron_and_tern(store: &Memory) -> (Session, Session) {
    let gone = gone_in(store);
    let of = |machine: &str| {
        let going = gone.iter().find(|one| one.machine == machine);
        going.expect("its going").clone()
    };
    (of("heron"), of("tern"))
}

/// Has `skiff` take `list` as what went, in place of what its store
/// says, at a look `minutes` from now: each of it with when the node
/// first knew it gone.
fn looks_at(
    skiff: &Shared<Memory>,
    list: &[Session],
    minutes: i64,
) -> Vec<(Session, jiff::Timestamp)> {
    skiff.read_sessions();
    let sessions = skiff.lock().state.sessions();
    let at = jiff::Timestamp::now() + jiff::SignedDuration::from_mins(minutes);
    skiff.lost.gone_since(list.to_vec(), &sessions, "skiff", at)
}

/// Skiff's node over `dir` and the store it reads, its book saying
/// OAR001 started the lane on tern as `t1` and as `t3`: the lane
/// stood on heron, whose clock runs an hour ahead, was carried to
/// tern, which a look knew, and went from tern, which the next knew.
fn carried_from_heron_ahead(dir: &Path) -> (Shared<Memory>, Memory, jiff::Timestamp) {
    booked(dir, "tern", "t1", &json!({}));
    booked(dir, "tern", "t3", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let from = jiff::Timestamp::now();
    stands(&store, ("heron", "h0"), from, 60);
    let skiff = started(dir, &store);
    store.remove_presence("0c01", "heron").expect("let go");
    stands(&store, ("tern", "t1"), from, 1);
    looks_in(&skiff, 1);
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 2);
    (skiff, store, from)
}

/// Two days, in minutes.
const TWO_DAYS: i64 = 2 * 24 * 60;

// Our council 000148, 8 December 2026: when this node first knew a
// session gone was made anew from each look's list. One look whose
// list read short, as where the store can't list what went, and
// every going of the week was first known gone at the next: settled
// ten minutes on, within the day again, and told again, since what
// was told is kept a day. It is kept through a look that lacks it.
#[tokio::test]
async fn a_loss_told_is_told_once_though_a_look_two_days_on_read_no_goings() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, _) = carried(dir.path(), ("tern", "t1"));
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 1);
    looks_in(&skiff, 12);
    assert_eq!(told_lost(&store).len(), 1, "its loss on tern is told");
    looks_in(&skiff, TWO_DAYS);
    assert!(looks_at(&skiff, &[], TWO_DAYS + 1).is_empty(), "none read");
    looks_in(&skiff, TWO_DAYS + 2);
    looks_in(&skiff, TWO_DAYS + 13);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "and never again: {told:?}");
}

// The same council: a going was known from when its machine and
// session first went, whatever time its machine said since. A lane
// lost, brought back two days on and lost again between two looks
// was judged by its first going, past the day a loss is told
// within, and its starter never heard of the second. One its
// machine says another time of is known gone anew.
#[tokio::test]
async fn a_lane_back_and_lost_again_between_two_looks_is_told_of_both() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, from) = carried(dir.path(), ("tern", "t1"));
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 1);
    looks_in(&skiff, 12);
    assert_eq!(told_lost(&store).len(), 1, "its loss on tern is told");
    looks_in(&skiff, TWO_DAYS);
    stands(&store, ("tern", "t1"), from, TWO_DAYS + 1);
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, TWO_DAYS + 2);
    looks_in(&skiff, TWO_DAYS + 13);
    let told = told_lost(&store);
    assert_eq!(told.len(), 2, "its second loss is told too: {told:?}");
}

// The same council: a going was forgotten eight days after this node
// first knew it, by this machine's clock, listed still or not. One
// look under a clock nine days ahead forgot every going, each was
// known anew at the next, and the order they were known in was
// gone: a lane carried from a machine whose clock runs ahead and
// lost where it landed read as carried on, and was never told.
#[tokio::test]
async fn the_order_of_goings_holds_through_a_look_under_a_clock_days_ahead() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, _) = carried_from_heron_ahead(dir.path());
    looks_in(&skiff, 9 * 24 * 60);
    looks_in(&skiff, 3);
    looks_in(&skiff, 14);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its loss on tern is told once: {told:?}");
    assert!(told[0].contains("on tern, held t1,"), "of tern: {told:?}");
}

// The same council: so a going is forgotten by the looks since a
// list last held it, 11,520 of them, eight days at a look a minute,
// and nothing held either half of that.
#[tokio::test]
async fn a_going_is_forgotten_11520_looks_after_a_list_last_held_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, _) = carried_from_heron_ahead(dir.path());
    let (heron, tern) = from_heron_and_tern(&store);
    assert!(skiff.lost.before(&tern, &heron), "heron's was known first");
    let short = [tern.clone()];
    for _ in 0..11_519 {
        let _ = looks_at(&skiff, &short, 3);
    }
    assert!(skiff.lost.before(&tern, &heron), "kept one look short");
    let _ = looks_at(&skiff, &short, 3);
    assert!(
        !skiff.lost.before(&tern, &heron),
        "and forgotten at the last"
    );
}

// And when a session was first known gone is kept as long, through
// every look that lacks it, and forgotten with it.
#[tokio::test]
async fn when_a_session_was_first_known_gone_is_kept_as_long_as_its_going() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, _) = carried(dir.path(), ("tern", "t1"));
    store.remove_presence("0c01", "tern").expect("let go");
    let gone = gone_in(&store);
    let since = looks_at(&skiff, &gone, 1)[0].1;
    for _ in 0..11_519 {
        let _ = looks_at(&skiff, &[], 2);
    }
    assert_eq!(
        looks_at(&skiff, &gone, 3)[0].1,
        since,
        "kept one look short"
    );
    for _ in 0..11_520 {
        let _ = looks_at(&skiff, &[], 4);
    }
    assert!(
        looks_at(&skiff, &gone, 5)[0].1 > since,
        "and known anew past it"
    );
}

// Our council 000148 again: nothing failed where a going was never
// known anew, since the case of a lane back where it first left
// passes with that clause gone. A lane that goes heron, tern, heron,
// tern and is killed on tern the second time is told only where
// heron's second going is known from its own look: known from its
// first, its fresh word reads as written after that going, so as a
// carry on from tern.
#[tokio::test]
async fn a_lane_lost_where_it_landed_a_second_time_is_told_of_that_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, from) = carried_from_heron_ahead(dir.path());
    // Back on heron, which a look sees, and carried to tern again.
    stands(&store, ("heron", "h2"), from, 63);
    looks_in(&skiff, 3);
    store.remove_presence("0c01", "heron").expect("let go");
    stands(&store, ("tern", "t3"), from, 4);
    looks_in(&skiff, 4);
    // Killed there.
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 5);
    looks_in(&skiff, 16);
    looks_in(&skiff, 17);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its loss on tern is told once: {told:?}");
    assert!(told[0].contains("on tern, held t3,"), "of t3: {told:?}");
}

// The same council: nor did a case hold a going whose time reads as
// none, which is forgotten, so no word is from before it or it from
// before any.
#[tokio::test]
async fn a_going_whose_time_reads_as_none_is_before_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, _) = carried_from_heron_ahead(dir.path());
    let (heron, tern) = from_heron_and_tern(&store);
    assert!(skiff.lost.before(&tern, &heron), "heron's was known first");
    let mut unread = heron.clone();
    unread.at = "no time".to_owned();
    let _ = looks_at(&skiff, &[unread.clone(), tern.clone()], 3);
    assert!(!skiff.lost.before(&tern, &unread), "a word of no time");
    assert!(
        !skiff.lost.before(&tern, &heron),
        "and its going is forgotten"
    );
}

// And a home node's stub of the session, listed after its machine's
// real going under another time, says nothing of where it went, so
// the going keeps the look it was known at.
#[tokio::test]
async fn a_stub_listed_after_a_going_of_its_machine_moves_no_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, store, from) = carried_from_heron_ahead(dir.path());
    let (heron, tern) = from_heron_and_tern(&store);
    let mut stub = heron.clone();
    let mut said = (*stub.presence).clone();
    said["relayedFrom"] = json!("wren");
    stub.presence = Arc::new(said);
    stub.at = (from + jiff::SignedDuration::from_mins(90)).to_string();
    let _ = looks_at(&skiff, &[heron.clone(), tern.clone(), stub], 3);
    assert!(
        skiff.lost.before(&tern, &heron),
        "heron's is known as it was"
    );
}

/// Keeps in `dir`, as skiff's file of relayed ends, an end of `t1`
/// on tern noted `minutes` ago by a node that first kept the file
/// three days ago.
fn relayed_ago(dir: &Path, minutes: i64) {
    let now = jiff::Timestamp::now();
    let first = now - jiff::SignedDuration::from_hours(72);
    let at = now - jiff::SignedDuration::from_mins(minutes);
    let first = json!({"first": first.to_string()});
    let end = json!({"machine": "tern", "held": "t1", "at": at.to_string()});
    let kept = dir.join("lost-asked-work.jsonl");
    fs::write(kept, format!("{first}\n{end}\n")).expect("kept");
}

/// Has `skiff` look `looks` times more.
fn looks_on(skiff: &Shared<Memory>, looks: usize) {
    for _ in 0..looks {
        looks_in(skiff, 0);
    }
}

/// Whether the lane's loss is told once it goes from tern and that
/// has settled.
fn told_once_gone(skiff: &Shared<Memory>, store: &Memory) -> bool {
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(skiff, 1);
    looks_in(skiff, 12);
    told_lost(store).len() == 1
}

// Our council 000151, 8 December 2026: how old an end this node
// relayed is was read only as another was noted, so on a node that
// relays few a note outlasted the two days it is kept for, and its
// hold, lost long after, was told to nobody.
#[tokio::test]
async fn an_end_relayed_more_than_two_days_ago_hushes_no_loss() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    relayed_ago(dir.path(), 49 * 60);
    booked(dir.path(), "tern", "t1", &json!({}));
    let store = Memory::default();
    runs_here(&store, "OAR001");
    // Gone before this node started, so no look of its saw it run.
    let none = json!({});
    lane_saying(&store, ("0c01", "LANE01"), ("tern", "t1"), 11, &none);
    store.remove_presence("0c01", "tern").expect("let go");
    let _skiff = started(dir.path(), &store);
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its loss is told: {told:?}");
}

// The same council: nor was a note let go where its hold ran on. An
// end the link dropped, or one its machine refused too late to be
// heard, took nothing, and that hold's loss within two days was
// hushed as an end asked.
#[tokio::test]
async fn an_end_relayed_whose_hold_runs_ten_minutes_on_hushes_no_loss() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // Ten looks running see it run, twenty minutes after its end
    // was noted: the node's first and nine more.
    relayed_ago(dir.path(), 20);
    let (skiff, store, _) = carried(dir.path(), ("tern", "t1"));
    looks_on(&skiff, 9);
    assert!(told_once_gone(&skiff, &store), "its loss is told");
    let kept = dir.path().join("lost-asked-work.jsonl");
    let kept = fs::read_to_string(kept).expect("its file");
    assert!(!kept.contains("\"t1\""), "its note let go: {kept}");
}

// What holds through that: a hold seen to run sooner than ten
// minutes after its end was noted, which goes then, ended as asked.
// Ten looks running see it, so the minutes alone keep its note.
#[tokio::test]
async fn an_end_relayed_whose_hold_runs_a_moment_longer_is_no_loss() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    relayed_ago(dir.path(), 5);
    let (skiff, store, _) = carried(dir.path(), ("tern", "t1"));
    looks_on(&skiff, 9);
    assert!(!told_once_gone(&skiff, &store), "an end asked is no loss");
}

// Looks come a minute apart on a node that runs, and ten of those
// let it go as ten at once do.
#[tokio::test]
async fn an_end_relayed_whose_hold_ten_looks_a_minute_apart_see_standing_hushes_no_loss() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    relayed_ago(dir.path(), 20);
    let (skiff, store, _) = carried(dir.path(), ("tern", "t1"));
    for minutes in 1..=9 {
        looks_in(&skiff, minutes);
    }
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 10);
    looks_in(&skiff, 21);
    assert_eq!(told_lost(&store).len(), 1, "its loss is told");
}

// Nor do nine looks let a note go, twenty minutes after it: the
// count is ten, which our council 000155 found no case held.
#[tokio::test]
async fn an_end_relayed_whose_hold_nine_looks_see_standing_hushes_its_loss_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    relayed_ago(dir.path(), 20);
    let (skiff, store, _) = carried(dir.path(), ("tern", "t1"));
    looks_on(&skiff, 8);
    assert!(!told_once_gone(&skiff, &store), "nine looks, not ten");
}

// And a node started again counts from none, since no file keeps a
// count: nine looks by the node before and one by this add up to
// nothing.
#[tokio::test]
async fn an_end_relayed_is_let_go_by_no_looks_of_the_node_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    relayed_ago(dir.path(), 20);
    let (skiff, store, _) = carried(dir.path(), ("tern", "t1"));
    looks_on(&skiff, 8);
    drop(skiff);
    let skiff = started(dir.path(), &store);
    assert!(!told_once_gone(&skiff, &store), "one look of its own");
}

// Our council 000154, 8 December 2026: one look did it. A node that
// slept, was stopped or had its clock stepped through the minutes
// after an end reads, at its first look, a presence its link has yet
// to take away, ten minutes on by its clock: the note of an end that
// took was let go, and a lane ended on purpose was told as lost with
// the words to bring it back. Looks are counted now, as goings are.
#[tokio::test]
async fn an_end_relayed_whose_hold_one_look_sees_standing_hushes_its_loss_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    // Twenty minutes on by the clock, and the node's first look sees
    // its hold stand, which goes before the next.
    relayed_ago(dir.path(), 20);
    let (skiff, store, _) = carried(dir.path(), ("tern", "t1"));
    assert!(!told_once_gone(&skiff, &store), "one look is no proof");
    let kept = dir.path().join("lost-asked-work.jsonl");
    let kept = fs::read_to_string(kept).expect("its file");
    assert!(kept.contains("\"t1\""), "its note is kept: {kept}");
}

// The same council: nor do looks apart add up. A hold out of reach at
// a look between, as one whose link dropped, stood at no ten looks
// running, however many saw it in all. That is meant, and it leans
// toward saying nothing: a look that can't see a hold run starts its
// count again, so a hold behind a poor link may keep its note, and
// its loss stay untold, for the note's two days.
#[tokio::test]
async fn an_end_relayed_whose_hold_a_look_between_finds_out_of_reach_hushes_its_loss_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    relayed_ago(dir.path(), 20);
    let (skiff, store, from) = carried(dir.path(), ("tern", "t1"));
    looks_on(&skiff, 7);
    (store.mark_unreachable("0c01", "tern", 1, None, i64::MAX)).expect("a memory store keeps");
    looks_on(&skiff, 1);
    stands(&store, ("tern", "t1"), from, 0);
    looks_on(&skiff, 8);
    assert!(
        !told_once_gone(&skiff, &store),
        "sixteen looks, eight running"
    );
}

// Our council 000155, 8 December 2026: the count ran on through a
// gap. Nine looks saw a hold stand, the node slept as its end took,
// and its first look after, the very one that proves nothing, was
// the tenth: the note went, and the lane ended on purpose was told as
// lost. A look that comes long after the one before starts the
// count again.
#[tokio::test]
async fn an_end_relayed_whose_hold_a_look_after_a_gap_sees_standing_hushes_its_loss_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    relayed_ago(dir.path(), 20);
    let (skiff, store, _) = carried(dir.path(), ("tern", "t1"));
    looks_on(&skiff, 8);
    // Its tenth look comes half an hour on, and the hold is gone by
    // the next.
    looks_in(&skiff, 30);
    store.remove_presence("0c01", "tern").expect("let go");
    looks_in(&skiff, 31);
    looks_in(&skiff, 42);
    assert!(told_lost(&store).is_empty(), "a look after a gap");
    let kept = dir.path().join("lost-asked-work.jsonl");
    let kept = fs::read_to_string(kept).expect("its file");
    assert!(kept.contains("\"t1\""), "its note is kept: {kept}");
}

/// What a look of `kept` at `at` that sees `t1` stand on tern lets
/// go.
fn look(kept: &ended::lost::Relayed, at: jiff::Timestamp) -> Vec<(String, String)> {
    kept.stood([("tern", "t1")].into_iter(), at).0
}

/// The notes of a node kept in no file: an end of `t1` on tern noted
/// twenty minutes before `from`, and nine looks from `from`, a minute
/// apart, that each saw it stand.
fn looked_nine_times(from: jiff::Timestamp) -> ended::lost::Relayed {
    let kept = ended::lost::Relayed::since(from, None);
    let noted = from - jiff::SignedDuration::from_mins(20);
    kept.noted("tern", "t1", noted).expect("kept in no file");
    for minutes in 0..9 {
        let at = from + jiff::SignedDuration::from_mins(minutes);
        assert!(look(&kept, at).is_empty(), "nine looks let none go");
    }
    kept
}

// Our council 000157 and the reviewer of risk, 8 December 2026: a
// node whose looks come late lets no note go, so the loss of a hold
// whose end took nothing stays untold for two days, and nothing said
// why. The log says it at each look that throws a count away, and at
// no other.
#[test]
fn a_look_that_starts_a_count_again_says_so_in_the_log() {
    let from = jiff::Timestamp::now();
    let kept = looked_nine_times(from);
    let gap = from + jiff::SignedDuration::from_mins(38);
    assert!(look(&kept, gap).is_empty(), "half an hour on");
    let back = gap - jiff::SignedDuration::from_secs(1);
    assert!(look(&kept, back).is_empty(), "and a second before that");
    let late = back + jiff::SignedDuration::from_secs(150);
    assert!(
        look(&kept, late).is_empty(),
        "then two and a half minutes on"
    );
    let none = ended::lost::Relayed::since(from, None);
    assert!(look(&none, from).is_empty(), "no note kept");
    assert!(look(&none, gap).is_empty(), "and no count thrown away");
    // A note whose hold no look has seen stand has no count to throw
    // away, so a late look that sees it says nothing.
    let unseen = ended::lost::Relayed::since(from, None);
    let noted = from - jiff::SignedDuration::from_mins(20);
    unseen.noted("tern", "t1", noted).expect("kept in no file");
    let (went, _) = unseen.stood(std::iter::empty(), from);
    assert!(went.is_empty(), "a look that sees no hold stand");
    assert!(look(&unseen, gap).is_empty(), "then a late one that does");
    let said: Vec<String> = crate::lines::said()
        .into_iter()
        .filter(|line| line.contains("count again from this one"))
        .collect();
    let line = |came: &str| {
        format!(
            "this look came {came} the one before, so the looks that saw a hold stand after \
             its end was relayed count again from this one, for 1 of the ends noted; looks \
             more than 2m apart let no such note go"
        )
    };
    let lines = [line("30m 0s after"), line("before"), line("2m 30s after")];
    assert_eq!(said, lines, "once each, and none for a count of nothing");
}

/// The hold [`looked_nine_times`] notes an end of, as a look lets it
/// go.
fn let_go() -> Vec<(String, String)> {
    vec![("tern".to_owned(), "t1".to_owned())]
}

// The same council: three things of the gap no case held. A clock
// stepped back puts a look before the last, which is a gap as a
// sleep is: with that half taken away the tenth look here let the
// note go.
#[test]
fn a_look_before_the_last_by_the_clock_is_the_first_of_a_new_ten() {
    let from = jiff::Timestamp::now();
    let kept = looked_nine_times(from);
    let back = from + jiff::SignedDuration::from_mins(7);
    assert!(look(&kept, back).is_empty(), "a clock set back a minute");
}

// Where two minutes ends: a look two minutes after the last counts
// on, and one a second later is the first of a new ten.
#[test]
fn a_look_two_minutes_after_the_last_counts_on_and_one_a_second_later_starts_again() {
    let from = jiff::Timestamp::now();
    let last = from + jiff::SignedDuration::from_mins(8);
    let kept = looked_nine_times(from);
    let on = last + jiff::SignedDuration::from_secs(120);
    assert_eq!(look(&kept, on), let_go(), "two minutes is no gap");
    let kept = looked_nine_times(from);
    let past = last + jiff::SignedDuration::from_secs(121);
    assert!(look(&kept, past).is_empty(), "a second more is one");
}

// And a gap only starts the count again: the look after it is the
// first of ten, so nine more that see the hold stand let its note
// go, and eight do not.
#[test]
fn a_count_started_again_by_a_gap_reaches_ten_at_nine_looks_more() {
    let from = jiff::Timestamp::now();
    let kept = looked_nine_times(from);
    let gap = from + jiff::SignedDuration::from_mins(38);
    for minutes in 0..9 {
        let at = gap + jiff::SignedDuration::from_mins(minutes);
        assert!(look(&kept, at).is_empty(), "look {minutes} after the gap");
    }
    let tenth = gap + jiff::SignedDuration::from_mins(9);
    assert_eq!(look(&kept, tenth), let_go(), "the tenth of the new run");
}
