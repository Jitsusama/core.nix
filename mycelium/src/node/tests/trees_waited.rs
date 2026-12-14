//! The tests of a carry's starts waiting for a link that dropped:
//! the looks ahead of such a start weigh it as its placing will, by
//! its count and by the bookings a carry's own line lends it, so a
//! quest's own trees bound for a machine holding all it may wait for
//! the next dial as any start does, and are asked of it once its
//! link is back.

use super::trees_laid::{carrying_to_tern_filled, starts_counted};
use super::*;

/// Has tern, which `skiff` carries to, read out of reach on a link
/// that dropped this moment, as a start naming it finds it between
/// two dials.
fn terns_link_dropped(skiff: &Shared<Memory>) {
    let known = skiff.store.machines();
    let mut tern = (known.into_iter())
        .find(|one| one.name == "tern")
        .expect("skiff knows tern");
    tern.state = Readiness::Unreachable;
    skiff.store.put_machine(&tern).expect("tern is kept");
    let now = jiff::Timestamp::now().as_millisecond();
    skiff.store.mark_ended("tern", now).expect("its ending");
}

/// Whether the log says a start waited for tern's dropped link.
fn waited_for_terns_link() -> bool {
    // Each line of a wait goes on «, and»; the one that says a
    // start is placed without waiting goes on «, so».
    let waited = "for tern's link, which dropped lately, and ";
    (crate::lines::said().iter()).any(|line| line.contains("waited") && line.contains(waited))
}

// What stood before our council's finding below, kept by it: a
// start waits for a dropped link only where being out of reach is
// all that keeps it from the machine it names. A session's arrival
// takes a session's room, so one bound for a tern that holds all
// it may waits for no link: the dial mends nothing of the count.
#[tokio::test(start_paused = true)]
async fn a_sessions_arrival_waits_for_no_dropped_link_to_a_machine_holding_all_it_may() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern_filled(dir.path(), true).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "HARBOR", "tern", jiff::SignedDuration::ZERO);
    // A start of the carry began already, as where its trees wait
    // below, so the session asked is all that differs.
    let starts = starts_counted(&shared);
    starts.asking();
    starts.sent();
    starts.answered(true);
    terns_link_dropped(&shared);
    let answer = harbours_arrival_answered(&shared, agent, Some("HARBOR"), "s-harbour").await;
    assert!(
        answer.starts_with("refused: ") && !waited_for_terns_link(),
        "refused with no wait for tern's link: {answer}, {:?}",
        crate::lines::said()
    );
}

// What our council (000222) found: the look ahead of a start that
// decides whether it waits for a dropped link weighed the trees as
// a session, so with tern holding all it may a link that dropped
// between a carry's two starts failed the trees at once, where any
// start with room waits for the next dial. The look weighs a start
// as its placing will: the trees of a carry kept here, a start of
// which began, wait for tern's link.
#[tokio::test(start_paused = true)]
async fn the_trees_of_a_carry_kept_here_wait_for_a_dropped_link_to_a_machine_holding_all_it_may() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern_filled(dir.path(), true).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "HARBOR", "tern", jiff::SignedDuration::ZERO);
    let starts = starts_counted(&shared);
    starts.asking();
    starts.sent();
    starts.answered(true);
    terns_link_dropped(&shared);
    let answer = harbours_arrival_answered(&shared, agent, Some("HARBOR"), HARBOURS_QUEST).await;
    assert!(
        waited_for_terns_link(),
        "the trees' start waits for tern's link: {answer}, {:?}",
        crate::lines::said()
    );
}

/// Has tern, whose link `skiff` saw drop, read ready again, as the
/// next dial leaves it.
fn terns_link_back(skiff: &Shared<Memory>) {
    let known = skiff.store.machines();
    let mut tern = (known.into_iter())
        .find(|one| one.name == "tern")
        .expect("skiff knows tern");
    tern.state = Readiness::Ready;
    skiff.store.put_machine(&tern).expect("tern is kept");
}

/// Has tern's link come back a second and a half on, the clock
/// running again from then, so what is asked once it is back is
/// bounded by time and not by idle turns.
async fn terns_link_back_soon(skiff: &Shared<Memory>) {
    tokio::time::sleep(Duration::from_millis(1500)).await;
    terns_link_back(skiff);
    tokio::time::resume();
}

// What our council (000225) found the test above left unproved: it
// shows a wait was said, not that waiting gets the trees laid. Once
// tern's link is back the trees that waited for it are asked of
// tern, which holds all it may, and count no start there beside
// the first.
#[tokio::test(start_paused = true)]
async fn the_trees_that_waited_for_a_dropped_link_begin_once_it_is_back() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern_filled(dir.path(), true).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "HARBOR", "tern", jiff::SignedDuration::ZERO);
    let starts = starts_counted(&shared);
    starts.asking();
    starts.sent();
    starts.answered(true);
    terns_link_dropped(&shared);
    let trees = harbours_arrival_answered(&shared, agent, Some("HARBOR"), HARBOURS_QUEST);
    let (answer, ()) = tokio::join!(trees, terns_link_back_soon(&shared));
    let said = crate::lines::said();
    assert!(
        said.iter()
            .any(|line| line.contains("waited for tern's link") && line.contains("came back")),
        "the trees' start waited until tern's link came back: {answer}, {said:?}"
    );
    assert!(
        answer.starts_with("Started(") && relayed_to(dir.path(), "tern").len() == 1,
        "and is asked of tern, which holds all it may: {answer}"
    );
    assert_eq!(
        placed_on(&shared, "tern"),
        1,
        "counting none placed on tern beside the first"
    );
}

