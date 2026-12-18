//! What a worker's node keeps toward waking its parked sessions
//! ([`super::rouse`]), and how far: what it settled, kept beside its holds
//! for the node started after it with a floor no line holds back for good;
//! what a session is owed while a reading of the presences comes up short;
//! and the most it keeps of each.
//!
//! A node started again reads its clock, not a test's, so the lines
//! here are sent near now.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::sync::mpsc;

use super::super::{message, presence, reads, worker_within};
use super::kept::{rests, said_as};
use super::rouse::{
    hold_of, kept, lands, line, looked, more_parked, parked_worker_machine, parks_again, woken_for,
};
use super::{P4242, connects, says};
use crate::link::membership::{Membership as _, Realm};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::Store as _;
use crate::store::memory::Memory;

/// A question 7WRKR1 sent to `to` so many milliseconds `before` now
/// by this machine's clock.
pub(super) fn sent(before: i64, to: &[&str]) -> Value {
    let now = jiff::Timestamp::now().as_millisecond();
    message(now - before, to, "question")
}

/// When the id of `line` says it was sent, in milliseconds.
fn sent_at(line: &str) -> i64 {
    let at = line.split('-').next().and_then(|at| at.parse().ok());
    at.expect("a line's id opens with when it was sent")
}

/// A node made on the machine of `before` after it ended: the same store
/// and folder of holds, and nothing the node before kept in memory. It has
/// neither judged its sessions nor read the lines its store holds.
pub(super) fn made_again(dir: &Path, before: &Shared<Memory>) -> Shared<Memory> {
    node_again(dir, before).0
}

/// As [`made_again`], with the connections that node holds.
pub(super) fn node_again(dir: &Path, before: &Shared<Memory>) -> (Shared<Memory>, Holdings) {
    before.store.start_node_again();
    let mut given = worker_within(dir, Some(P4242));
    given.held.clone_from(&before.held);
    let membership = Realm {
        name: "work".to_owned(),
        machine: "skiff".to_owned(),
    };
    let (to_dial, _) = mpsc::unbounded_channel();
    let hello = (membership.hello(), dir.join("node.sock"));
    let (mut again, _) = Shared::of(before.store.clone(), hello, given, to_dial);
    again.starts_apart = true;
    let holdings = Holdings::default();
    holdings.let_go_ended(&again);
    (again, holdings)
}

/// A node started on the machine of `before` after it ended
/// ([`made_again`]), in a node's own order: it has judged its
/// sessions, then read the lines its store holds, and the look that
/// read asks has ended.
///
/// Round council-20261206T222456442-000068 (F2, F9): this read the
/// store first, the reverse of a node's start, so nothing held the
/// floor where the node before left it until the store was read,
/// nor the look that read asks.
pub(super) async fn started_again(dir: &Path, before: &Shared<Memory>) -> Shared<Memory> {
    let again = made_again(dir, before);
    again.read_sessions();
    again.read_messages();
    looked(&again).await;
    again
}

/// What the node of `shared` keeps beside its holds as settled, a
/// session's line each, with no floor.
fn settled(shared: &Shared<Memory>) -> Vec<String> {
    let said = fs::read_to_string(shared.held.join("roused")).expect("what it settled is kept");
    said.lines().skip(1).map(str::to_owned).collect()
}

/// The floor the node of `shared` kept beside its holds, in
/// milliseconds.
pub(super) fn floor_kept(shared: &Shared<Memory>) -> i64 {
    let said = fs::read_to_string(shared.held.join("roused")).expect("what it settled is kept");
    let floor = said
        .lines()
        .next()
        .and_then(|first| first.strip_prefix("until ")?.parse().ok());
    floor.expect("it opens with its floor")
}

