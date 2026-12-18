//! A field a source's reader says that this machine's table names
//! none for: left out, the rest of its line kept, and said once a
//! saying, so a reader can grow a field before every machine's table
//! names it, and a machine whose table is older still tells its cells
//! the fields it knows. Its value is never kept nor told; a named field
//! holding what its kind may not still refuses the line whole.

use super::*;

/// Why a line's field `change`, which `threads` has none of, was left
/// out.
const LEFT_OUT: &str = "threads has no field change, left out";

/// What `found` was told of its lines, as a reader reads it back.
fn counts(found: &Found) -> (usize, usize, Vec<&str>) {
    let why = found.why.iter().map(String::as_str).collect();
    (found.moved, found.refused, why)
}

#[test]
fn a_field_the_table_names_none_for_is_left_out_and_the_rest_of_the_line_kept() {
    let tray = tray_of(&table(Some(threads())));
    tray.stand(&one(&[CHANNEL]), 1_000);
    let grown = said(
        THREAD,
        json!({"replies": "2", "change": "words a newer reader says"}),
    );
    let found = found_threads(&tray, &[grown], 61);
    assert_eq!(
        counts(&found),
        (1, 0, vec![LEFT_OUT]),
        "the line is kept, nothing is refused, and the field left out is said"
    );
    let told = read(&tray, 1);
    assert_eq!(
        told[0]["told"][0]["fields"],
        json!({"replies": "2"}),
        "the cell is told what the table names, and nothing of the field left out"
    );
}

#[test]
fn a_field_left_out_is_never_kept_so_saying_it_again_moves_nothing() {
    let tray = tray_of(&table(Some(threads())));
    tray.stand(&one(&[CHANNEL]), 1_000);
    let first = said(THREAD, json!({"replies": "2", "change": "added"}));
    found_threads(&tray, &[first], 61);
    let again = said(THREAD, json!({"replies": "2", "change": "moved"}));
    let found = found_threads(&tray, &[again], 121);
    assert_eq!(
        (found.moved, found.same),
        (0, 1),
        "only what the table names is weighed, so a field left out moves nothing"
    );
    assert_eq!(read(&tray, 2), [json!(null); 0], "and nothing is told");
}

#[test]
fn a_line_whose_every_field_is_left_out_holds_nothing_to_tell_and_is_refused() {
    let tray = tray_of(&table(Some(threads())));
    tray.stand(&one(&[CHANNEL]), 1_000);
    let found = found_threads(&tray, &[said(THREAD, json!({"change": "added"}))], 61);
    assert_eq!(
        counts(&found),
        (0, 1, vec!["threads has no field change"]),
        "a line left with no field is refused, as one with nothing this table names"
    );
}

#[test]
fn a_named_field_holding_what_its_kind_may_not_still_refuses_the_line_whole() {
    let tray = tray_of(&table(Some(threads())));
    tray.stand(&one(&[CHANNEL]), 1_000);
    let wrong = said(
        THREAD,
        json!({"latest": "1796497260.000300", "replies": "a secret", "change": "added"}),
    );
    let found = found_threads(&tray, &[wrong], 61);
    assert_eq!(
        (found.moved, found.refused),
        (0, 1),
        "a value its kind may not hold makes the reader suspect, so nothing of it is kept"
    );
    let told: usize = read(&tray, 0)
        .iter()
        .map(|record| record["told"].as_array().map_or(0, Vec::len))
        .sum();
    assert_eq!(told, 0, "and nothing is told");
}

#[test]
fn a_made_machine_takes_its_makers_line_with_a_field_its_table_names_none_for() {
    let tray = tray_of(&table(Some(threads())));
    tray.stand(&one(&[CHANNEL]), 1_000);
    let grown = said(THREAD, json!({"replies": "4", "change": "added"}));
    let asked = BTreeMap::from([(CHANNEL.to_owned(), crate::declared::Kind::Strict)]);
    let found = tray
        .told_by_maker("threads", &[grown], 61_000, &asked)
        .expect("lines of a source the table says");
    assert_eq!(
        counts(&found),
        (1, 0, vec![LEFT_OUT]),
        "the maker's line goes the road a reader's does"
    );
    assert_eq!(
        read(&tray, 1)[0]["told"][0]["fields"],
        json!({"replies": "4"}),
        "and its cell is told what the table names"
    );
}
