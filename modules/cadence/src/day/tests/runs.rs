//! Cases over which runs the day leaves out of its failed units, on the
//! journal of 17 December: at 23:00:03Z that day's read told one session
//! twenty things, nineteen of them failures, and none was news to it.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::*;

/// The boot the failures are in.
const BOOT: &str = "9a999d86ba33431a9949f58968d20773";

/// The one-offs an owner line of the machine's lays to their starter's
/// seat, each started by systemd-run with a time limit and no restart.
const LINED_ONE_OFFS: [&str; 7] = [
    "p3w9-disko-lay-own1.service",
    "p3w9-lead-j.service",
    "p3w9-s5o7-du.service",
    "p3w9-stop-632104b.service",
    "p3w9-take-eval-687170.service",
    "p3w9-take-tmp-442102.service",
    "p3w9-took-tell-ac5a.service",
];

/// The programs meant to stay up, held by another line: the first was
/// started more than a day before the day began, so its start isn't
/// read, the second in a one-off's shape, and the third with a restart
/// policy.
const LINED_STANDING: [&str; 3] = [
    "p3w9k-net-tail4.service",
    "p3w9k-holdback-fresh.service",
    "p3w9k-stall-rec2.service",
];

/// The one-offs held only by the session their name carries: five
/// tellers of a lent run.
const TELLERS: [&str; 5] = [
    "pur3w9-asksh-20jef4-b631b1e0.service",
    "pur3w9-asksh-20jef4-e4e5c054.service",
    "pur3w9-asksh-q6msga-50782ed5.service",
    "pur3w9-asksh-q6msga-7b6cebda.service",
    "pur3w9-asksh-q6msga-f48a31fd.service",
];

/// The turns of a timer of their name, held by the name alone too.
const TURNS: [&str; 4] = [
    "pur3w9-disko-read.service",
    "pur3w9-disko-tell.service",
    "pur3w9-eleventh.service",
    "pur3w9-vrrdkc-closerows-fyi.service",
];

/// When the first of the failures was, in microseconds since 1970.
const FIRST: i64 = 1_797_500_000_000_000;

/// The nineteen in the order they failed.
fn nineteen() -> Vec<&'static str> {
    [
        &LINED_ONE_OFFS[..],
        &LINED_STANDING[..],
        &TELLERS[..],
        &TURNS[..],
    ]
    .concat()
}

/// The journal's lines for the nineteen failures, a second apart.
fn failures() -> String {
    let mut lines = String::new();
    for (unit, nth) in nineteen().into_iter().zip(0_i64..) {
        let at = FIRST + nth * 1_000_000;
        let _ = writeln!(
            lines,
            r#"{{"USER_UNIT":"{unit}","USER_INVOCATION_ID":"i{nth}","UNIT_RESULT":"timeout","_BOOT_ID":"{BOOT}","__REALTIME_TIMESTAMP":"{at}"}}"#
        );
    }
    lines
}

/// The starts of systemd-run's the day reads: every one of the nineteen
/// but the program started before the days it reads.
fn runs() -> holders::Runs {
    nineteen()
        .into_iter()
        .zip(0..)
        .filter(|(unit, _)| *unit != LINED_STANDING[0])
        .map(|(unit, nth)| (format!("i{nth}"), unit.to_owned()))
        .collect()
}

/// What the journal keeps of the runs asked of: a restart scheduled for
/// the program started with a restart policy, and the start of each
/// turn's timer, well before any of them failed.
fn kept(asked: BTreeSet<String>) -> holders::Standing {
    let line = |message: &str, unit: &str, at: i64| {
        format!(
            r#"{{"MESSAGE_ID":"{message}","USER_UNIT":"{unit}","_BOOT_ID":"{BOOT}","__REALTIME_TIMESTAMP":"{at}"}}"#
        )
    };
    let mut lines = vec![line(
        crate::units::RESTART_SCHEDULED,
        LINED_STANDING[2],
        FIRST + 60_000_000,
    )];
    for turn in TURNS {
        let timer = turn.replace(".service", ".timer");
        lines.push(line(holders::STARTED, &timer, FIRST - 3_600_000_000));
    }
    holders::Standing::read(asked, &lines.join("\n"))
}

/// How the machine's owner lines hold a unit: both openings of the
/// seat's own script to the seat, as they were laid, or, `shorter` gone,
/// only the opening of what it keeps up.
fn lines(shorter: bool) -> impl Fn(&str) -> HeldBy {
    move |unit: &str| {
        if unit.starts_with("p3w9k-") || (shorter && unit.starts_with("p3w9-")) {
            HeldBy::ALine
        } else if unit.starts_with("pur3w9-") {
            HeldBy::ItsName
        } else {
            HeldBy::Nobody
        }
    }
}

