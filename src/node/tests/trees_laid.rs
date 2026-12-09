//! The tests of a quest's own trees arriving at a machine that holds
//! all the sessions it may: the second start a whole carry asks of
//! the machine it goes to, which puts trees in place and ends, opening
//! no session. What the node a carry leaves places of it, and what
//! the node it is relayed to starts of it, each by what it can prove.

use super::makers::{BESIDE, Keeps, MAKER, a_room, relayed_as};
use super::starter_said::{arriving, ends_link_with};
use super::*;

/// The quest whose trees are relayed to the room these tests fill.
const QUEST: &str = "QEST-20261107-HARBOR";

/// What a machine holding all it may says of a start it refuses.
const FULL: &str = "holds the 1 sessions it holds at most";

/// Has the room `link` is declare that it holds one session at most.
fn holds_one_at_most(link: &Shared<Memory>) {
    let said = fs::read(&link.declared).expect("it declares");
    let mut said: Value = serde_json::from_slice(&said).expect("it is JSON");
    said["sessions_at_most"] = json!(1);
    fs::write(
        &link.declared,
        serde_json::to_vec(&said).expect("it is JSON"),
    )
    .expect("this machine's declaration is written");
}

/// Skiff, a room holding one session at most whose node placed a
/// start on it a moment ago, as the session's own start of a whole
/// carry is placed before its trees', so it holds all it may; with
/// the start its tests relay and when that start was placed.
fn a_room_filled(dir: &Path) -> (Shared<Memory>, Start, jiff::Timestamp) {
    let (link, fenced) = a_room(dir, Keeps::AsAWorker, false);
    holds_one_at_most(&link);
    let placed = jiff::Timestamp::now();
    link.lock().starts.placed("skiff", placed);
    (link, fenced, placed)
}

// The order of the work (9 December 2026), a bar of the node easing
// itself: a whole carry asks two starts of the machine it goes to,
// its session's and its quest's own trees', and a room with one
// place left took the first and refused the second as full, so the
// session stood there without the trees no session held. The trees'
// arrival opens no session, so the room starts it holding all it
// may, where the end of its link with the machine those words name
// relayed it over a link a key proved, and counts no start for it:
// with the first start's place given back, a session still begins.
#[tokio::test]
async fn a_room_holding_all_it_may_starts_the_quests_own_trees_a_proved_end_relays() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced, placed) = a_room_filled(dir.path());
    ends_link_with(&mut link, dir.path(), MAKER);
    ends_link_with(&mut link, dir.path(), BESIDE);
    let heron = arriving(&fenced, "s-heron", MAKER, Some("WCJQSG"));
    let refused = relayed_as(&link, dir.path(), (MAKER, true, true), heron.clone())
        .await
        .expect_err("a session's arrival is refused a room holding all it may");
    assert!(
        refused.contains(FULL),
        "in the full room's words: {refused}"
    );
    for (what, marked, by) in [
        ("its maker's order", (MAKER, true, true), Some("WCJQSG")),
        ("its maker's person", (MAKER, true, true), None),
        (
            "a room beside's order",
            (BESIDE, true, false),
            Some("WCJQSG"),
        ),
        ("a room beside's person", (BESIDE, true, false), None),
    ] {
        let trees = arriving(&fenced, QUEST, marked.0, by);
        let began = relayed_as(&link, dir.path(), marked, trees).await;
        assert!(
            began.is_ok(),
            "the trees of {what} begin in a room holding all it may: {began:?}"
        );
    }
    let refused = relayed_as(&link, dir.path(), (MAKER, true, true), heron.clone())
        .await
        .expect_err("a session's arrival is refused it still");
    assert!(
        refused.contains(FULL),
        "in the full room's words: {refused}"
    );
    link.lock().starts.unplaced("skiff", placed);
    let began = relayed_as(&link, dir.path(), (MAKER, true, true), heron).await;
    assert!(
        began.is_ok(),
        "the trees' starts counted none, so with the first's place given back a session \
         begins: {began:?}"
    );
}

