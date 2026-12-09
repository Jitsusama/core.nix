//! The tests of what a carry's own line lends its arrival
//! ([`Shared::admits_arriving`]): the bookings of the address that
//! line names and nothing wider, so no weighing of the start, early
//! or late, takes a room for agents that another's make booked; and
//! the log says when a line read ahead of a start's waits lends it
//! nothing at its placing.

use super::*;

/// The person's own bookings, as the start of a carry the person
/// asked is told once its asker has ended.
fn the_persons() -> Admits {
    Admits::Asker(made::PERSON.to_owned())
}

/// The arrival of HARBOR's session at tern, as the person's carry
/// asks it, with what `skiff` weighs it by as it is read ahead of
/// its waits.
fn harbours_arrival_weighed(skiff: &Shared<Memory>) -> (Start, WeighedBy) {
    let one = crate::carry::Done {
        session: "s-harbour".to_owned(),
        started_before: None,
    };
    let start = crate::carry::arriving(HARBOURS_QUEST, "skiff", "tern", &one, None);
    let by = WeighedBy {
        counts: skiff.counts_arriving(true, &start),
        carried: skiff.carried_as(true, &start),
    };
    (start, by)
}

// Our council's round on the looks ahead (9 December 2026) found
// that what a carry's line lent was a plain asker's bookings, which
// take every room made for agents to share; the look that lent them
// had just asked with no room counted, so the two agreed only while
// nothing was awaited between them, and a start is weighed again
// after it was asked of its folder's machine. What is lent takes a
// machine booked for the line's address, a room or not, and no
// other booked one.
#[tokio::test]
async fn what_a_carrys_line_lends_takes_no_room_another_booked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern(dir.path(), Some("HARBOR")).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "person", "tern", jiff::SignedDuration::ZERO);
    let (start, by) = harbours_arrival_weighed(&shared);
    let lent = shared.admits_arriving(&start, &by, the_persons());
    assert_ne!(lent, the_persons(), "HARBOR's line lends the start");
    for room in [false, true] {
        assert!(
            lent.takes(Some("HARBOR"), room, true),
            "what is lent takes a machine HARBOR booked (a room: {room})"
        );
        assert!(
            !lent.takes(Some("QUAY"), room, true),
            "and none QUAY booked, a room for agents or not (a room: {room})"
        );
        assert!(
            !lent.takes(None, room, true) && !lent.takes(Some(made::PERSON), room, true),
            "nor one booked for nobody told or for the person (a room: {room})"
        );
    }
}

// The same round: a line read ahead of a start's waits and withheld
// at its placing, the room booked anew meanwhile, left the log
// saying nothing of why the start that had waited for that room was
// then refused it.
#[tokio::test]
async fn the_log_says_a_line_read_ahead_lends_nothing_at_the_placing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern(dir.path(), Some("HARBOR")).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "person", "tern", jiff::SignedDuration::ZERO);
    let (start, by) = harbours_arrival_weighed(&shared);
    let stays = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24 * 40);
    let mut made = made_by("/usr/bin/lend", "tern", stays);
    made.asker = Some("QUAY".to_owned());
    shared.book_for(&made);
    assert_eq!(
        shared.admits_ahead(&start, &by, the_persons()),
        the_persons(),
        "a look ahead is lent nothing on tern, QUAY's by then"
    );
    let said = crate::lines::said();
    assert!(
        !said.iter().any(|line| line.contains("is lent no booking")),
        "and says nothing, a look as it is: {said:?}"
    );
    assert_eq!(
        shared.admits_arriving(&start, &by, the_persons()),
        the_persons(),
        "nor is the placing"
    );
    let said = crate::lines::said();
    let withheld = "the arrival of \"s-harbour\" on tern is lent no booking: tern is booked for \
                    another than HARBOR, which the carry this node kept of it names";
    assert_eq!(
        said.iter().filter(|line| line.contains(withheld)).count(),
        1,
        "the placing says once that the line lends nothing: {said:?}"
    );
    assert!(
        !said.iter().any(|line| line.contains("may be placed as")),
        "and never that it may be placed by it: {said:?}"
    );
}

// A machine nobody booked is every start's, so a line read while
// its room stood unbooked is neither lent nor said withheld.
#[tokio::test]
async fn a_line_to_a_machine_nobody_booked_is_neither_lent_nor_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern(dir.path(), None).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "person", "tern", jiff::SignedDuration::ZERO);
    let (start, by) = harbours_arrival_weighed(&shared);
    assert_eq!(
        shared.admits_arriving(&start, &by, the_persons()),
        the_persons(),
        "the person's own bookings stand"
    );
    let said = crate::lines::said();
    assert!(
        !said
            .iter()
            .any(|line| line.contains("is lent no booking") || line.contains("may be placed as")),
        "and the log says nothing of the line: {said:?}"
    );
}
