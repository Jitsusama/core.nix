//! A session told a carry one program asked is told no second that
//! another program asks while the first is on its way: so a node
//! that takes over a machine's emptying from one that fell silent
//! begins no carry of a session the first already has in flight.

use super::*;

// The first emptier's program has skiff's session told a carry to
// tern. A second emptier's program, another unit, asks the same
// session carried to heron before the first has landed, failed or
// stood stuck: it is refused, and the session is told once.
#[tokio::test]
async fn a_session_one_programs_carry_has_in_flight_is_told_no_second_by_another_program() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let end = as_its_links_end(dir.path(), &machine);
    let first = answered(&end, Ok(asks("tern"))).await;
    let second = asked((QUEST, "heron"), "kestrel", ("second-mover.service", WHY));
    let again = answered(&end, Ok(second)).await;
    stops(&machine);
    assert!(
        matches!(first, Answer::Ok(Response::Carried(_))),
        "the control: the first program's carry is told: {first:?}"
    );
    let why = refused(&again);
    assert!(
        why.contains("7WRKR1 was told a carry to tern") && why.ends_with("is told no other yet"),
        "wanted the second program's carry refused for the one in flight: {again:?}"
    );
    let steers = told_its_session(dir.path());
    assert_eq!(
        steers.len(),
        1,
        "wanted its session told once, of the first carry alone: {steers:?}"
    );
}
