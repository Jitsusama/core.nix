//! What a machine says of a told carry dated ahead of its clock,
//! and of none told.
//!
//! A machine asked to start a session that arrives from a sibling
//! reads the carries the end that made it told. One dated further
//! ahead than two clocks may stand apart lets nothing, and why goes
//! back to the machine that asked, where "this machine" is the
//! asker's own. So the clock is said by the name of the machine that
//! judges, the one the judging is handed; and where nothing it read
//! says the carry was told, that too is said by that name, where
//! "here" would be the asker's own.

use super::*;

// The standing case judges on skiff. Judged on osprey, the clock is
// osprey's: the name is the one handed and no other.
#[test]
fn a_told_carry_dated_ahead_says_whose_clock_by_the_judging_machines_name() {
    let now: jiff::Timestamp = "2026-12-05T12:00:00Z".parse().expect("a time");
    let mut line = makers_line("2026-12-05T12:06:00Z");
    line["to"] = json!("osprey");
    let told = BTreeMap::from([("kestrel".to_owned(), vec![line])]);
    let asked = arrival_as(None);
    let let_by = crate::carry::told_by_its_maker(&told, &asked, "osprey", now);
    let why = format!(
        "the carry of {QUEST} from tern that the end that made osprey told of is dated more \
         than five minutes ahead of osprey's clock"
    );
    assert_eq!(let_by, Err(why), "why names the machine whose clock it is");
}

// The standing cases judge on skiff. Judged on osprey, with nothing
// told of the carry, the machine that read nothing is osprey: the
// name is the one handed and no other.
#[test]
fn no_carry_told_says_which_machine_read_none_by_the_judging_machines_name() {
    let now: jiff::Timestamp = "2026-12-05T12:00:00Z".parse().expect("a time");
    let told = BTreeMap::new();
    let asked = arrival_as(None);
    let let_by = crate::carry::told_by_its_maker(&told, &asked, "osprey", now);
    let why = format!(
        "nothing osprey read says the end that made it told of a carry of {QUEST} from tern \
         to it"
    );
    assert_eq!(let_by, Err(why), "why names the machine that read none");
}
