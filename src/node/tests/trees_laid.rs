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
// Tern is a room agent-rooms names, so each is refused by the count
// and not by its booking.
#[tokio::test]
async fn a_machine_holding_all_it_may_is_asked_no_session_and_no_trees_of_no_carry_kept() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let now = jiff::SignedDuration::ZERO;
    for (what, kept, arriving) in [
        ("a session's arrival", Some(("HARBOR", "tern")), "s-harbour"),
        ("trees of no carry kept", None, HARBOURS_QUEST),
        (
            "trees of a carry kept to another machine",
            Some(("HARBOR", "wren")),
            HARBOURS_QUEST,
        ),
        (
            "trees of a carry another asked",
            Some(("QUAY", "tern")),
            HARBOURS_QUEST,
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _tern) = carrying_to_tern_filled(dir.path(), true).await;
        let _stops = Stops(shared.stopped.clone());
        // A start of the carry went to a link already, so its trees
        // are held from tern by the count alone.
        starts_counted(&shared).sent();
        if let Some((by, to)) = kept {
            keeps_harbours_carry(&shared, by, to, now);
        }
        let answer = harbours_arrival_answered(&shared, agent, Some("HARBOR"), arriving).await;
        assert!(
            answer.starts_with("refused: ")
                && answer.contains(FULL)
                && relayed_to(dir.path(), "tern").is_empty(),
            "{what} is refused tern, which holds all it may, and asked of no link: {answer}"
        );
    }
}
