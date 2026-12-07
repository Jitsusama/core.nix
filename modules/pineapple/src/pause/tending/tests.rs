//! What the journal is told of each tend, and how a failure that lasts
//! is rationed in it.

use super::*;
use crate::pause::{Took, Unheld};

const MINUTE: u64 = 60_000;

/// A tend whose resume of `stop-all-1` the Mac couldn't take, for
/// `why`.
fn stuck(why: &str) -> Tended {
    Tended {
        took: vec![resuming("stop-all-1", Some(why))],
        ..Tended::default()
    }
}

/// How here and the Mac took the resume of `stop`, the Mac failing
/// for `why` where one is given.
fn resuming(stop: &str, why: Option<&str>) -> (String, Vec<Took>) {
    let failed = why.map(|why| format!("couldn't resume there: {why}"));
    (
        stop.to_owned(),
        vec![took("here", None), took("mac", failed.as_deref())],
    )
}

fn took(machine: &str, failed: Option<&str>) -> Took {
    Took {
        machine: machine.to_owned(),
        failed: failed.into_iter().map(str::to_owned).collect(),
        recorded: true,
        reached: true,
        realm: None,
    }
}

fn rationed(line: &str, nth: usize) -> String {
    format!(
        "{line}; told again hourly while it fails the same way, line {nth} of at most 4 \
         in the last hour"
    )
}

#[test]
fn a_resume_that_keeps_failing_is_told_hourly_not_each_minute() {
    let mut tending = Tending::default();
    let line = "resuming every session on here and mac; mac couldn't resume there: \
                nowhere, tried again each minute";
    assert_eq!(
        tending.lines(&stuck("nowhere"), 0),
        vec![rationed(line, 1)],
        "a resume that couldn't finish is told, saying how it is rationed"
    );
    let quiet: Vec<String> = (1..60)
        .flat_map(|minute| tending.lines(&stuck("nowhere"), minute * MINUTE))
        .collect();
    assert_eq!(
        quiet,
        Vec::<String>::new(),
        "and not again at each try within the hour"
    );
    assert_eq!(
        tending.lines(&stuck("nowhere"), 60 * MINUTE),
        vec![rationed(line, 1)],
        "an hour on it is told again, the first of that hour"
    );
}

#[test]
fn a_resume_failing_in_words_that_change_costs_four_lines_an_hour() {
    let mut tending = Tending::default();
    let told: Vec<String> = (0..10)
        .flat_map(|minute| tending.lines(&stuck(&format!("try {minute}")), minute * MINUTE))
        .collect();
    assert_eq!(
        (told.len(), told.last().map(|line| line.contains("try 3"))),
        (4, Some(true)),
        "words that count each try are told four times, then held back: {told:?}"
    );
    assert!(
        told[3].ends_with("line 4 of at most 4 in the last hour"),
        "the last says it is: {}",
        told[3]
    );
}

#[test]
fn a_resume_that_finishes_is_told_and_starts_its_failing_afresh() {
    let mut tending = Tending::default();
    tending.lines(&stuck("nowhere"), 0);
    let done = Tended {
        took: vec![resuming("stop-all-1", None)],
        ..Tended::default()
    };
    assert_eq!(
        tending.lines(&done, MINUTE),
        vec!["resuming every session on here and mac".to_owned()],
        "a resume that finished is told plainly"
    );
    assert_eq!(
        tending.lines(&stuck("nowhere"), 2 * MINUTE).len(),
        1,
        "and the same failure after it is told at once, not held back as before"
    );
}

#[test]
fn a_line_told_ahead_of_a_clock_stepped_back_is_told_an_hour_from_the_step() {
    let mut tending = Tending::default();
    tending.lines(&stuck("nowhere"), 100 * MINUTE);
    assert!(
        tending.lines(&stuck("nowhere"), MINUTE).is_empty()
            && tending.lines(&stuck("nowhere"), 60 * MINUTE).is_empty(),
        "a line told later than the clock now reads is held back as one told now"
    );
    assert_eq!(
        tending.lines(&stuck("nowhere"), 61 * MINUTE).len(),
        1,
        "and told again an hour from the step, not from when it was first told"
    );
}