// A node that starts reads every line its store holds as new to it.
// A session it keeps parked is woken for none the node before settled, by
// waking it or by reading it run on half a minute after, which that node
// kept beside the holds; and it is woken for one that landed while no node
// ran, once it has judged its sessions.
#[tokio::test(start_paused = true)]
async fn a_node_started_again_wakes_for_what_landed_while_none_ran_and_for_nothing_settled() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, holdings) = parked_worker_machine(dir.path()).await;
    let (hold, wake, _) = hold_of(&shared);
    let first = lands(&shared, &sent(3_000, &["@3WRKR5"])).await;
    assert_eq!(woken_for(&wake), Some(first));
    fs::remove_file(&wake).expect("the wake is taken");
    rests(&hold, false);
    let session = connects(&shared, &holdings, Some(500));
    said_as(&session, "listening").expect("it is present, idle");
    shared.read_sessions();
    lands(&shared, &sent(2_000, &["@3WRKR5"])).await;
    tokio::time::advance(Duration::from_secs(30)).await;
    shared.read_sessions();
    said_as(&session, "parked").expect("it is present, parked");
    rests(&hold, true);
    session.leave();
    looked(&shared).await;
    assert!(!wake.exists(), "a line it ran on long after woke it");

    let apart = tempfile::tempdir().expect("a temporary folder");
    let again = started_again(apart.path(), &shared).await;
    again.read_sessions();
    assert!(!wake.exists(), "a line settled before wakes the seat again");

    // A line lands while no node runs: the store keeps it, and the
    // node that starts next reads it among every other.
    let missed = kept(&again, &sent(1_000, &["@3WRKR5"]));
    let later = tempfile::tempdir().expect("a temporary folder");
    let third = made_again(later.path(), &again);
    third.read_messages();
    looked(&third).await;
    assert!(!wake.exists(), "it is judged before the sessions were read");
    third.read_sessions();
    assert_eq!(woken_for(&wake), Some(missed.clone()));
    assert_eq!(says(&format!("woke 05f6, parked here, for {missed}")), 1);
}

// A node judges its sessions as it starts and reads the lines its
// store holds after. That first judgement looks, and keeps a floor:
// the one the node before left, until the store is read, or a line
// that landed while no node ran and was sent more than ten minutes
// before this start would be passed over. And the read asks a look
// of its own, since no judgement need follow it: a worker whose sessions
// are all parked says nothing more.
#[tokio::test]
async fn a_node_started_again_keeps_the_floor_before_it_until_it_has_read_its_store() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (before, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&before);
    let now = jiff::Timestamp::now().as_millisecond();
    let floor = format!("until {}\n", now - 1_200_000);
    fs::write(before.held.join("roused"), floor).expect("a floor twenty minutes back");
    let missed = kept(&before, &sent(900_000, &["@3WRKR5"]));

    let apart = tempfile::tempdir().expect("a temporary folder");
    started_again(apart.path(), &before).await;
    assert_eq!(
        woken_for(&wake),
        Some(missed),
        "a line that landed while no node ran is passed over"
    );
}

// A line whose id says it was sent after every floor to come would
// be judged at every start for good, and once what was settled for
// it is let go it would start its session again each time. So a node that
// starts judges none stamped more than a minute after its own clock, which
// is as far ahead as a line said here may be stamped, and says how many it
// passed over.
#[tokio::test]
async fn a_node_started_again_judges_no_line_stamped_far_ahead_of_its_clock() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (before, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&before);
    kept(&before, &sent(-120_000, &["@3WRKR5"]));

    let apart = tempfile::tempdir().expect("a temporary folder");
    started_again(apart.path(), &before).await;
    assert!(!wake.exists(), "a line stamped far ahead woke its seat");
    let ahead = "1 lines the store held as this node started say they were sent more than a \
                 minute after now";
    assert_eq!(says(ahead), 1);

    let near = kept(&before, &sent(-30_000, &["@3WRKR5"]));
    let later = tempfile::tempdir().expect("a temporary folder");
    started_again(later.path(), &before).await;
    assert_eq!(woken_for(&wake), Some(near), "one stamped half a minute on");
}

