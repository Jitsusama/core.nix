//! The tests of what a carry's own line lends its arrival
//! ([`Shared::admits_arriving`]): the bookings of the address that
//! line names and nothing wider, so no weighing of the start, early
//! or late, takes a machine for agents that another's make booked; and the
//! log says when a line read ahead of a start's waits lends it nothing at
//! its placing.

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

/// What `skiff` reads of the carry it kept of HARBOR's session: the
/// session and the address its line names.
fn harbours_line() -> (String, String) {
    ("s-harbour".to_owned(), "HARBOR".to_owned())
}

/// Books tern anew for `asker`, as a make of skiff's would once the
/// machine was let go.
fn tern_booked_anew_for(skiff: &Shared<Memory>, asker: &str) {
    let stays = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(24 * 40);
    let mut made = made_by("/usr/bin/lend", "tern", stays);
    made.asker = Some(asker.to_owned());
    skiff.book_for(&made);
}

/// Whether the log says anything of a carry's line, lent or
/// withheld.
fn says_of_the_line(said: &[String]) -> bool {
    said.iter()
        .any(|line| line.contains("is lent no booking") || line.contains("may be placed as"))
}

// Our council's round on the looks ahead (9 December 2026) found
// that what a carry's line lent was a plain asker's bookings, which
// take every room made for agents to share; the look that lent them
// had just asked with no room counted, so the two agreed only while
// nothing was awaited between them. No start that names its one
// machine is weighed again later today, so this holds what is lent
// whatever is put between the two after: it takes a machine booked
// for the line's address, a room or not, and no other booked one.
#[tokio::test]
async fn what_a_carrys_line_lends_takes_no_worker_machine_another_booked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern(dir.path(), Some("HARBOR")).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "person", "tern", jiff::SignedDuration::ZERO);
    let (start, by) = harbours_arrival_weighed(&shared);
    let lent = shared.admits_arriving(&start, &by, the_persons());
    assert_ne!(lent, the_persons(), "HARBOR's line lends the start");
    for for_agents in [false, true] {
        assert!(
            lent.takes(Some("HARBOR"), for_agents, true),
            "what is lent takes a machine HARBOR booked (a room: {for_agents})"
        );
        assert!(
            !lent.takes(Some("QUAY"), for_agents, true),
            "and none QUAY booked, a room for agents or not (a room: {for_agents})"
        );
        assert!(
            !lent.takes(None, for_agents, true)
                && !lent.takes(Some(made::PERSON), for_agents, true),
            "nor one booked for nobody told or for the person (a room: {for_agents})"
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
                    another than HARBOR, which the carry this node kept of it names, and for \
                    no start of who asks it, so it is placed as who asks it alone";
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
// its machine stood unbooked is neither lent nor said withheld.
#[tokio::test]
async fn a_line_to_a_machine_nobody_booked_is_neither_lent_nor_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern(dir.path(), None).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "person", "tern", jiff::SignedDuration::ZERO);
    let (start, by) = harbours_arrival_weighed(&shared);
    assert_eq!(
        by.carried,
        Some(harbours_line()),
        "the line is read all the same"
    );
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

// Our council's round on what a line lends (9 December 2026) found
// nothing held a look ahead to the kind its placing is lent: a
// look lent a plain asker's bookings would wait on a room for
// agents that the placing then refuses. Each look is lent what the
// placing is, and only the placing says so.
#[tokio::test]
async fn a_look_ahead_is_lent_what_the_placing_is_and_says_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern(dir.path(), Some("HARBOR")).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "person", "tern", jiff::SignedDuration::ZERO);
    let (start, by) = harbours_arrival_weighed(&shared);
    assert_eq!(by.carried, Some(harbours_line()), "the line is read");
    let lent = Admits::Lent("HARBOR".to_owned());
    assert_eq!(
        shared.admits_ahead(&start, &by, the_persons()),
        lent,
        "a look is lent HARBOR's bookings alone"
    );
    let said = crate::lines::said();
    assert!(!says_of_the_line(&said), "and says nothing: {said:?}");
    assert_eq!(
        shared.admits_arriving(&start, &by, the_persons()),
        lent,
        "as the placing is"
    );
    let said = crate::lines::said();
    let placed = "the arrival of \"s-harbour\" on tern may be placed as HARBOR, which the carry \
                  this node kept of it names, since tern is booked for no start of who asks it";
    assert_eq!(
        said.iter().filter(|line| line.contains(placed)).count(),
        1,
        "which says it once: {said:?}"
    );
}

// The same round: nothing held the line to a machine its asker's
// own bookings don't take. A room booked anew for who asks, the
// line read ahead of that, is that asker's own: neither lent nor
// said withheld, at a look or at the placing.
#[tokio::test]
async fn a_machine_its_asker_takes_is_neither_lent_nor_said_withheld() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern(dir.path(), Some("HARBOR")).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "person", "tern", jiff::SignedDuration::ZERO);
    let (start, by) = harbours_arrival_weighed(&shared);
    assert_eq!(by.carried, Some(harbours_line()), "the line is read");
    tern_booked_anew_for(&shared, made::PERSON);
    for admits in [
        shared.admits_ahead(&start, &by, the_persons()),
        shared.admits_arriving(&start, &by, the_persons()),
    ] {
        assert_eq!(admits, the_persons(), "tern is the person's own by then");
    }
    let said = crate::lines::said();
    assert!(!says_of_the_line(&said), "so nothing is said: {said:?}");
}

