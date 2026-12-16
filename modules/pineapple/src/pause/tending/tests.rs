//! What the journal is told of each tend, and how a failure that lasts
//! is rationed in it.

use super::*;
use crate::pause::{Took, Unheld};

mod held;
mod named;
mod recordless;
mod stepped;
mod timers;
mod unpaused;
mod unread;
mod whole;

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
        stop: String::new(),
    }
}

fn rationed(line: &str, nth: usize) -> String {
    format!(
        "{line}; told again hourly while it fails the same way, line {nth} of at most 4 \
         in the last hour"
    )
}

/// `over` as it is said, as a warning, where the hour's lines of `what`
/// are spent.
fn spent(over: &str, what: &str) -> String {
    format!(
        "<4>{over}, though the hour's 4 lines of {what} are spent, so more of it goes untold \
         until the oldest of them is an hour old"
    )
}

#[test]
fn a_resume_that_keeps_failing_is_told_hourly_not_each_minute() {
    let mut tending = Tending::default();
    let line = "<4>resuming every session on here and mac; mac couldn't resume there: \
                nowhere, tried again each minute";
    assert_eq!(
        tending.lines(&stuck("nowhere"), 0),
        vec![rationed(line, 1)],
        "a resume that couldn't finish is told as a warning, saying how it is rationed"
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
    let stand = "agents' starts in work stand refused";
    assert!(
        tending.lines(&asked("stop-all-1", &[]), 6 * MINUTE) == [stand]
            && tending.lines(&open, 7 * MINUTE).len() == 1,
        "as is one after an ask that found them refused already, which says so"
    );
    assert_eq!(
        tending.lines(&asked("stop-all-1", &[""]), 8 * MINUTE),
        vec![
            "refused agents' starts again, open while a stop stands".to_owned(),
            stand.to_owned(),
        ],
        "mycelium's own realm goes unnamed, and a realm found refused beside it is said so"
    );
}

#[test]
fn starts_first_refused_while_a_pause_kept_afresh_stands_arent_said_refused_again() {
    let mut tending = Tending::default();
    let again = "refused agents' starts again in work, open while a stop stands";
    assert_eq!(
        tending.lines(&asked("stop-all-1", &["work"]), 0),
        vec![again.to_owned()],
        "with no pause kept afresh a realm's first refusal says again, as ever"
    );
    let kept = MINUTE + LET_GO_MS;
    let afresh = |what: &str, stop: &str, refused: &[&str]| Tended {
        afresh: vec![what.to_owned()],
        ..asked(stop, refused)
    };
    assert_eq!(
        tending.lines(
            &afresh("nothing was kept", "stop-all-1", &["work", "far"]),
            kept
        ),
        vec![
            "<4>nothing was kept".to_owned(),
            "refused agents' starts in far, open while a stop stands".to_owned(),
            again.to_owned(),
        ],
        "no record says a press refused them under a pause a look keeps afresh, so \
         that look doesn't say one did; a realm a look refused before it, however \
         long ago, is said refused again, as it was"
    );
    assert_eq!(
        tending.lines(&asked("stop-all-1", &[""]), kept + MINUTE),
        vec!["refused agents' starts, open while a stop stands".to_owned()],
        "nor does a look after it, of a realm first refused then, mycelium's own \
         going unnamed: no record says a press refused under that pause still"
    );
    let later = kept + 2 * MINUTE + LET_GO_MS;
    assert_eq!(
        tending.lines(
            &afresh("none of another", "stop-all-1", &["", "other"]),
            later
        ),
        vec![
            "<4>none of another".to_owned(),
            "refused agents' starts in other, open while a stop stands".to_owned(),
            "refused agents' starts again, open while a stop stands".to_owned(),
        ],
        "a realm a look has refused since is said refused again too, and only one \
         refused for the first time goes without the word; a second pause kept \
         afresh forgets none of them"
    );
    assert_eq!(
        tending.lines(&asked("stop-all-2", &["new"]), later + MINUTE),
        vec!["refused agents' starts again in new, open while a stop stands".to_owned()],
        "once none of the last look's stops stands no pause kept afresh is minded, \
         so under another stop a realm's first refusal says again as ever"
    );
    assert_eq!(
        tending.lines(
            &afresh("none of a third", "stop-all-3", &["new"]),
            later + 2 * MINUTE
        ),
        vec![
            "<4>none of a third".to_owned(),
            "refused agents' starts in new, open while a stop stands".to_owned(),
        ],
        "nor is what a look refused under a stop that stands no longer: under a \
         pause kept afresh for a stop after it, that realm's refusal is a first"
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
    assert_eq!(
        tending.lines(&late, 7 * MINUTE),
        vec![spent(
            "agents' starts in work stand refused",
            "that failing"
        )],
        "a realm listed and no longer among those failing is said refused, and keeps \
         its four of the hour, which that says"
    );
    assert!(
        tending.lines(&both, 8 * MINUTE).is_empty(),
        "so its failing again isn't a fifth: the other's line stays held back"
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
    let stand = "agents' starts in work stand refused";
    let each: Vec<String> = (1..=4)
        .flat_map(|nth| {
            let over = if nth == 4 {
                spent(stand, "that failing")
            } else {
                stand.to_owned()
            };
            [rationed(line, nth), over]
        })
        .collect();
    assert_eq!(
        told, each,
        "each failure after an answer is told in the same words, saying where in the \
         hour's four it stands, and each answer after one told that they stand \
         refused; the fifth waits the hour out, as the fourth answer says, and an \
         answer after a failure held back says nothing"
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
        told.len() == 4
            && told[2] == "agents' starts in work stand refused"
            && told[3].ends_with("line 3 of at most 4 in the last hour"),
        "and once an ask finds neither failing, which is said once for the two, the \
         older of them is told when it comes back, though the newer was told since: \
         {told:?}"
    );
}

#[test]
fn a_failure_after_starts_told_refused_is_told_though_the_hours_lines_are_spent() {
    // A realm by its name, and mycelium's own, which goes unnamed.
    for realm in ["late", ""] {
        let mut tending = Tending::default();
        let stand = format!("agents' {} stand refused", starts_of(realm));
        let stand = spent(&stand, "that failing");
        let fails = |minute: u64| open_in("stop-all-1", realm, &format!("try {minute}"));
        let refused = asked("stop-all-1", &[realm]);
        let mut told = |tended: &Tended, minute: u64| tending.lines(tended, minute * MINUTE);
        let first = "line 1 of at most 4 in the last hour";
        let lines: usize = (0..5)
            .map(|minute| told(&fails(minute), minute).len())
            .sum();
        assert_eq!(lines, 4, "five ways of failing in an hour cost four lines");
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
        let lines: usize = (12..15)
            .map(|minute| told(&fails(minute), minute).len())
            .sum();
        assert_eq!(lines, 3, "which three more ways of failing spend again");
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
        let lines: usize = (17..20)
            .map(|minute| told(&fails(minute), minute).len())
            .sum();
        assert!(
            lines == 3 && told(&refused, 20) == [stand] && told(&fails(21), 21).is_empty(),
            "a warning the hour holds back starts nothing over: the look says they \
             stand refused and that more of their failing goes untold, and the hour's \
             lines stay four"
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
    for (what, over) in [
        (
            "work",
            "none of agents' work or timers started since the stop is left unnoted",
        ),
        ("work's list", "agents' work is listed again"),
        ("work's show", "systemd shows every running unit again"),
        (
            "work's parts",
            "systemd shows the running units in one ask again",
        ),
        ("timers' list", "agents' timers are listed again"),
        ("timers", "none of agents' timers is left running"),
        (
            "work's freeze",
            "none of agents' work systemd lists as running is left unfrozen",
        ),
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
            told.len() == 3
                && told[1] == over
                && told[2].ends_with("line 2 of at most 4 in the last hour"),
            "a look that held the {what} ends it and says so, though no starts were \
             listed, as none are on a machine without mycelium: it is told when it \
             comes back, as each way agents' work and timers couldn't be held is: \
             {told:?}"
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
fn a_stop_found_standing_has_its_own_resume_told_again_within_the_hours_lines() {
    let mut tending = Tending::default();
    let line = "<4>resuming every session on here and mac; mac couldn't resume there: \
                nowhere, tried again each minute";
    assert_eq!(
        tending.lines(&stuck("nowhere"), 0),
        vec![rationed(line, 1)],
        "a resume that couldn't finish is told"
    );
    let beside: Vec<String> = [waiting("stop-all-2"), stuck("nowhere")]
        .iter()
        .zip(1..)
        .flat_map(|(tended, minute)| tending.lines(tended, minute * MINUTE))
        .collect();
    assert_eq!(
        beside,
        Vec::<String>::new(),
        "another stop found standing changes nothing of what was told of this one's \
         resume, which stays held back"
    );
    // The stop's own record is whole and torn by turns: found standing
    // at one look, taken for resumed at the next two.
    let by_turns: Vec<Vec<String>> = (0..5)
        .map(|turn| {
            let at = (3 + 3 * turn) * MINUTE;
            let mut told = tending.lines(&waiting("stop-all-1"), at);
            told.extend(tending.lines(&stuck("nowhere"), at + MINUTE));
            told.extend(tending.lines(&stuck("nowhere"), at + 2 * MINUTE));
            told
        })
        .collect();
    assert_eq!(
        by_turns,
        vec![
            vec![rationed(line, 2)],
            vec![rationed(line, 3)],
            vec![rationed(line, 4)],
            Vec::new(),
            Vec::new(),
        ],
        "found standing itself, its resume is told again in the same words when it \
         comes, once, the try a minute after held back as before, until the hour's \
         four lines are spent"
    );
    let finished = Tended {
        took: vec![resuming("stop-all-1", None)],
        ..Tended::default()
    };
    assert_eq!(
        tending.lines(&finished, 18 * MINUTE),
        vec!["resuming every session on here and mac".to_owned()],
        "and a resume that finishes is told all the same, those four lines spent"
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