// A node that has run all along reads its store again where its
// watch lost some lines. Each it reads then landed while it ran, and
// no node judged it: it wakes its session whenever it was sent, as one the
// watch told of does. The ten minutes are for a start alone.
#[tokio::test]
async fn a_line_a_running_nodes_watch_lost_wakes_its_session_whenever_it_was_sent() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    shared.read_messages();
    looked(&shared).await;
    let lost = kept(&shared, &sent(660_000, &["@3WRKR5"]));
    shared.read_messages();
    looked(&shared).await;
    assert_eq!(
        woken_for(&wake),
        Some(lost),
        "a line long on its way, which no node judged"
    );
}

// A store holds every line its machine ever took, and the node before
// judged each that had landed by its last look. So a node that
// starts judges only those sent no more than ten minutes before the
// floor that node kept, its own clock at that look: one sent eleven
// minutes before it wakes nobody, where one sent nine does.
#[tokio::test]
async fn a_node_started_again_judges_no_line_sent_long_before_the_one_before_last_looked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    kept(&shared, &sent(660_000, &["@3WRKR5"]));
    let near = kept(&shared, &sent(540_000, &["@3WRKR5"]));
    let apart = tempfile::tempdir().expect("a temporary folder");
    let again = started_again(apart.path(), &shared).await;
    again.read_sessions();
    assert_eq!(woken_for(&wake), Some(near));
}

// The floor a node keeps is its clock as it looked, held back to
// the oldest line a seat is still owed, so the node after it judges
// that line again; and nothing holds it back for good. A line never
// settled holds it an hour and no longer, and a session read as
// ended is owed nothing, so its lines hold it not at all. The hour
// is the bound once a node's first minutes are past (council
// 000089, F13): within them a line owed holds the floor where the
// node before left it, however far back, which `stopped.rs` holds.
// This node's first look is where it starts from, so here the hour
// bounds it from the first.
#[tokio::test(start_paused = true)]
async fn a_line_still_owed_holds_the_floor_back_an_hour_at_most_and_an_ended_sessions_not_at_all() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let (hold, ..) = hold_of(&shared);
    shared.read_messages();
    looked(&shared).await;
    rests(&hold, false);
    let session = connects(&shared, &holdings, Some(500));
    said_as(&session, "listening").expect("it is present, idle");
    shared.read_sessions();
    let now = || jiff::Timestamp::now().as_millisecond();
    assert!(floor_kept(&shared) > now() - 60_000, "nothing is owed");

    let owed = lands(&shared, &sent(1_200_000, &["@3WRKR5"])).await;
    assert_eq!(
        floor_kept(&shared),
        sent_at(&owed),
        "a line owed holds it back"
    );
    lands(&shared, &sent(7_200_000, &["@3WRKR5"])).await;
    let hour = floor_kept(&shared) - (now() - 3_600_000);
    assert!(
        hour.abs() < 60_000,
        "a line owed holds it back {hour} ms off an hour"
    );

    let mut ended = presence("05f6", "3WRKR5");
    ended["state"] = json!("listening");
    shared.store.start_here("05f6", ended, false);
    shared.read_sessions();
    assert!(
        floor_kept(&shared) > now() - 60_000,
        "an ended seat's line holds it back"
    );
}

// Round council-20261207T004705505-000074 (F5, F18, F24): a line
// kept for the five minutes after a start held the floor back as
// one owed does, though no seat is owed it. So a node started twice
// inside five minutes read ten minutes further back each time, and
// woke a seat for a line the node before the first had judged. A
// line kept for those five minutes holds the floor back no further
// than where the node before left it, here a moment ago.
#[tokio::test]
async fn a_line_kept_for_a_session_yet_to_present_holds_no_floor_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    // Both landed long since and were judged by the node that ran
    // then: one sent nine minutes back to a session that isn't here, and
    // one eighteen minutes back to the session parked here.
    kept(&shared, &sent(540_000, &["@9WRKR9"]));
    kept(&shared, &sent(1_080_000, &["@3WRKR5"]));
    let apart = tempfile::tempdir().expect("a temporary folder");
    let again = started_again(apart.path(), &shared).await;
    again.read_sessions();
    let now = jiff::Timestamp::now().as_millisecond();
    assert!(
        floor_kept(&again) > now - 60_000,
        "a line no seat is owed holds the floor back {} ms",
        now - floor_kept(&again)
    );

    let later = tempfile::tempdir().expect("a temporary folder");
    let third = started_again(later.path(), &again).await;
    third.read_sessions();
    assert!(
        !wake.exists(),
        "a node started a second time read ten minutes further back"
    );
}