// What our council (000225) found: the looks ahead of a start read
// its count as its placing will, yet still read the bookings of
// who asks, where the placing reads those the carry's own line
// names. A carry carried on asks as nobody a make knows, so in the
// room its session's own make booked, which no list of agents'
// rooms names, the look found no machine to wait for and the trees
// failed at once on a dropped link. The look reads the carry's
// bookings too.
#[tokio::test(start_paused = true)]
async fn the_trees_of_a_carry_wait_for_a_dropped_link_to_the_machine_its_sessions_make_booked() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern_filled(dir.path(), false).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "HARBOR", "tern", jiff::SignedDuration::ZERO);
    let starts = starts_counted(&shared);
    starts.asking();
    starts.sent();
    starts.answered(true);
    terns_link_dropped(&shared);
    let trees = harbours_arrival_answered(&shared, agent, Some("HARBOR"), HARBOURS_QUEST);
    let (answer, ()) = tokio::join!(trees, terns_link_back_soon(&shared));
    assert!(
        waited_for_terns_link(),
        "the trees' start waits for tern's link: {answer}, {:?}",
        crate::lines::said()
    );
    assert!(
        answer.starts_with("Started(") && relayed_to(dir.path(), "tern").len() == 1,
        "and is asked of tern once its link is back: {answer}"
    );
    let lent = "may be placed as HARBOR";
    assert_eq!(
        (crate::lines::said().iter())
            .filter(|line| line.contains(lent))
            .count(),
        1,
        "and the log says once, at its placing, whose bookings it is placed by"
    );
}

// What our council (000227) found untested: the session's own
// arrival is the start a carry asks first, and the look lends it
// the carry's bookings as it does the trees. Bound for the room
// its make booked, which has a place, it waits for a dropped link
// too, and is asked of that room once its link is back, by the
// carry's line, said once.
#[tokio::test(start_paused = true)]
async fn a_carried_sessions_arrival_waits_for_a_dropped_link_to_the_machine_its_make_booked() {
    let agent = By::Agent(crate::declared::Kind::Fence);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern(dir.path(), Some("HARBOR")).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "HARBOR", "tern", jiff::SignedDuration::ZERO);
    terns_link_dropped(&shared);
    let arrival = harbours_arrival_answered(&shared, agent, Some("HARBOR"), "s-harbour");
    let (answer, ()) = tokio::join!(arrival, terns_link_back_soon(&shared));
    let said = crate::lines::said();
    assert!(
        waited_for_terns_link(),
        "the session's start waits for tern's link: {answer}, {said:?}"
    );
    assert!(
        answer.starts_with("Started(") && relayed_to(dir.path(), "tern").len() == 1,
        "and is asked of tern once its link is back: {answer}"
    );
    assert_eq!(
        (said.iter())
            .filter(|line| line.contains("may be placed as HARBOR"))
            .count(),
        1,
        "by the carry's line, said once at its placing"
    );
}

// What our council (000227) found: the carry's line is read ahead
// of the waits, and whether the room is booked for the address it
// names was read with it and asked no more at the placing. A room
// let go while a start waits for its link, and made again under
// its name by another, is that other's: asked again as the start
// is placed, it takes none by the carry's line, though agent-rooms
// names it by then, and the log says none placed by it.
#[tokio::test(start_paused = true)]
async fn a_machine_another_booked_as_a_start_waited_takes_none_by_the_carrys_line() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern(dir.path(), Some("HARBOR")).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "person", "tern", jiff::SignedDuration::ZERO);
    terns_link_dropped(&shared);
    let booked_anew = async {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        let stays = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24 * 40);
        let mut made = made_by("/usr/bin/lend", "tern", stays);
        made.asker = Some("QUAY".to_owned());
        shared.book_for(&made);
        let socket = dir.path().join("skiff").join("work.sock");
        fs::write(socket.with_file_name(made::AGENTS), "tern\n").expect("named");
        terns_link_back(&shared);
        tokio::time::resume();
    };
    let arrival = harbours_arrival_answered(&shared, By::Person, None, "s-harbour");
    let (answer, ()) = tokio::join!(arrival, booked_anew);
    let said = crate::lines::said();
    // Its link came back, so being out of reach is not what
    // refuses it below.
    assert!(
        said.iter()
            .any(|line| line.contains("waited for tern's link") && line.contains("came back")),
        "the person's start waited until tern's link came back: {answer}, {said:?}"
    );
    assert!(
        answer.starts_with("refused: nowhere: ") && relayed_to(dir.path(), "tern").is_empty(),
        "tern, QUAY's by then, takes no start by HARBOR's line: {answer}"
    );
    assert!(
        !said.iter().any(|line| line.contains("may be placed as")),
        "and the log says none placed by it: {said:?}"
    );
    // The one look this start makes is before tern is booked anew,
    // so this holds the placing alone: it says the line lends nothing.
    assert_eq!(
        said.iter()
            .filter(|line| line.contains("is lent no booking"))
            .count(),
        1,
        "but once, as it is placed, that the line lends nothing: {said:?}"
    );
}