// The same order: the words of a start prove nothing of who carried
// it, so a room holding all it may starts no trees but those the
// machine their words name relayed, by the end holding this node's
// claim on that machine, over a link a key proved, word for word.
// Each of the rest is refused as full, as it was.
#[tokio::test]
async fn a_room_holding_all_it_may_starts_no_trees_relayed_any_other_way() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, fenced, _placed) = a_room_filled(dir.path());
    ends_link_with(&mut link, dir.path(), MAKER);
    let trees = |from: &str| arriving(&fenced, QUEST, from, Some("WCJQSG"));
    let mut shaped = trees(MAKER);
    shaped.command.push("one word more".to_owned());
    for (what, marked, start) in [
        ("no key proved", (MAKER, false, true), trees(MAKER)),
        ("no claim held on", (BESIDE, true, false), trees(BESIDE)),
        (
            "they left another than",
            (MAKER, true, true),
            trees("kestrel"),
        ),
        (
            "they name in other letters",
            (MAKER, true, true),
            trees("TERN"),
        ),
        ("only shaped as from", (MAKER, true, true), shaped),
    ] {
        let refused = relayed_as(&link, dir.path(), marked, start)
            .await
            .expect_err("it is refused a room holding all it may");
        assert!(
            refused.contains(FULL),
            "trees {what} {marked:?} are refused in the full room's words: {refused}"
        );
    }
}

/// Skiff carrying HARBOR's session to tern, a room booked for HARBOR
/// by a make that promised one session at most, on which skiff
/// placed a start a moment ago, as the session's own start is placed
/// before its quest's trees', so tern holds all it may. It counts
/// the starts it asks, as the clone of a node that carries a carry
/// on does. Where `shared_room` says so, agent-rooms names tern, so
/// it takes any agent's start by no carry's line.
async fn carrying_to_tern_filled(
    dir: &Path,
    shared_room: bool,
) -> (Shared<Memory>, tokio::task::JoinHandle<()>) {
    let (mut shared, tern) = carrying_to_tern(dir, Some("HARBOR")).await;
    shared.carry_starts = Some(Arc::default());
    if shared_room {
        let socket = dir.join("skiff").join("work.sock");
        fs::write(socket.with_file_name(made::AGENT_ROOMS), "tern\n").expect("named");
    }
    let stays = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24 * 40);
    let mut made = made_by("/usr/bin/lend", "tern", stays);
    made.asker = Some("HARBOR".to_owned());
    made.sessions_at_most = Some(1);
    shared.book_for(&made);
    shared.lock().starts.placed("tern", jiff::Timestamp::now());
    (shared, tern)
}

/// The count `skiff` keeps of the starts the carry it carries on
/// asked.
fn starts_counted(skiff: &Shared<Memory>) -> Arc<CarryStarts> {
    skiff.carry_starts.clone().expect("it counts its starts")
}

// The same order, at the node a carry leaves: its placement refused
// the trees' start a machine its own count read as full, before any
// link was asked. Where this node kept the carry those trees are
// of, their start is placed on a machine holding all it may and
// asked of it, once a start of that carrying began, and counts no
// start there beside that one. In the room its session's own make
// booked, and in one agent-rooms names besides.
#[tokio::test]
async fn the_trees_of_a_carry_kept_here_are_asked_of_a_machine_holding_all_it_may() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    for shared_room in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _tern) = carrying_to_tern_filled(dir.path(), shared_room).await;
        let _stops = Stops(shared.stopped.clone());
        keeps_harbours_carry(&shared, "HARBOR", "tern", jiff::SignedDuration::ZERO);
        // Its session's start began there.
        let starts = starts_counted(&shared);
        starts.asking();
        starts.sent();
        starts.answered(true);
        let answer =
            harbours_arrival_answered(&shared, agent, Some("HARBOR"), HARBOURS_QUEST).await;
        assert!(
            answer.starts_with("Started(") && relayed_to(dir.path(), "tern").len() == 1,
            "the trees' start is asked of tern, which holds all it may: {answer}"
        );
        assert_eq!(
            placed_on(&shared, "tern"),
            1,
            "the trees' start counts none placed on tern beside the first"
        );
    }
}

// What our council (000222) found: a start that went to a link is
// no start that began. The room may have refused the session, and
// the trees then went on alone into the room that had turned it
// away. Until a start of the carry began, its trees are weighed as
// any start: where its session's start went to tern's link and
// began nowhere, they are refused a tern holding all it may.
#[tokio::test]
async fn a_carry_whose_start_a_link_took_and_none_began_sends_no_trees_on() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern_filled(dir.path(), true).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "HARBOR", "tern", jiff::SignedDuration::ZERO);
    let starts = starts_counted(&shared);
    starts.asking();
    starts.sent();
    starts.answered(false);
    let answer = harbours_arrival_answered(&shared, agent, Some("HARBOR"), HARBOURS_QUEST).await;
    assert!(
        answer.starts_with("refused: ")
            && answer.contains(FULL)
            && relayed_to(dir.path(), "tern").is_empty(),
        "the trees are refused tern and asked of no link: {answer}"
    );
}