// Round council-20261207T015113089-000078 (F1, F7, F11, F14): with
// no line yet to be judged holding the floor in those five minutes,
// the floor a node kept in them was its own clock, so a node started
// after it read only ten minutes before that. A line that landed in
// a stop longer than that, read by the first node started after the
// stop, was passed over by a second started before its seat was
// back, and the seat slept on it. Such a line holds the floor where
// the node before left it, so each start reads as far back as the
// first did.
//
// Round council-20261207T022604503-000080 (F1, F8, F15, F20): and
// as far as that however long the stop, where the hour a floor is
// held back by at most would have the second start pass over a
// line from a stop of more than seventy minutes.
#[tokio::test(start_paused = true)]
async fn a_line_from_a_long_stop_is_read_again_by_a_node_started_twice_before_its_session_is_back()
{
    for (floor, landed) in [(1_200_000, 900_000), (7_200_000, 5_400_000)] {
        let woken = woken_after_a_stop_and_two_starts(floor, landed).await;
        assert!(
            woken,
            "a node started a second time passed over a line that landed {landed} ms \
             back, in a stop its floor was left {floor} ms before"
        );
    }
}

/// Whether session 05f6, which ran across a stop of its node, is
/// woken for a line that landed `landed` milliseconds back while
/// none ran, where the node before left its floor `floor`
/// milliseconds back, two nodes are started one after the other,
/// and the session presents to the second and parks at once.
async fn woken_after_a_stop_and_two_starts(floor: i64, landed: i64) -> bool {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (before, holdings) = parked_worker_machine(dir.path()).await;
    let (hold, wake, _) = hold_of(&before);
    // The session is woken and runs on as its node ends, which settled a
    // line for it and left its floor that far back.
    let first = lands(&before, &sent(3_000, &["@3WRKR5"])).await;
    assert_eq!(woken_for(&wake), Some(first));
    fs::remove_file(&wake).expect("the wake is taken");
    rests(&hold, false);
    let session = connects(&before, &holdings, Some(500));
    said_as(&session, "listening").expect("it is present, idle");
    before.read_sessions();
    let roused = before.held.join("roused");
    let said = fs::read_to_string(&roused).expect("what it settled is kept");
    let pairs = said.split_once('\n').map_or("", |(_, pairs)| pairs);
    let now = jiff::Timestamp::now().as_millisecond();
    let back = format!("until {}\n{pairs}", now - floor);
    fs::write(&roused, back).expect("a floor that far back");
    // A line lands while no node runs.
    let missed = kept(&before, &sent(landed, &["@3WRKR5"]));

    let apart = tempfile::tempdir().expect("a temporary folder");
    let second = started_again(apart.path(), &before).await;
    assert!(!wake.exists(), "a seat yet to present is woken");
    let later = tempfile::tempdir().expect("a temporary folder");
    let (third, holdings) = node_again(later.path(), &second);
    third.read_sessions();
    third.read_messages();
    looked(&third).await;

    // The session presents to the third node, and parks before it can have
    // taken the line.
    let session = connects(&third, &holdings, Some(500));
    said_as(&session, "listening").expect("it is present again, idle");
    third.read_sessions();
    said_as(&session, "parked").expect("it is present, parked");
    rests(&hold, true);
    session.leave();
    looked(&third).await;
    let woken = woken_for(&wake);
    assert!(
        woken.as_ref().is_none_or(|line| *line == missed),
        "it is woken for the line from the stop and no other: {woken:?}"
    );
    woken.is_some()
}