/// What a tend couldn't hold of `realm`'s starts, for `why`.
fn unheld(realm: &str, why: &str) -> Unheld {
    Unheld {
        what: starts_of(realm),
        why: format!("couldn't refuse agents' starts in {realm}: {why}; asked again"),
    }
}

/// A tend that listed agents' starts while `stop` stood and couldn't
/// refuse `realm`'s, for `why`.
fn open_in(stop: &str, realm: &str, why: &str) -> Tended {
    Tended {
        unheld: vec![unheld(realm, why)],
        ..asked(stop, &[])
    }
}

/// A tend that listed agents' starts while `stop` stood, and refused
/// those of `refused` again.
fn asked(stop: &str, refused: &[&str]) -> Tended {
    Tended {
        refused: refused.iter().map(|realm| (*realm).to_owned()).collect(),
        asked_starts: true,
        ..waiting(stop)
    }
}

/// A tend between two asks, as all but one look a minute are: `stop`
/// stands and nothing was asked of agents' starts.
fn waiting(stop: &str) -> Tended {
    Tended {
        stood: vec![stop.to_owned()],
        ..Tended::default()
    }
}

#[test]
fn starts_refused_again_are_told_and_those_that_couldnt_be_are_rationed() {
    let mut tending = Tending::default();
    let open = open_in("stop-all-1", "work", "read-only");
    let line = "<4>couldn't refuse agents' starts in work: read-only; asked again";
    assert_eq!(
        tending.lines(&open, 0),
        vec![rationed(line, 1)],
        "starts that couldn't be refused again are told as a warning, in the words \
         they came in and no others"
    );
    assert!(
        tending.lines(&open, MINUTE).is_empty(),
        "and not at each minute's ask"
    );
    assert!(
        tending.lines(&waiting("stop-all-1"), MINUTE + 1).is_empty()
            && tending.lines(&open, 2 * MINUTE).is_empty(),
        "nor after a look that asked nothing of them"
    );
    let passed = Tended {
        skipped: true,
        ..Tended::default()
    };
    assert!(
        tending.lines(&passed, 2 * MINUTE + 1).is_empty()
            && tending.lines(&open, 3 * MINUTE).is_empty(),
        "nor after a look passed over, which names no stop and says none stands"
    );
    let refused = Tended {
        froze: vec!["work-9.scope".to_owned()],
        ..asked("stop-all-1", &["work", "personal"])
    };
    assert_eq!(
        tending.lines(&refused, 4 * MINUTE),
        vec![
            "paused agents' work started since: work-9.scope".to_owned(),
            "refused agents' starts again in work and personal, open while a stop stands"
                .to_owned(),
        ],
        "starts refused again are told beside the work frozen"
    );
    assert_eq!(
        tending.lines(&open, 5 * MINUTE).len(),
        1,
        "and a failure after they were refused is told afresh"
    );
    assert!(
        tending
            .lines(&asked("stop-all-1", &[]), 6 * MINUTE)
            .is_empty()
            && tending.lines(&open, 7 * MINUTE).len() == 1,
        "as is one after an ask that found them refused already"
    );
    assert_eq!(
        tending.lines(&asked("stop-all-1", &[""]), 8 * MINUTE),
        vec!["refused agents' starts again, open while a stop stands".to_owned()],
        "mycelium's own realm goes unnamed"
    );
}

