//! A field a source's reader says that this machine's table names
//! none for: left out, the rest of its line kept, and said once a
//! saying, so a reader can grow a field before every machine's table
//! names it, and a machine whose table is older still tells its cells
//! the fields it knows. Its value is never kept nor told; a named field
//! holding what its kind may not still refuses the line whole.

use super::*;

/// What `found` was told of its lines, as a reader reads it back.
fn counts(found: &Found) -> (usize, usize, Vec<&str>) {
    let why = found.why.iter().map(String::as_str).collect();
    (found.moved, found.refused, why)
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
