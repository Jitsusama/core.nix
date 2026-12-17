//! The holds that still ran as a node started again: the book asks
//! of each once its holder no longer runs.

use serde_json::{Value, json};

use super::ended::{BESIDE, LEFT, LEFT_EARLY, ended, looks_while};
use super::*;

// A holder outlives its node, and the node that began a hold is the
// one process handed its holder's end. So a hold that still ran as
// a node started again, and ended later, was told by nobody: the
// book keeps each such hold from its first look, and asks what its
// holder kept once that holder no longer runs.
#[test]
fn a_hold_that_still_ran_says_its_end_once_its_holder_is_gone() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);

    let first = looks_while(&starts, LEFT.0, &[LEFT.1], &[]);
    let gone = looks_while(&starts, LEFT.0, &[], &[(LEFT.1, LEFT_EARLY)]);

    assert_eq!(
        first,
        Vec::<String>::new(),
        "a hold whose holder still runs is asked of nothing: it keeps no end yet"
    );
    assert_eq!(
        gone,
        [LEFT.1],
        "the look after its holder is gone asks of the hold"
    );
    assert_eq!(
        ended(&starts, LEFT),
        [json!({"after_ms": 4_000, "exit": 78})],
        "and its start says the end its holder kept"
    );
}

// A hold is asked of once: at the first look where its holder was
// gone by then, and else at the first look after its holder is gone.
// While its holder runs it is asked of nothing, whatever is kept,
// and a hold asked of with nothing kept is asked of no more.
#[test]
fn a_hold_is_asked_of_once_however_often_the_book_looks() {
    let (_dir, starts) = book();
    started(&starts, asked(By::Person, NOW), LEFT.0, LEFT.1);
    started(&starts, asked(By::Person, NOW + 1), BESIDE.0, BESIDE.1);
    let both = [(LEFT.1, LEFT_EARLY), (BESIDE.1, LEFT_EARLY)];

    let first = looks_while(&starts, LEFT.0, &[LEFT.1], &[]);
    let still = looks_while(&starts, LEFT.0, &[LEFT.1], &both);
    let gone = looks_while(&starts, LEFT.0, &[], &[]);
    let after = looks_while(&starts, LEFT.0, &[], &both);

    assert_eq!(
        first,
        [BESIDE.1],
        "the first look asks of the hold whose holder is gone, and not of the one \
         whose holder runs"
    );
    assert_eq!(
        still,
        Vec::<String>::new(),
        "a look while its holder still runs asks of neither: one was asked of, and \
         the other's holder keeps its end as it goes"
    );
    assert_eq!(
        gone,
        [LEFT.1],
        "the first look after its holder is gone asks of the hold that still ran"
    );
    assert_eq!(
        after,
        Vec::<String>::new(),
        "each hold was asked of once, so a look after asks of nothing"
    );
    assert_eq!(
        (ended(&starts, LEFT), ended(&starts, BESIDE)),
        (vec![Value::Null], vec![Value::Null]),
        "a hold asked of while nothing was kept says no end by a later look"
    );
}