#[test]
fn starts_let_go_after_each_ask_are_a_warning_told_hourly() {
    let mut tending = Tending::default();
    let again = asked("stop-all-1", &["work"]);
    let plain = "refused agents' starts again in work, open while a stop stands";
    assert_eq!(
        tending.lines(&again, 0),
        vec![plain.to_owned()],
        "starts found open once are told plainly"
    );
    let warned = format!(
        "<4>{plain}, as minutes before: something keeps letting them go, so agents may \
         start in between"
    );
    assert_eq!(
        tending.lines(&again, MINUTE),
        vec![rationed(&warned, 1)],
        "found open at the next ask too, they are a warning that says what it means"
    );
    let stand = asked("stop-all-1", &[]);
    assert!(
        tending.lines(&waiting("stop-all-1"), MINUTE + 1).is_empty()
            && tending.lines(&again, 2 * MINUTE).is_empty(),
        "which the looks between asks don't start afresh"
    );
    assert!(
        tending.lines(&stand, 3 * MINUTE).is_empty()
            && tending.lines(&again, 4 * MINUTE).is_empty()
            && tending.lines(&again, 4 * MINUTE + LET_GO_MS).is_empty(),
        "nor does an ask that finds them refused, as another stop's does between two \
         of this one's, nor minutes without them"
    );
    let later = 4 * MINUTE + 2 * LET_GO_MS + 1;
    assert!(
        tending.lines(&again, later) == [plain.to_owned()]
            && tending.lines(&again, later + MINUTE) == [rationed(&warned, 1)],
        "starts that stayed refused longer than that start over: told plainly, then \
         as a warning told at once"
    );
    let quiet: usize = (16..60)
        .map(|minute| tending.lines(&again, minute * MINUTE).len())
        .sum();
    assert_eq!(quiet, 0, "and not sixty lines an hour");
    let other = asked("stop-all-2", &["work"]);
    assert!(
        tending.lines(&other, 60 * MINUTE) == [plain.to_owned()]
            && tending.lines(&other, 61 * MINUTE) == [rationed(&warned, 1)],
        "another stop's are told for themselves, plainly and then as its own warning"
    );
}

#[test]
fn a_realms_failing_words_hold_back_none_of_another_realms() {
    let mut tending = Tending::default();
    let told: Vec<String> = (0..6)
        .flat_map(|minute| {
            let why = format!("try {minute}");
            tending.lines(&open_in("stop-all-1", "work", &why), minute * MINUTE)
        })
        .collect();
    assert_eq!(told.len(), 4, "one realm's changing words spend its four");
    let both = Tended {
        unheld: vec![unheld("work", "try 6"), unheld("late", "read-only")],
        ..asked("stop-all-1", &[])
    };
    let told = tending.lines(&both, 6 * MINUTE);
    assert!(
        told.len() == 1 && told[0].contains("in late: read-only; asked again"),
        "and another realm, open through the stop since, is still warned of at once: \
         {told:?}"
    );
    let late = open_in("stop-all-1", "late", "read-only");
    assert!(
        tending.lines(&late, 7 * MINUTE).is_empty() && tending.lines(&both, 8 * MINUTE).is_empty(),
        "a realm listed and no longer among those failing keeps its four of the hour, \
         so its failing again isn't a fifth: the other's line stays held back"
    );
    let told = tending.lines(&both, 61 * MINUTE);
    assert!(
        told.len() == 1 && told[0].contains("in work: try 6; asked again"),
        "and is told once the hour has let the first of them go: {told:?}"
    );
}

#[test]
fn a_node_that_fails_and_answers_by_turns_costs_four_lines_an_hour() {
    let mut tending = Tending::default();
    let line = "<4>couldn't refuse agents' starts in work: timed out; asked again";
    let told: Vec<String> = (0..60)
        .flat_map(|minute| {
            let look = if minute % 2 == 0 {
                open_in("stop-all-1", "work", "timed out")
            } else {
                asked("stop-all-1", &[])
            };
            tending.lines(&look, minute * MINUTE)
        })
        .collect();
    assert_eq!(
        told,
        (1..=4).map(|nth| rationed(line, nth)).collect::<Vec<_>>(),
        "each failure after an answer is told in the same words, saying where in the \
         hour's four it stands, and the fifth waits the hour out"
    );
    assert_eq!(
        tending.lines(&open_in("stop-all-1", "work", "timed out"), 60 * MINUTE),
        vec![rationed(line, 4)],
        "which is told once the first is an hour old"
    );
}