// Found as our council's reading of the full room's words was
// traced: a carry this node carries on whose session's start its
// own placement answered nowhere has sent nothing on, and the node
// brings that session back here once every start it asked was
// answered so. Until a start of the carry left, its trees are
// weighed as any start, and refused the same machine: sent on
// alone they would leave the session closed here and started
// nowhere. So are trees asked before any session, as those of a
// carry that told none are.
#[tokio::test]
async fn a_carry_of_which_nothing_left_sends_no_trees_on_alone() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    for asked in [&["s-harbour", HARBOURS_QUEST][..], &[HARBOURS_QUEST]] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _tern) = carrying_to_tern_filled(dir.path(), true).await;
        let _stops = Stops(shared.stopped.clone());
        keeps_harbours_carry(&shared, "HARBOR", "tern", jiff::SignedDuration::ZERO);
        for arriving in asked {
            let answer = harbours_arrival_answered(&shared, agent, Some("HARBOR"), arriving).await;
            assert!(
                answer.starts_with("refused: ")
                    && answer.contains(FULL)
                    && relayed_to(dir.path(), "tern").is_empty(),
                "the start of {arriving} is refused tern and asked of no link: {answer}"
            );
        }
        assert!(
            starts_counted(&shared).none_left(),
            "nothing of the carry left skiff, so its session is brought back here"
        );
    }
}

// The same order: a session's arrival takes a session's room, so it
// is refused a machine holding all it may, as it was; and so are
// trees no carry kept here brings, whose words alone prove nothing:
// none kept, one kept to another machine, and one another asked.
// The person's carry is ridden by no agent: its trees asked in the
// person's unordered words, or as an order naming the person, are
// refused too. Tern is a room agent-rooms names, so each is refused
// by the count and not by its booking.
#[tokio::test]
async fn a_machine_holding_all_it_may_is_asked_no_session_and_no_trees_of_no_carry_kept() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let now = jiff::SignedDuration::ZERO;
    let ordered = Some("HARBOR");
    for (what, kept, (asked_by, arriving)) in [
        (
            "a session's arrival",
            Some(("HARBOR", "tern")),
            (ordered, "s-harbour"),
        ),
        ("trees of no carry kept", None, (ordered, HARBOURS_QUEST)),
        (
            "trees of a carry kept to another machine",
            Some(("HARBOR", "wren")),
            (ordered, HARBOURS_QUEST),
        ),
        (
            "trees of a carry another asked",
            Some(("QUAY", "tern")),
            (ordered, HARBOURS_QUEST),
        ),
        (
            "trees of the person's carry an agent asks in the person's words",
            Some(("person", "tern")),
            (None, HARBOURS_QUEST),
        ),
        (
            "trees of the person's carry an agent orders as the person",
            Some(("person", "tern")),
            (Some("person"), HARBOURS_QUEST),
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _tern) = carrying_to_tern_filled(dir.path(), true).await;
        let _stops = Stops(shared.stopped.clone());
        // A start of the carry began already, so its trees are held
        // from tern by the count alone.
        let starts = starts_counted(&shared);
        starts.asking();
        starts.answered(true);
        if let Some((by, to)) = kept {
            keeps_harbours_carry(&shared, by, to, now);
        }
        let answer = harbours_arrival_answered(&shared, agent, asked_by, arriving).await;
        assert!(
            answer.starts_with("refused: ")
                && answer.contains(FULL)
                && relayed_to(dir.path(), "tern").is_empty(),
            "{what} is refused tern, which holds all it may, and asked of no link: {answer}"
        );
    }
}

// What our council (000222) found no test held: the person's own
// carry, whose arrival says no order, has its trees asked of a
// machine holding all it may too, where the person asks them.
#[tokio::test]
async fn the_persons_own_trees_are_asked_of_a_machine_holding_all_it_may() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern_filled(dir.path(), true).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "person", "tern", jiff::SignedDuration::ZERO);
    let starts = starts_counted(&shared);
    starts.asking();
    starts.answered(true);
    let answer = harbours_arrival_answered(&shared, By::Person, None, HARBOURS_QUEST).await;
    assert!(
        answer.starts_with("Started(") && relayed_to(dir.path(), "tern").len() == 1,
        "the person's trees are asked of tern, which holds all it may: {answer}"
    );
}
