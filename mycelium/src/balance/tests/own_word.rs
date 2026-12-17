//! A room that says what it is past is taken at its word: a reading
//! judges its pressure only where it says none.

use super::{load, machine, now, read};
use crate::balance::Flag;
use crate::room::Limit;

/// Past no limit.
const NONE: [Limit; 0] = [];

/// A machine pressed on its processors, with most of its memory free,
/// whose room says it is past `over`.
fn pressed(over: Option<Vec<Limit>>) -> crate::facts::Machine {
    let mut osprey = machine("osprey", 96, 384, 300, 86.0, 40);
    osprey.room.as_mut().expect("a room").over = over;
    osprey
}

#[test]
fn a_pressed_machine_whose_room_says_it_is_past_nothing_is_not_over() {
    let said = load(&pressed(Some(Vec::new())), &[], now());
    assert_eq!(
        (said.over, said.past.as_slice()),
        (false, NONE.as_slice()),
        "its own node weighed its load and said none: {said:?}"
    );
    let unsaid = load(&pressed(None), &[], now());
    assert_eq!(
        (unsaid.over, unsaid.past.as_slice()),
        (true, [Limit::Cpu].as_slice()),
        "one that says none is judged by its pressure: {unsaid:?}"
    );
}

#[test]
fn no_processor_is_said_spent_where_the_room_is_past_none() {
    let spent = |over: Option<Vec<Limit>>| {
        let realm = [pressed(over), machine("kestrel", 16, 64, 50, 4.6, 20)];
        let flags = read(&realm, &[], now()).flags;
        flags.contains(&Flag::Stranded {
            machine: "osprey".to_owned(),
            spent: "processor".to_owned(),
        })
    };
    assert!(
        !spent(Some(Vec::new())),
        "runs held to their share strand no processor"
    );
    assert!(
        spent(Some(vec![Limit::Cpu])),
        "past its processors with its memory free"
    );
    assert!(spent(None), "pressed, and its room says nothing of it");
}