/// The day's read of the nineteen under `held`, the journal asked of
/// what the day asks it of.
fn read(held: &dyn Fn(&str) -> HeldBy) -> Failures {
    let (failed, runs) = (failures(), runs());
    let standing = kept(runs_to_ask(&failed, &runs, held));
    failed_units(&failed, &runs, &standing, held, &Boots::new())
}

/// The names the day files, in order.
fn named(failed: &Failures) -> Vec<&str> {
    failed.named.keys().map(String::as_str).collect()
}

/// The names the day leaves out, in order.
fn left(failed: &Failures) -> Vec<&str> {
    failed.left.iter().map(String::as_str).collect()
}

/// The names of `units` as the day files them, sorted.
fn filed(units: &[&[&str]]) -> Vec<String> {
    let mut names: Vec<String> = units
        .concat()
        .into_iter()
        .map(crate::day::without_pids)
        .collect();
    names.sort();
    names
}

#[test]
fn a_one_off_run_held_only_by_its_name_is_no_failed_unit() {
    let failed = read(&lines(true));
    assert_eq!(
        named(&failed),
        filed(&[&LINED_ONE_OFFS, &LINED_STANDING, &TURNS]),
        "of nineteen failures, the five one-offs their starter's name alone holds \
         weren't left out, or one a line holds or a timer's turn was"
    );
    assert_eq!(
        left(&failed),
        filed(&[&TELLERS]),
        "the one-offs left out weren't kept for the ledger to close their lines by"
    );
}

#[test]
fn an_owner_line_holds_a_one_off_and_its_going_leaves_the_run_to_its_starter() {
    // The seven one-offs stay told while a line lays their opening to a
    // seat, as the first case shows; with that line gone they are
    // nobody's, which the day left out before, and what the other line
    // holds is told whatever its shape.
    let failed = read(&lines(false));
    assert_eq!(
        named(&failed),
        filed(&[&LINED_STANDING, &TURNS]),
        "with the shorter opening's line gone, its one-offs were still told, or a \
         program the other line holds or a timer's turn wasn't"
    );
    assert_eq!(
        left(&failed),
        filed(&[&LINED_ONE_OFFS, &TELLERS]),
        "the runs nobody holds weren't kept beside the one-offs left out"
    );
}

#[test]
fn only_a_run_the_journal_was_asked_of_is_taken_for_a_one_off() {
    let held = lines(true);
    let (failed, runs) = (failures(), runs());
    let asked = runs_to_ask(&failed, &runs, &held);
    assert_eq!(
        asked.iter().cloned().collect::<Vec<_>>(),
        [&TELLERS[..], &TURNS[..]].concat(),
        "the journal wasn't asked of each run its name alone holds, or was asked of \
         one a line holds, one nobody does or one whose start wasn't read"
    );
    // Unread, the journal is asked of none, and all nineteen are told
    // as they were before any was left out.
    let unread = holders::Standing::default();
    let told = failed_units(&failed, &runs, &unread, &held, &Boots::new());
    assert_eq!(
        (told.named.len(), told.left.len()),
        (19, 0),
        "with the journal unread, a run was taken for a one-off"
    );
    // Asked of all but one teller, that one is told.
    let mut most = asked;
    most.remove(TELLERS[0]);
    let told = failed_units(&failed, &runs, &kept(most), &held, &Boots::new());
    assert_eq!(
        left(&told),
        filed(&[&TELLERS[1..]]),
        "a run the journal wasn't asked of was left out"
    );
}

#[test]
fn a_failure_whose_start_wasnt_read_is_asked_of_by_its_start() {
    // A unit that fails all day, each failure a start of its own.
    let all_day: Vec<String> = (0..20)
        .map(|nth| {
            format!(r#"{{"USER_UNIT":"loop-{nth}.service","USER_INVOCATION_ID":"l{nth:02}"}}"#)
        })
        .collect();
    let failed = [
        failures().as_str(),
        r#"{"UNIT":"p3w9-take-eval-11.service","INVOCATION_ID":"s1"}"#,
        r#"{"USER_UNIT":"p3w9-lead-j.service"}"#,
        r#"{"USER_UNIT":"run-p12-i34.service","USER_INVOCATION_ID":"r1"}"#,
        all_day.join("\n").as_str(),
    ]
    .join("\n");
    let asked = starts_unread(&failed, &runs());
    let wanted: BTreeSet<String> = ["i7".to_owned(), "s1".to_owned()]
        .into_iter()
        .chain((0..16).map(|nth| format!("l{nth:02}")))
        .collect();
    assert_eq!(
        asked, wanted,
        "the starts asked of weren't those the day hadn't read, either manager's: one \
         it had read, a failure that says no start or a command pi ran was asked of, \
         or more than sixteen of one name"
    );
    assert_eq!(
        starts_unread(&failed, &holders::Runs::new()).len(),
        20 + 16,
        "with no start read, each failure's start wasn't asked of, a name's sixteen \
         at the most"
    );
}
