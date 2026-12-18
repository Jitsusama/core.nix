//! What a record set aside by a look and taken again marks as moved,
//! by whether its cell had it: only a field that moved while it waited
//! where its cell asked on past it; that and each field it marked
//! before where an answer showed it and no ask came after, as a wait
//! that ends leaves it, so a move told and never had is told again,
//! once, and the next look marks only what moved.

use super::again::{other, sense};
use super::unread::shown;
use super::*;

/// AAAAAA, kept by `aaaaaa`, saying [`sense`] where `says`, and
/// BBBBBB beside it saying the same the whole while, so the change
/// is followed while AAAAAA's record is set aside.
fn sensing(says: bool) -> BTreeMap<String, Cell> {
    let said = sense();
    let its: &[&str] = if says { &[said.as_str()] } else { &[] };
    cells(&[("aaaaaa", cell("AAAAAA", its)), other(&said)])
}

/// A tray whose two cells are told change 12 opened with its checks
/// pending, and then that its checks passed, so AAAAAA's record
/// marks `checks` alone.
fn told_checks_passed() -> Tray {
    let tray = tray();
    tray.stand(&sensing(true), 1_000);
    let opened = json!({"state": "open", "checks": "pending"});
    found(&tray, &[line(12, opened)], 2);
    found(&tray, &[line(12, json!({"checks": "passing"}))], 3);
    tray
}

/// Has a look set AAAAAA's record aside, its sense judged wanted
/// still, the change's `moved` come meanwhile, and the next look take
/// it again: the fields the record then marks of the change.
fn marked_after_a_look(tray: &Tray, moved: Value, at: i64) -> Value {
    let wanted = BTreeSet::from([("aaaaaa".to_owned(), "sense@1".to_owned())]);
    tray.stand_asked(&sensing(false), &wanted, at * 1000);
    found(tray, &[line(12, moved)], at + 1);
    let count = tray.seq();
    tray.stand(&sensing(true), (at + 2) * 1000);
    let told = read(tray, count);
    assert_eq!(told.len(), 1, "taken again past the count: {told:?}");
    told[0]["told"][0]["changed"].clone()
}

#[test]
fn a_record_its_cell_had_marks_only_the_field_that_moved_while_it_waited() {
    let tray = told_checks_passed();
    let had = read(&tray, 0);
    assert_eq!(had[0]["told"][0]["changed"], json!(["checks"]), "{had:?}");

    assert_eq!(
        marked_after_a_look(&tray, json!({"state": "merged"}), 4),
        json!(["state"]),
        "its cell had the checks' move, so only the state is told"
    );
}

#[test]
fn a_record_shown_and_never_asked_past_carries_its_marks_once_and_then_marks_alone() {
    let tray = told_checks_passed();
    let ended = shown(&tray, 0);
    assert_eq!(ended.len(), 1, "a wait's answer shows it, and none asks on");

    assert_eq!(
        marked_after_a_look(&tray, json!({"state": "merged"}), 4),
        json!(["checks", "state"]),
        "the checks' move it was told and never had is told with the state's"
    );
    assert_eq!(
        marked_after_a_look(&tray, json!({"checks": "failing"}), 7),
        json!(["checks"]),
        "once had, the state's mark goes, and the next look tells only what moved"
    );
}
