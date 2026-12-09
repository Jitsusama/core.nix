//! A rest asked of a machine while something is asked of it over its
//! link: no way takes it, so the link isn't dropped under what it
//! carries.

use super::*;

// VTE40Q on the head that lets links rest (b3aa3ba7): a rest is asked
// on what a look read, and a start placed after that reading lost its
// link under it, since the way that took the rest looked at nothing
// again. What is asked of a machine says so for as long as it is
// unanswered, and a rest asked meanwhile is taken back, said once.
#[test]
fn a_rest_asked_while_something_is_asked_of_the_machine_is_taken_by_no_way() {
    let at_rest = AtRest::default();
    let first = at_rest.asked_of("wren");
    let second = at_rest.asked_of("wren");

    assert!(at_rest.ask("wren", "nothing is on it"), "its rest is asked");
    assert_eq!(at_rest.taken("wren", 7), None, "and taken by no way");
    assert!(!at_rest.rests("wren"), "so it rests not");
    let line = "wren's link is not let rest: something is asked of it now";
    let said = crate::lines::said();
    assert_eq!(
        said.iter().filter(|one| *one == line).count(),
        1,
        "said once: {said:?}"
    );

    drop(first);
    assert!(at_rest.ask("wren", "nothing is on it"), "asked afresh");
    assert_eq!(at_rest.taken("wren", 8), None, "one ask stands yet");
    drop(second);
    assert!(at_rest.ask("wren", "nothing is on it"));
    let rest = at_rest
        .taken("wren", 9)
        .expect("nothing is asked of it now");
    assert_eq!(rest.since, 9);
    assert!(at_rest.rests("wren"), "and it rests");
    assert_eq!(
        at_rest.taken("gull", 9),
        None,
        "a machine nothing was asked of and no rest was asked of takes none"
    );
}
