//! What `disk-guard status` says of routine work the power keeps
//! waiting, from a status file laid by hand.

use crate::cli::{Machine, write_file};

// A guard that rests for the charger left its healthy disk's trash
// and its old count standing with no word of why: the status says
// what routine work waits for, and once three days off the charger
// have passed, how long ago and what goes on a battery since.
#[test]
fn status_says_what_routine_work_waits_for_and_since_when_the_bound_lets_it_go() {
    let machine = Machine::new();
    let at = crate::daemon::wall() - 5.0;
    let bound = format!(r#", "bound_since": {}"#, at - 7200.0);
    let passed = " Three days without a spare moment on the charger passed 2 h ago: upkeep and \
                  the night's count go on a battery over half since, each once it has waited \
                  three days itself.";
    let rows = [
        (
            r#""waits_for": "the charger""#.to_owned(),
            "the charger.",
            "",
        ),
        (
            r#""waits_for": "power saving to end""#.to_owned(),
            "power saving to end.",
            "",
        ),
        (
            format!(r#""waits_for": "the charger"{bound}"#),
            "the charger.",
            passed,
        ),
    ];
    for (routine, waits_for, since) in rows {
        write_file(
            &machine.env.status,
            &format!(
                r#"{{ "version": 2, "heartbeat": {at}, "filesystems": [],
                     "routine": {{ {routine} }} }}"#
            ),
        );
        let (code, out, _) = machine.run("status");
        let says = format!("  Routine work waits for {waits_for}{since}\n");
        assert!(
            code == 0 && out.contains(&says),
            "status ended {code} without {says:?}: {out}"
        );
    }
    write_file(
        &machine.env.status,
        &format!(r#"{{ "version": 2, "heartbeat": {at}, "filesystems": [] }}"#),
    );
    let (code, out, _) = machine.run("status");
    assert!(
        code == 0 && !out.contains("Routine work"),
        "status ended {code} saying routine work waits of a guard that says no such thing: {out}"
    );
}