#[test]
fn a_realm_failing_now_one_way_and_now_another_spends_one_ration() {
    let mut tending = Tending::default();
    let unlisted = Tended {
        unheld: vec![Unheld {
            what: "starts in work".to_owned(),
            why: "couldn't list agents' starts in work: no answer; listed again".to_owned(),
        }],
        ..asked("stop-all-1", &[])
    };
    let unrefused = open_in("stop-all-1", "work", "read-only");
    let told: Vec<String> = (0..60)
        .flat_map(|minute| {
            let tended = if minute % 2 == 0 {
                &unlisted
            } else {
                &unrefused
            };
            tending.lines(tended, minute * MINUTE)
        })
        .collect();
    assert!(
        told.len() == 2 && told[1].ends_with("line 2 of at most 4 in the last hour"),
        "a node whose list fails one minute and whose hold fails the next is told \
         once for each, not at every ask: {told:?}"
    );
    let mut tending = Tending::default();
    let answers = asked("stop-all-1", &[]);
    let told: Vec<String> = [&unlisted, &unrefused, &answers, &unlisted]
        .into_iter()
        .zip(0..)
        .flat_map(|(tended, minute)| tending.lines(tended, minute * MINUTE))
        .collect();
    assert!(
        told.len() == 3 && told[2].ends_with("line 3 of at most 4 in the last hour"),
        "and once an ask finds neither failing, the older of the two is told when it \
         comes back, though the newer was told since: {told:?}"
    );
}

#[test]
fn a_failure_after_starts_told_refused_is_told_though_the_hours_lines_are_spent() {
    // A realm by its name, and mycelium's own, which goes unnamed.
    for realm in ["late", ""] {
        let mut tending = Tending::default();
        let fails = |minute: u64| open_in("stop-all-1", realm, &format!("try {minute}"));
        let refused = asked("stop-all-1", &[realm]);
        let mut told = |tended: &Tended, minute: u64| tending.lines(tended, minute * MINUTE);
        let first = "line 1 of at most 4 in the last hour";
        let spent: usize = (0..5)
            .map(|minute| told(&fails(minute), minute).len())
            .sum();
        assert_eq!(spent, 4, "five ways of failing in an hour cost four lines");
        let plain = told(&refused, 10);
        let after = told(&fails(11), 11);
        assert!(
            plain.len() == 1
                && !plain[0].starts_with("<4>")
                && after.len() == 1
                && after[0].ends_with(first),
            "the node then takes the hold, told plainly, so starts in {realm:?} that \
             fail after it are told, the hour's four starting over: the journal's last \
             word on them would otherwise be that they are refused: {plain:?} {after:?}"
        );
        let spent: usize = (12..15)
            .map(|minute| told(&fails(minute), minute).len())
            .sum();
        assert_eq!(spent, 3, "which three more ways of failing spend again");
        let warned = told(&refused, 15);
        let after = told(&fails(16), 16);
        assert!(
            warned.len() == 1
                && warned[0].starts_with("<4>refused agents' starts again")
                && after.len() == 1
                && after[0].ends_with(first),
            "as they are told after the warning that something keeps letting them \
             go, which says they are refused too: {warned:?} {after:?}"
        );
        let spent: usize = (17..20)
            .map(|minute| told(&fails(minute), minute).len())
            .sum();
        assert!(
            spent == 3 && told(&refused, 20).is_empty() && told(&fails(21), 21).is_empty(),
            "a warning the hour holds back starts nothing over: the last word on them \
             is then that they fail, and the hour's lines stay four"
        );
    }
}

#[test]
fn work_that_couldnt_be_held_is_rationed_through_the_looks_between_asks() {
    let mut tending = Tending::default();
    let unwritable = Tended {
        unheld: vec![Unheld {
            what: "work".to_owned(),
            why: "couldn't note agents' work: read-only".to_owned(),
        }],
        ..waiting("stop-all-1")
    };
    let told: usize = (0..1_800)
        .map(|look| tending.lines(&unwritable, look * 2_000).len())
        .sum();
    assert_eq!(
        told, 1,
        "a record that can't be written, found so at every look, is told once an hour"
    );
    for what in [
        "work",
        "work's list",
        "timers' list",
        "timers",
        "work's freeze",
    ] {
        let unheld = Tended {
            unheld: vec![Unheld {
                what: what.to_owned(),
                why: "couldn't hold agents' work or timers: refused".to_owned(),
            }],
            ..waiting("stop-all-1")
        };
        let mut tending = Tending::default();
        let told: Vec<String> = [&unheld, &waiting("stop-all-1"), &unheld]
            .into_iter()
            .zip(0..)
            .flat_map(|(tended, look)| tending.lines(tended, look * 2_000))
            .collect();
        assert!(
            told.len() == 2 && told[1].ends_with("line 2 of at most 4 in the last hour"),
            "a look that held the {what} ends it, though no starts were listed, as none \
             are on a machine without mycelium: it is told when it comes back, as each \
             way agents' work and timers couldn't be held is: {told:?}"
        );
    }
}