// And a machine made for agents to share is every agent's start's, whoever
// booked it: an agent's arrival there is its asker's to place, the line
// lending and withholding nothing, where the person's is still held from
// it.
#[tokio::test]
async fn a_machine_for_agents_is_an_agent_askers_own_whatever_the_line_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern(dir.path(), Some("HARBOR")).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "person", "tern", jiff::SignedDuration::ZERO);
    let (start, by) = harbours_arrival_weighed(&shared);
    assert_eq!(by.carried, Some(harbours_line()), "the line is read");
    tern_booked_anew_for(&shared, "QUAY");
    let socket = dir.path().join("skiff").join("work.sock");
    fs::write(socket.with_file_name(made::AGENTS), "tern\n").expect("named");
    let an_agents = Admits::Asker("DOCK".to_owned());
    for admits in [
        shared.admits_ahead(&start, &by, an_agents.clone()),
        shared.admits_arriving(&start, &by, an_agents.clone()),
    ] {
        assert_eq!(admits, an_agents, "a room for agents is DOCK's to take");
    }
    let said = crate::lines::said();
    assert!(!says_of_the_line(&said), "so nothing is said: {said:?}");
    assert_eq!(
        shared.admits_arriving(&start, &by, the_persons()),
        the_persons(),
        "and the person's start is lent nothing there"
    );
    let said = crate::lines::said();
    assert!(
        said.iter().any(|line| line.contains("is lent no booking")),
        "which the log says: {said:?}"
    );
}

// What is lent names an address a make told, as an asker's own
// bookings do: a booking for nobody known is nobody's to be lent.
#[test]
fn nothing_is_lent_of_a_booking_for_nobody_known() {
    let lent = Admits::Lent(made::UNKNOWN.to_owned());
    for for_agents in [false, true] {
        assert!(
            !lent.takes(Some(made::UNKNOWN), for_agents, true)
                && !lent.takes(None, for_agents, true),
            "a booking for nobody known lends nothing (a room: {for_agents})"
        );
    }
}

// Our council's round on these pins (10 December 2026) found none
// where the asker's own bookings take a machine still booked for
// the line's address: there the guard decides the kind handed
// back, at a look as at the placing, and a guard that yielded to a
// line that lends would say the room is booked for no start of an
// asker who takes it.
#[tokio::test]
async fn a_machine_the_lines_address_booked_is_still_an_agent_askers_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern(dir.path(), Some("HARBOR")).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "person", "tern", jiff::SignedDuration::ZERO);
    let (start, by) = harbours_arrival_weighed(&shared);
    assert_eq!(by.carried, Some(harbours_line()), "the line is read");
    let socket = dir.path().join("skiff").join("work.sock");
    fs::write(socket.with_file_name(made::AGENTS), "tern\n").expect("named");
    let an_agents = Admits::Asker("DOCK".to_owned());
    assert_eq!(
        shared.admits_ahead(&start, &by, an_agents.clone()),
        an_agents,
        "a look leaves DOCK its own, which take HARBOR's room for agents"
    );
    assert_eq!(
        shared.admits_arriving(&start, &by, an_agents.clone()),
        an_agents,
        "as the placing does"
    );
    let said = crate::lines::said();
    assert!(!says_of_the_line(&said), "and nothing is said: {said:?}");
}

// The same round: a line is read of a machine nobody booked too, so
// one first booked since, for another, is said to lend nothing
// though it was never the line's address's.
#[tokio::test]
async fn a_machine_first_booked_since_the_line_was_read_is_said_to_lend_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _tern) = carrying_to_tern(dir.path(), None).await;
    let _stops = Stops(shared.stopped.clone());
    keeps_harbours_carry(&shared, "person", "tern", jiff::SignedDuration::ZERO);
    let (start, by) = harbours_arrival_weighed(&shared);
    assert_eq!(
        by.carried,
        Some(harbours_line()),
        "the line is read of a machine nobody booked"
    );
    tern_booked_anew_for(&shared, "QUAY");
    assert_eq!(
        shared.admits_ahead(&start, &by, the_persons()),
        the_persons(),
        "a look is lent nothing on tern, QUAY's by then"
    );
    assert_eq!(
        shared.admits_arriving(&start, &by, the_persons()),
        the_persons(),
        "nor is the placing"
    );
    let said = crate::lines::said();
    assert_eq!(
        said.iter()
            .filter(
                |line| line.contains("is lent no booking: tern is booked for another than HARBOR")
            )
            .count(),
        1,
        "which says so once: {said:?}"
    );
}

// And what keeps a line that says the person, or nobody known, from
// the machines booked so is how its address is read: either word,
// whatever its case, is no address, so no line is read of it. What
// is lent has no arm of its own for the person, so a line that read
// as the person's would open the person's machines to an agent.
#[tokio::test]
async fn a_line_naming_the_person_or_nobody_known_lends_no_machine_booked_so() {
    for told in [made::PERSON, made::UNKNOWN] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _tern) = carrying_to_tern(dir.path(), Some(told)).await;
        let _stops = Stops(shared.stopped.clone());
        keeps_harbours_carry_saying(&shared, &[("by", "person"), ("address", told)]);
        let (start, by) = harbours_arrival_weighed(&shared);
        assert_eq!(by.carried, None, "no line is read that says {told:?}");
        let an_agents = Admits::Asker("DOCK".to_owned());
        for admits in [
            shared.admits_ahead(&start, &by, an_agents.clone()),
            shared.admits_arriving(&start, &by, an_agents.clone()),
        ] {
            assert_eq!(
                admits, an_agents,
                "a line saying {told:?} lends nothing on a machine booked for {told:?}"
            );
        }
        let said = crate::lines::said();
        assert!(
            !said.iter().any(|line| line.contains("may be placed as")),
            "and the log says none placed by it: {said:?}"
        );
    }
}