// Round council-20261207T015113089-000078 (F4, F12, F16): every line
// stays to be judged in a node's first minutes, so more than the 256
// kept may wait, and the first to reach the room were let go with
// no word. The journal says so once, with how many went then.
#[test]
fn a_node_says_once_that_it_let_go_lines_yet_to_be_judged() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    shared.read_sessions();
    // A node reads its store before a line lands, and its first
    // minutes run from that read.
    shared.read_messages();
    // No runtime runs here, so each look is made on this thread.
    for n in 0..258 {
        let id = kept(&shared, &line(n, "@9WRKR9", "question"));
        shared.read_message(&id);
    }
    let let_go = "let 1 lines go that were yet to be judged against a seat, the first to \
                  reach this room of more than the 256 this node keeps for that";
    assert_eq!(says(let_go), 1, "at the first let go, and not at the next");
}

// Only for those five minutes: past them a line that waits to be
// judged again, as one does while the readings of the presences
// come up short, holds the floor back as it did, so the node
// started after judges it.
#[tokio::test(start_paused = true)]
async fn a_line_yet_to_be_judged_holds_the_floor_back_once_a_nodes_first_minutes_are_past() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    shared.read_messages();
    looked(&shared).await;
    shared.store.refuse_presences(&["05f6"]);
    shared.read_sessions();
    let waits = lands(&shared, &sent(120_000, &["@9WRKR9"])).await;
    let now = jiff::Timestamp::now().as_millisecond();
    assert!(
        floor_kept(&shared) > now - 60_000,
        "in a node's first five minutes a line no seat is owed holds the floor back"
    );
    for (later, held_back) in [(299_999, false), (1, true)] {
        tokio::time::advance(Duration::from_millis(later)).await;
        shared.read_sessions();
        assert_eq!(
            floor_kept(&shared) == sent_at(&waits),
            held_back,
            "{later} ms on, a line yet to be judged against a seat left out"
        );
    }
}

// What is settled is a session's line, not a line: one that gave two
// sessions a turn and woke the first is still owed the second, here and in
// the node started after, which wakes the second for it and the first for
// nothing.
#[tokio::test]
async fn a_line_settled_for_one_session_is_still_owed_another_in_the_node_started_after() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let beside = more_parked(&shared, 1);
    let mark = beside[0].with_extension("kept");
    fs::remove_file(&mark).expect("its node's mark is taken away");
    shared.read_sessions();
    let both = lands(&shared, &sent(1_000, &["@3WRKR5", "@HELD0"])).await;
    assert_eq!(woken_for(&wake), Some(both.clone()));
    assert!(!beside[0].exists(), "a seat with no mark is woken");
    fs::remove_file(&wake).expect("the wake is taken");

    fs::write(&mark, "07s0").expect("its node's mark stands again");
    let apart = tempfile::tempdir().expect("a temporary folder");
    let again = started_again(apart.path(), &shared).await;
    again.read_sessions();
    assert_eq!(woken_for(&beside[0]), Some(both));
    assert!(!wake.exists(), "a line settled for a seat wakes it again");
}