#[test]
fn a_new_stops_failing_starts_are_told_afresh() {
    let mut tending = Tending::default();
    let first = open_in("stop-all-1", "late", "read-only");
    assert!(
        tending.lines(&first, 0).len() == 1 && tending.lines(&first, MINUTE).is_empty(),
        "a stop's failing starts are told once in the hour"
    );
    let second = open_in("stop-all-2", "late", "read-only");
    assert_eq!(
        tending.lines(&second, 2 * MINUTE).len(),
        1,
        "another stop's, failing in the same words, are told at once: the line held \
         back was the first stop's"
    );
    assert!(
        tending.lines(&second, 3 * MINUTE).is_empty(),
        "and then rationed as the first's were"
    );
    tending.lines(&Tended::default(), 4 * MINUTE);
    assert_eq!(
        tending.lines(&second, 5 * MINUTE).len(),
        1,
        "as they are after a look that found none standing"
    );
}

#[test]
fn a_resume_that_finished_is_told_beside_another_stops_that_keeps_failing() {
    let mut tending = Tending::default();
    tending.lines(&stuck("nowhere"), 0);
    let both = Tended {
        took: vec![
            resuming("stop-all-1", Some("nowhere")),
            resuming("stop-all-2", None),
        ],
        ..Tended::default()
    };
    assert_eq!(
        tending.lines(&both, MINUTE),
        vec!["resuming every session on here and mac".to_owned()],
        "the stop that resumed is told, and the other's failure stays held back"
    );
    let other = Tended {
        took: vec![resuming("stop-all-2", Some("nowhere"))],
        ..Tended::default()
    };
    assert_eq!(
        tending.lines(&other, 2 * MINUTE).len(),
        1,
        "a stop failing as another does is told for itself"
    );
}

/// A look passed over, the pause folder held.
fn passed() -> Tended {
    Tended {
        skipped: true,
        ..Tended::default()
    }
}

/// What looks passed over each half minute from `from` to `to` say.
fn passed_each(tending: &mut Tending, from: u64, to: u64) -> Vec<String> {
    (from..=to)
        .step_by(30_000)
        .flat_map(|at| tending.lines(&passed(), at))
        .collect()
}

/// `over` as it is said where the hour's lines are spent.
fn spent(over: &str) -> String {
    format!(
        "{over}, though the hour's 4 lines of it are spent, so if it comes back within the \
         hour it goes untold"
    )
}

const WHY: &str = "<4>couldn't tend what a stop paused: the pause folder can't be opened";

fn failed() -> io::Result<Tended> {
    Err(io::Error::other("the pause folder can't be opened"))
}

