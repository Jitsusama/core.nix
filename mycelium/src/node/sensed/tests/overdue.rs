//! A unit whose receptor has stopped saying it, though a sense still
//! stands on it: a reader that fails, or is held back, leaves the tray
//! as its last round read it, so what the tray holds is as old as that
//! round, and a sense newly taken waits for the next.

use super::*;

/// BBBBBB, kept by `bbbbbb`, sensing `change`, which tern's receptor
/// says at a minute and at two, holding what `said` gives.
fn read_twice(tray: &Tray, change: &str, said: &dyn Fn() -> Value) {
    tray.stand(&cells(&[("bbbbbb", cell("BBBBBB", &[change]))]), 1_000);
    found(tray, &[said()], 60);
    found(tray, &[said()], 120);
}

// A sense taken beside one whose reader had failed was told at once
// what the tray held, as old as the reader's last good round, and so
// a cell acted on a head the branch had left.
#[test]
fn a_sense_taken_where_its_receptor_has_stopped_waits_for_its_next_saying() {
    let tray = tray();
    let change = format!("{TERN}/12");
    let said = || line(12, json!({"state": "open", "head": "1f0e2d3"}));
    read_twice(&tray, &change, &said);
    let each = [
        ("aaaaaa", cell("AAAAAA", &[&change])),
        ("bbbbbb", cell("BBBBBB", &[&change])),
    ];
    tray.stand(&cells(&each), 600_000);
    assert_eq!(
        read(&tray, 0)[0]["told"],
        json!([]),
        "eight minutes past a receptor that said it each minute, the tray is told to no new sense"
    );
    let taken = tray.seq();
    let again = found(&tray, &[said()], 660);
    assert_eq!(
        again.fed,
        BTreeSet::from(["AAAAAA".to_owned()]),
        "its receptor's next saying feeds the sense that waited, and nobody else"
    );
    assert_eq!(
        read(&tray, taken)[0]["told"][0]["at"],
        json!("1970-01-01T00:11:00Z"),
        "with how the change stands as of that saying"
    );
}