// A reading of the presences that came up short says nothing of a
// session it holds no presence of. A session it left out keeps what it is
// owed, and a line that landed meanwhile is judged against it once a
// reading holds it again, so each wakes it. Only a reading that read every
// presence, and holds none of a session, says it has gone, and it is owed
// nothing after.
#[tokio::test]
async fn a_session_a_short_reading_left_out_keeps_what_it_is_owed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, mark) = hold_of(&shared);
    // Round council-20261206T222456442-000068 (F16): short both ways
    // a reading comes up short, one that isn't whole and one that is
    // whole and gave up on a presence.
    for (after, given_up) in [(1, false), (2, true)] {
        let leave_out = |sessions: &[&str]| {
            if given_up {
                shared.store.give_up_presences(sessions);
            } else {
                shared.store.refuse_presences(sessions);
            }
        };
        fs::remove_file(&mark).expect("the node's mark is taken away");
        let owed = lands(&shared, &line(after, "@3WRKR5", "question")).await;
        leave_out(&["05f6"]);
        shared.read_sessions();
        fs::write(&mark, "05f6").expect("the node's mark stands again");
        shared.read_sessions();
        assert!(!wake.exists(), "a seat no reading holds is woken");
        leave_out(&[]);
        shared.read_sessions();
        assert_eq!(woken_for(&wake), Some(owed), "what it was owed is dropped");
        fs::remove_file(&wake).expect("the wake is taken");
        parks_again(&shared, &holdings).await;
    }

    // A line that lands while it is left out is owed it too.
    fs::remove_file(&mark).expect("the node's mark is taken away");
    shared.store.refuse_presences(&["05f6"]);
    shared.read_sessions();
    let unjudged = lands(&shared, &line(5, "@3WRKR5", "question")).await;
    shared.store.refuse_presences(&[]);
    fs::write(&mark, "05f6").expect("the node's mark stands again");
    shared.read_sessions();
    assert_eq!(
        woken_for(&wake),
        Some(unjudged),
        "a line it wasn't judged for is dropped"
    );

    // A session whose presence is gone from a whole reading is owed
    // nothing, though one stands for it again after.
    let beside = more_parked(&shared, 1);
    let kept_as = beside[0].with_extension("kept");
    fs::remove_file(&kept_as).expect("its node's mark is taken away");
    shared.read_sessions();
    lands(&shared, &line(6, "@HELD0", "question")).await;
    let said = (shared.store.presences().into_iter()).find(|one| one.session == "07s0");
    let said = (*said.expect("its park stands").body).clone();
    let gone = shared.store.remove_own_presence("07s0");
    assert!(gone.is_ok(), "its presence goes: {gone:?}");
    shared.read_sessions();
    shared.store.start_here("07s0", said, false);
    fs::write(&kept_as, "07s0").expect("its node's mark stands again");
    shared.read_sessions();
    assert!(
        !beside[0].exists(),
        "a session that went is still owed its line"
    );
}

// A session is owed the newest sixty-four of its lines: the last it can
// have parked without taking is never the one let go. Past that the oldest
// goes, so it is woken for the oldest still kept. The one let go is
// settled, or a node started after would owe it again; and it moves the
// session no further back among those to wake, or whoever keeps sending to
// a session would keep it waiting.
#[tokio::test(start_paused = true)]
async fn a_session_owed_more_lines_than_are_kept_is_owed_the_newest_and_keeps_its_place() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, mark) = hold_of(&shared);
    let beside = more_parked(&shared, 1);
    let beside_mark = beside[0].with_extension("kept");
    fs::remove_file(&mark).expect("the node's mark is taken away");
    fs::remove_file(&beside_mark).expect("its node's mark is taken away");
    shared.read_sessions();
    let mut sent = vec![lands(&shared, &line(0, "@3WRKR5", "question")).await];
    tokio::time::advance(Duration::from_millis(1)).await;
    lands(&shared, &line(100, "@HELD0", "question")).await;
    tokio::time::advance(Duration::from_millis(1)).await;
    for n in 1..65 {
        sent.push(lands(&shared, &line(n, "@3WRKR5", "question")).await);
    }
    fs::write(&mark, "05f6").expect("the node's mark stands again");
    fs::write(&beside_mark, "07s0").expect("its node's mark stands again");
    shared.read_sessions();
    assert_eq!(woken_for(&wake).as_ref(), Some(&sent[1]));
    assert!(
        settled(&shared).contains(&format!("05f6 {}", sent[0])),
        "the line let go is settled"
    );
    let said = crate::lines::said();
    let roused = |session: &str| {
        let line = format!("woke {session}, parked here");
        said.iter().position(|said| said.contains(&line))
    };
    assert!(
        roused("05f6").is_some() && roused("05f6") < roused("07s0"),
        "the seat owed first is woken first, whatever was let go since: {said:?}"
    );
}