#[test]
fn a_tend_that_keeps_failing_whole_is_told_hourly_and_its_end_once() {
    let mut tending = Tending::default();
    assert_eq!(
        tending.told(&failed(), 0),
        vec![rationed(WHY, 1)],
        "a tend that fails whole is told, saying how it is rationed"
    );
    assert!(
        tending.told(&failed(), 1000).is_empty()
            && tending.told(&Ok(passed()), 2000).is_empty()
            && tending.told(&failed(), 60 * MINUTE - 1).is_empty(),
        "and not at each look after, a look passed over between them or not"
    );
    assert_eq!(
        tending.told(&failed(), 60 * MINUTE),
        vec![rationed(WHY, 1)],
        "but again an hour on"
    );
    assert!(
        tending.told(&failed(), 60 * MINUTE + 1000).is_empty(),
        "and held back again after"
    );
    assert_eq!(
        (
            tending.told(&Ok(Tended::default()), 61 * MINUTE),
            tending.told(&Ok(Tended::default()), 61 * MINUTE + 1000)
        ),
        (vec![TENDED.to_owned()], Vec::new()),
        "the first tend that looks says the failing is over, once, though the looks \
         before it were held back"
    );
    assert_eq!(
        tending.told(&failed(), 62 * MINUTE),
        vec![rationed(WHY, 2)],
        "so the same failure after it is told at once, as the hour's second line"
    );
    let newline = Err(io::Error::other("one\n<3>two"));
    assert_eq!(
        Tending::default().told(&newline, 0),
        vec![rationed(
            "<4>couldn't tend what a stop paused: one; <3>two",
            1
        )],
        "why it failed is told on one line, so its words write no line of their own"
    );
}

#[test]
fn a_tend_failing_and_looking_by_turns_says_when_its_lines_are_spent() {
    let mut tending = Tending::default();
    let lines: Vec<String> = (0..20)
        .flat_map(|look| {
            let at = look * 2000;
            let mut lines = tending.told(&failed(), at);
            lines.extend(tending.told(&Ok(Tended::default()), at + 1000));
            lines
        })
        .collect();
    assert_eq!(
        lines,
        [
            rationed(WHY, 1),
            TENDED.to_owned(),
            rationed(WHY, 2),
            TENDED.to_owned(),
            rationed(WHY, 3),
            TENDED.to_owned(),
            rationed(WHY, 4),
            spent(TENDED),
        ],
        "a tend that fails and looks by turns costs four lines an hour and their four \
         ends, the last saying a failure after it goes untold, and the end of one that \
         went untold is unsaid"
    );
    assert!(
        tending.told(&failed(), 41_000).is_empty()
            && tending.told(&Ok(Tended::default()), 42_000).is_empty(),
        "so the journal's last word on it isn't that it is tended while it fails untold"
    );
}

#[test]
fn looks_passed_over_for_minutes_on_end_are_told_hourly_and_their_end_once() {
    let mut tending = Tending::default();
    assert!(
        passed_each(&mut tending, MINUTE, 6 * MINUTE - 30_000).is_empty()
            && tending.lines(&passed(), 6 * MINUTE - 1).is_empty(),
        "a look passed over says nothing while a stop or a resume may still be under way"
    );
    assert_eq!(
        tending.lines(&passed(), 6 * MINUTE),
        vec![rationed(UNLOOKED, 1)],
        "five minutes of them are told, saying what that leaves open and how it is rationed"
    );
    assert!(
        passed_each(&mut tending, 6 * MINUTE + 30_000, 66 * MINUTE - 30_000).is_empty()
            && tending.lines(&passed(), 66 * MINUTE - 1).is_empty(),
        "and not at each look after"
    );
    assert_eq!(
        tending.lines(&passed(), 66 * MINUTE),
        vec![rationed(UNLOOKED, 1)],
        "but again an hour on"
    );
    assert!(
        tending.lines(&passed(), 66 * MINUTE + 2000).is_empty(),
        "and held back again after"
    );
    assert_eq!(
        (
            tending.lines(&Tended::default(), 67 * MINUTE),
            tending.lines(&Tended::default(), 67 * MINUTE + 1)
        ),
        (vec![LOOKED.to_owned()], Vec::new()),
        "the first look that isn't passed over says so, once, though the looks before \
         it were held back"
    );
    assert!(
        passed_each(&mut tending, 68 * MINUTE, 73 * MINUTE - 30_000).is_empty()
            && tending.lines(&passed(), 73 * MINUTE - 1).is_empty(),
        "and the five minutes are counted afresh from the next look passed over"
    );
    assert_eq!(
        tending.lines(&passed(), 73 * MINUTE),
        vec![rationed(UNLOOKED, 2)],
        "so those are told as the hour's second line"
    );
    let mut brief = Tending::default();
    assert!(
        passed_each(&mut brief, 0, 4 * MINUTE).is_empty()
            && brief
                .lines(&Tended::default(), 4 * MINUTE + 30_000)
                .is_empty()
            && passed_each(&mut brief, 5 * MINUTE, 9 * MINUTE).is_empty(),
        "looks passed over for less say nothing, nor does the look after them, and a \
         look that looked between two passed over starts the count again"
    );
}