// What a node keeps is bounded, and of each it keeps the newest.
// Under readings that come up short the last 256 lines wait to be
// judged against a session left out: the 257th lets go the first, which
// that session is then never owed. And 1,024 sessions' lines are kept as
// settled: one more lets go the oldest, in the file and in what a
// node started after reads of it.
#[tokio::test]
async fn a_node_keeps_the_newest_lines_to_judge_again_and_the_newest_it_settled() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    shared.store.refuse_presences(&["05f6"]);
    shared.read_sessions();
    let mut landed = Vec::new();
    for n in 0..257 {
        landed.push(lands(&shared, &line(n, "@3WRKR5", "question")).await);
    }
    shared.store.refuse_presences(&[]);
    shared.read_sessions();
    assert_eq!(
        woken_for(&wake).as_ref(),
        Some(&landed[193]),
        "the oldest of the newest sixty-four"
    );
    let kept_as = settled(&shared);
    assert!(
        !kept_as.contains(&format!("05f6 {}", landed[0])),
        "the first, let go unjudged, was owed the seat"
    );
    assert!(
        kept_as.contains(&format!("05f6 {}", landed[1])),
        "the second, the oldest kept to judge again, was let go"
    );

    let pairs: Vec<String> = (0..1024).map(|n| format!("07zz line{n}")).collect();
    let now = jiff::Timestamp::now().as_millisecond();
    let full = format!("until {now}\n{}\n", pairs.join("\n"));
    fs::write(shared.held.join("roused"), full).expect("as many as are kept");
    fs::remove_file(&wake).expect("the wake is taken");
    let apart = tempfile::tempdir().expect("a temporary folder");
    let again = started_again(apart.path(), &shared).await;
    let asked = lands(&again, &sent(0, &["@3WRKR5"])).await;
    assert_eq!(woken_for(&wake), Some(asked.clone()));
    let kept_as = settled(&again);
    assert_eq!(kept_as.len(), 1024, "as many as before");
    assert_eq!(
        (kept_as.first(), kept_as.last()),
        (Some(&pairs[1]), Some(&format!("05f6 {asked}"))),
        "the oldest is let go for the newest"
    );
}

// A judgement of the sessions reads the presences as it begins, and
// a slow disk may hold that read for long. What it read says the
// session ran as it began, not as it ended: a line that landed twenty-nine
// seconds before it began is still owed the session, which is woken as it
// parks, however long the judgement took.
#[tokio::test(start_paused = true)]
async fn a_line_counts_as_taken_by_when_the_judgement_that_read_its_session_began() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let (hold, wake, _) = hold_of(&shared);
    rests(&hold, false);
    let session = connects(&shared, &holdings, Some(500));
    said_as(&session, "listening").expect("it is present, idle");
    shared.read_sessions();
    let asked = lands(&shared, &line(1, "@3WRKR5", "question")).await;
    tokio::time::advance(Duration::from_secs(29)).await;

    let (begun, begins) = std::sync::mpsc::channel();
    let reads_held = shared.store.hold_presences(begun);
    let judging = shared.clone();
    let judged = tokio::task::spawn_blocking(move || judging.read_sessions());
    begins.recv().expect("the judgement reads the presences");
    tokio::time::advance(Duration::from_secs(2)).await;
    drop(reads_held);
    judged.await.expect("the judgement ends");

    said_as(&session, "parked").expect("it is present, parked");
    rests(&hold, true);
    session.leave();
    looked(&shared).await;
    assert_eq!(woken_for(&wake), Some(asked));
}

// A store holds every line its machine ever took, and a node that finds
// nothing kept beside its holds, as the first of this build to start on a
// worker does, can't tell which of them a node before it settled. It wakes
// no session for any its store held as it started, which it says, and keeps
// a floor from then on, so the node started after it wakes for what landed
// while none ran, and for no line sent more than ten minutes before that
// floor, as any node started does.
#[tokio::test]
async fn a_node_with_nothing_kept_beside_its_holds_judges_no_line_its_store_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (before, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&before);
    fs::remove_file(before.held.join("roused")).expect("the node before kept a floor");
    kept(&before, &sent(660_000, &["@3WRKR5"]));
    // Round council-20261206T222456442-000068 (F5, F15): one sent a
    // second before this start, which only the rule for a first
    // start passes over.
    let recent = kept(&before, &sent(1_000, &["@3WRKR5"]));

    let apart = tempfile::tempdir().expect("a temporary folder");
    let shared = started_again(apart.path(), &before).await;
    shared.read_sessions();
    assert!(
        !wake.exists(),
        "a first node woke a seat for a line its store held"
    );
    let passed = "wakes no seat for the 2 lines its store held as it started";
    assert_eq!(says(passed), 1);

    // The node after it wakes for what landed while none ran, and
    // for the one sent in the ten minutes before that first start,
    // the older of the two, which no node settled; never for the one
    // sent eleven minutes before it.
    kept(&shared, &sent(0, &["@3WRKR5"]));
    let later = tempfile::tempdir().expect("a temporary folder");
    let third = started_again(later.path(), &shared).await;
    third.read_sessions();
    assert_eq!(woken_for(&wake), Some(recent));
}

// What a node settled chooses which sessions the node after it wakes, so it
// is trusted only where a wake file is: in a folder of holds that is the
// node's account's alone. One another account may write is read as none,
// which is said.
#[tokio::test]
async fn what_was_settled_is_read_only_in_a_folder_of_holds_that_is_the_nodes_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (before, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&before);
    kept(&before, &sent(1_000, &["@3WRKR5"]));
    let open = |mode| {
        fs::set_permissions(&before.held, fs::Permissions::from_mode(mode))
            .expect("the folder of holds is set");
    };
    open(0o770);
    let apart = tempfile::tempdir().expect("a temporary folder");
    let shared = started_again(apart.path(), &before).await;
    open(0o700);
    shared.read_sessions();
    assert!(
        !wake.exists(),
        "a floor read where another account may write chose a wake"
    );
    let unread = "what the node before settled for its seats can't be read";
    assert_eq!(says(unread), 1);
}

// A file that reads, and doesn't open with a floor, is no record: a
// node starts on it as a first one does, and says which it found,
// since the next look writes over it. A floor further back than any
// clock reads is taken as it stands.
#[tokio::test]
async fn what_was_settled_that_opens_with_no_floor_is_said_and_one_far_back_is_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (before, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&before);
    let asked = kept(&before, &sent(1_000, &["@3WRKR5"]));
    fs::write(before.held.join("roused"), "since 12\n").expect("no floor");
    let apart = tempfile::tempdir().expect("a temporary folder");
    started_again(apart.path(), &before).await;
    assert!(
        !wake.exists(),
        "a node with no floor woke for a stored line"
    );
    let unopened = "what the node before settled for its seats doesn't open with its floor";
    assert_eq!(says(unopened), 1);

    let far = format!("until {}\n", i64::MIN);
    fs::write(before.held.join("roused"), far).expect("a floor far back");
    let later = tempfile::tempdir().expect("a temporary folder");
    started_again(later.path(), &before).await;
    assert_eq!(woken_for(&wake), Some(asked));
}

// What a node settled can be neither read nor written where
// something else stands in its file's place. The node started there
// says each once, however often it looks, starts as a first one
// does, waking no session for a line its store held, and wakes its sessions
// for each that lands after all the same.
#[tokio::test]
async fn a_node_that_can_keep_nothing_beside_its_holds_says_so_once_and_wakes_all_the_same() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (before, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&before);
    let settled = before.held.join("roused");
    fs::remove_file(&settled).expect("the node before kept a floor");
    fs::create_dir(&settled).expect("a folder stands in its place");
    kept(&before, &sent(1_000, &["@3WRKR5"]));

    let apart = tempfile::tempdir().expect("a temporary folder");
    let shared = started_again(apart.path(), &before).await;
    for _ in 0..3 {
        shared.read_sessions();
    }
    assert!(!wake.exists(), "a first node woke a seat for an old line");
    let asked = lands(&shared, &sent(0, &["@3WRKR5"])).await;
    shared.read_sessions();
    assert_eq!(woken_for(&wake), Some(asked));
    let unread = "what the node before settled for its seats can't be read";
    let unkept = "what this node settled for its seats isn't kept";
    assert_eq!((says(unread), says(unkept)), (1, 1));
}