#[test]
fn looks_passed_over_are_counted_through_a_clock_that_steps() {
    let mut back = Tending::default();
    assert!(
        back.lines(&passed(), 10 * MINUTE).is_empty()
            && passed_each(&mut back, 2 * MINUTE, 7 * MINUTE - 30_000).is_empty()
            && back.lines(&passed(), 7 * MINUTE - 1).is_empty(),
        "a clock stepped back counts the five minutes from the step"
    );
    assert_eq!(
        back.lines(&passed(), 7 * MINUTE),
        vec![rationed(UNLOOKED, 1)],
        "so they are told five minutes after it at most"
    );
    let mut forward = Tending::default();
    assert!(
        forward.lines(&passed(), 0).is_empty()
            && forward.lines(&passed(), 5 * MINUTE).is_empty()
            && passed_each(&mut forward, 5 * MINUTE + 30_000, 10 * MINUTE - 30_000).is_empty(),
        "two looks passed over more than a minute apart, the clock stepped forward or \
         the machine asleep between them, aren't read as minutes of looks passed over"
    );
    assert_eq!(
        (
            forward.lines(&passed(), 10 * MINUTE - 1),
            forward.lines(&passed(), 10 * MINUTE)
        ),
        (Vec::new(), vec![rationed(UNLOOKED, 1)]),
        "the five minutes are counted from the look after the step"
    );
    let mut edge = Tending::default();
    assert!(
        edge.lines(&passed(), 0).is_empty()
            && passed_each(&mut edge, MINUTE, 4 * MINUTE).is_empty(),
        "looks a minute apart are still on end"
    );
    assert_eq!(
        edge.lines(&passed(), 5 * MINUTE),
        vec![rationed(UNLOOKED, 1)],
        "so five minutes of those are told"
    );
    let mut apart = Tending::default();
    assert!(
        apart.lines(&passed(), 0).is_empty()
            && apart.lines(&passed(), MINUTE + 1).is_empty()
            && passed_each(&mut apart, MINUTE + 30_001, 5 * MINUTE + 30_001).is_empty(),
        "and looks a moment more than a minute apart are not"
    );
    assert_eq!(
        apart.lines(&passed(), 6 * MINUTE + 1),
        vec![rationed(UNLOOKED, 1)],
        "so the five minutes are counted from the second"
    );
}

#[test]
fn a_tend_that_fails_whole_ends_the_looks_passed_over() {
    let mut tending = Tending::default();
    assert!(
        tending.lines(&passed(), 0).is_empty(),
        "a look passed over starts the count"
    );
    assert_eq!(
        tending.told(&failed(), 30_000),
        vec![rationed(WHY, 1)],
        "a tend that fails whole is told"
    );
    assert!(
        passed_each(&mut tending, MINUTE, 5 * MINUTE + 30_000).is_empty(),
        "and wasn't passed over, so the five minutes are counted from the look after it"
    );
    assert_eq!(
        tending.lines(&passed(), 6 * MINUTE),
        vec![rationed(UNLOOKED, 1)],
        "and told five minutes from there"
    );
    assert_eq!(
        tending.told(&failed(), 6 * MINUTE + 2000),
        vec![LOOKED.to_owned()],
        "a tend that fails after looks told as passed over says those are over, its own \
         failure held back as told within the hour"
    );
    let mut fresh = Tending::default();
    assert!(
        passed_each(&mut fresh, 0, 5 * MINUTE).len() == 1,
        "five minutes of looks passed over are told"
    );
    assert_eq!(
        fresh.told(&failed(), 5 * MINUTE + 2000),
        vec![LOOKED.to_owned(), rationed(WHY, 1)],
        "and a tend that then fails whole says they are over before why it failed"
    );
}
