//! A session no orchestrator leads is its own lead, asked at `WAKE_AFTER`,
//! unless a person drives it by hand, as its presence says of their
//! writing in it: that one is left `UNLED_AFTER`. One an orchestrator
//! leads is woken and told of whatever its presence says of a person.

use serde_json::json;

use super::*;

/// The step each session here names.
const STEP: &str = "Merge #12";

/// What a wake asks of one no orchestrator leads and no person drives,
/// whole: what one by hand is asked, less the day it says its session
/// sat.
const ASKS: &str = "No orchestrator is named for this session, so cadence asks it itself: take \
                    its next step now; or, if nothing is its to do, say so in its answer and stop \
                    with nothing left running. No act of a session's own parks it: the harness \
                    parks one left so, where its machine's park switch is on. If it waits on the \
                    person who drives this session, say so and leave it to them: cadence asks \
                    again a week on.";

/// One no orchestrator leads, naming a step, its last turn ended at
/// `since`, whose presence says `driven` of a person writing in it, and
/// that they last wrote at `spoke`.
fn cell(since: i64, driven: Option<bool>, spoke: Option<i64>) -> Quiet {
    Quiet {
        next: Some(STEP.into()),
        driven,
        spoke,
        ..unled(since)
    }
}

/// Whether a tick at `now`, nothing said before it, asks `s` itself. No
/// one else may hear of one no orchestrator leads.
fn asked(s: &Quiet, now: i64) -> bool {
    let tells = due(std::slice::from_ref(s), &mut Told::default(), now, clock);
    assert!(
        tells.iter().all(|tell| tell.wakes && tell.to == s.address),
        "someone other than {} was told of it: {tells:?}",
        s.address
    );
    !tells.is_empty()
}

#[test]
fn a_cell_no_person_drives_is_asked_at_wake_after_and_not_before() {
    let since = NOW - WAKE_AFTER;
    let stepless = Quiet {
        next: None,
        stepless: true,
        ..cell(since, Some(false), None)
    };
    for (which, s) in [
        ("naming a step", cell(since, Some(false), None)),
        ("naming no step", stepless),
        (
            "naming a time all the same",
            cell(since, Some(false), Some(NOW)),
        ),
    ] {
        assert!(
            !asked(&s, NOW - 1),
            "{which}, it was asked a second short of `WAKE_AFTER`"
        );
        assert!(asked(&s, NOW), "{which}, it wasn't asked at `WAKE_AFTER`");
    }
}

#[test]
fn one_whose_presence_says_nothing_of_a_person_is_left_until_unled_after() {
    let since = NOW - UNLED_AFTER;
    for (which, spoke) in [
        ("and names no time", None),
        ("and names a time long past", Some(since - 2 * crate::DAY)),
    ] {
        let s = cell(since, None, spoke);
        assert!(
            !asked(&s, since + WAKE_AFTER),
            "saying nothing of a person {which}, it was asked at `WAKE_AFTER`"
        );
        assert!(
            !asked(&s, NOW - 1),
            "saying nothing of a person {which}, it was asked a second short of `UNLED_AFTER`"
        );
        assert!(
            asked(&s, NOW),
            "saying nothing of a person {which}, it wasn't asked at `UNLED_AFTER`"
        );
    }
}

#[test]
fn one_a_person_wrote_in_is_by_hand_until_their_last_line_is_over_a_day_old() {
    // Idle `WAKE_AFTER` at NOW, so each is asked only where no person
    // drives it by hand.
    let since = NOW - WAKE_AFTER;
    for (spoke, by_hand, why) in [
        (None, true, "naming no time that reads"),
        (Some(since), true, "as its last turn ended"),
        (
            Some(NOW - crate::DAY),
            true,
            "a day before now to the second",
        ),
        (
            Some(NOW - crate::DAY - 1),
            false,
            "a second over a day before now",
        ),
        (Some(0), false, "long before"),
        (Some(NOW + 3600), true, "an hour ahead of the clock"),
    ] {
        assert_eq!(
            asked(&cell(since, Some(true), spoke), NOW),
            !by_hand,
            "one a person last wrote in {why} was asked at `WAKE_AFTER`, or wasn't"
        );
    }
    assert!(
        !asked(&cell(since + 1, Some(true), Some(0)), NOW),
        "one whose person last wrote over a day ago was asked a second short of `WAKE_AFTER`"
    );
}

#[test]
fn one_a_person_wrote_in_inside_the_day_is_left_until_unled_after() {
    // Their line and its last turn's end at one moment, a day before NOW.
    let since = NOW - UNLED_AFTER;
    let s = cell(since, Some(true), Some(since));
    assert!(
        !asked(&s, since + WAKE_AFTER),
        "one a person wrote in twenty minutes before was asked at `WAKE_AFTER`"
    );
    assert!(
        !asked(&s, NOW - 1),
        "one a person wrote in was asked a second short of `UNLED_AFTER`"
    );
    assert!(
        asked(&s, NOW),
        "one a person wrote in wasn't asked at `UNLED_AFTER`"
    );
    // Its turn ran on ten minutes past their line: it is by hand until
    // that line is over a day old, and asked then, idle past `WAKE_AFTER`.
    let ran_on = cell(since + 600, Some(true), Some(since - 1));
    assert!(
        !asked(&ran_on, NOW - 1),
        "one whose person wrote a day before to the second was asked"
    );
    assert!(
        asked(&ran_on, NOW),
        "one whose person wrote over a day before wasn't asked, idle past `WAKE_AFTER`"
    );
}

#[test]
fn a_cell_no_person_drives_is_asked_of_a_step_once_and_again_only_at_unled_again() {
    let undriven = |since: i64| cell(since, Some(false), None);
    let mut told = Told::default();
    let first = due(&[undriven(NOW - WAKE_AFTER)], &mut told, NOW, clock);
    assert!(
        first.len() == 1 && first[0].wakes && first[0].to == "8C7D8C31",
        "at `WAKE_AFTER` it wasn't asked itself: {first:?}"
    );
    // Its answer begins a spell, and it sits on with the step.
    let answered = NOW + 300;
    for (at, why) in [
        (answered + WAKE_AFTER, "`WAKE_AFTER` past its answer"),
        (
            answered + IDLE_FOR + WAKE_AFTER,
            "when a lead would have heard of it",
        ),
        (answered + UNLED_AFTER, "`UNLED_AFTER` past its answer"),
        (
            NOW + UNLED_AGAIN - 1,
            "a second short of `UNLED_AGAIN` from its wake",
        ),
    ] {
        let tells = due(&[undriven(answered)], &mut told, at, clock);
        assert!(
            tells.is_empty(),
            "asked of its step once, it was asked again or told of {why}: {tells:?}"
        );
    }
    let anew = due(&[undriven(answered)], &mut told, NOW + UNLED_AGAIN, clock);
    assert!(
        anew.len() == 1 && anew[0].wakes && anew[0].to == "8C7D8C31",
        "`UNLED_AGAIN` from its wake, still idle on its step, it wasn't asked again: {anew:?}"
    );
    // Another step is asked of at `WAKE_AFTER`, whenever the last was.
    let moved = Quiet {
        next: Some("Read #12 back".into()),
        ..undriven(NOW + UNLED_AGAIN + 300)
    };
    let at = NOW + UNLED_AGAIN + 300 + WAKE_AFTER;
    let early = due(std::slice::from_ref(&moved), &mut told, at - 1, clock);
    assert!(
        early.is_empty(),
        "it was asked of another step a second short of `WAKE_AFTER`: {early:?}"
    );
    let other = due(std::slice::from_ref(&moved), &mut told, at, clock);
    assert!(
        other.len() == 1 && other[0].wakes && other[0].text.contains("\"Read #12 back\""),
        "it wasn't asked of another step at `WAKE_AFTER`: {other:?}"
    );
}

#[test]
fn what_a_presence_says_of_a_person_changes_nothing_of_one_an_orchestrator_leads() {
    // What is said of it a second short of `WAKE_AFTER`, at it, and at
    // `IDLE_FOR`, its wake unanswered.
    let said = |driven: Option<bool>, spoke: Option<i64>| {
        let s = Quiet {
            next: Some(STEP.into()),
            driven,
            spoke,
            ..quiet(WAKE_AFTER)
        };
        let mut told = Told::default();
        [NOW - 1, NOW, NOW - WAKE_AFTER + IDLE_FOR]
            .map(|at| due(std::slice::from_ref(&s), &mut told, at, clock))
    };
    let [early, wake, lead] = said(None, None);
    assert!(
        early.is_empty(),
        "it was woken a second short of `WAKE_AFTER`: {early:?}"
    );
    assert!(
        wake.len() == 1
            && wake[0].wakes
            && wake[0].to == "8C7D8C31"
            && wake[0]
                .text
                .contains(". Take it up now; or, if nothing is its to do, ")
            && wake[0].text.contains("VP50PC")
            && !wake[0].text.contains("No orchestrator"),
        "at `WAKE_AFTER` it wasn't woken to take its step up, its orchestrator named: {wake:?}"
    );
    assert!(
        lead.len() == 1 && !lead[0].wakes && lead[0].to == "VP50PC",
        "at `IDLE_FOR` its orchestrator didn't hear of it: {lead:?}"
    );
    for (driven, spoke, why) in [
        (Some(false), None, "no person wrote in it"),
        (Some(true), None, "a person wrote in it at no time named"),
        (Some(true), Some(NOW), "a person wrote in it now"),
        (
            Some(true),
            Some(NOW - crate::DAY - 1),
            "a person wrote in it over a day ago",
        ),
    ] {
        assert_eq!(
            said(driven, spoke),
            [early.clone(), wake.clone(), lead.clone()],
            "saying {why}, one an orchestrator leads was woken or told of otherwise"
        );
    }
}

#[test]
fn a_wake_to_a_cell_no_person_drives_says_no_day_and_all_else_as_to_one_by_hand() {
    // A day idle, one tick asks both, so their wakes differ by what each
    // is asked alone.
    let stepless: Change = |s| {
        s.next = None;
        s.stepless = true;
    };
    for (which, change, none) in [
        ("naming a step", (|_| ()) as Change, false),
        ("naming none", stepless, true),
    ] {
        let wake = |driven: Option<bool>| {
            let mut s = cell(NOW - UNLED_AFTER, driven, None);
            change(&mut s);
            let tells = due(&[s], &mut Told::default(), NOW, clock);
            assert_eq!(tells.len(), 1, "{which}, a day idle: {tells:?}");
            tells[0].text.clone()
        };
        let (by_hand, undriven) = (wake(None), wake(Some(false)));
        let (sat, unsat) = (asks(false, true, none), asks(false, false, none));
        assert!(
            by_hand.contains(&format!(". {sat} ")) && sat.contains(", a day idle: "),
            "{which}, one by hand wasn't asked in the words kept for it: {by_hand}"
        );
        assert_eq!(
            undriven,
            by_hand.replacen(&format!(". {sat} "), &format!(". {unsat} "), 1),
            "{which}, the wake to one no person drives isn't the wake to one by hand with only \
             what it is asked changed"
        );
        assert!(
            !undriven.contains("a day idle"),
            "{which}, one no person drives was told it sat a day: {undriven}"
        );
    }
    let tells = due(
        &[cell(NOW - WAKE_AFTER, Some(false), None)],
        &mut Told::default(),
        NOW,
        clock,
    );
    assert_eq!(tells.len(), 1, "at `WAKE_AFTER`: {tells:?}");
    let text = &tells[0].text;
    assert!(
        text.starts_with(&format!(
            "8C7D8C31: this session has sat idle 0 h 20 min with a next step of its own, \
             \"{STEP}\": its last turn ended at t98800. {ASKS} If it waits on someone else, ask \
             them with a question"
        )) && text.ends_with(UNLED_HEARS),
        "asked at `WAKE_AFTER`, its wake didn't say how long it sat, ask it to step or stop, \
         or say no one else hears: {text}"
    );
}

/// A session no orchestrator leads, read from its presence as its file
/// would hold it with `said` written into it: naming a step, its last
/// turn ended twenty minutes before NOW, so idle `WAKE_AFTER` at NOW.
/// Whatever `said` holds, the presence must read.
fn read(said: &serde_json::Value) -> Quiet {
    let mut file = json!({
        "session": "s-1",
        "addresses": ["8C7D8C31"],
        "state": "listening",
        "owner": {"pid": 7, "startedAt": 900_000, "bootId": "b"},
        "usage": {"turns": {"last": {"at": "1970-01-02T03:25:40Z", "duration_ms": 60_000}}},
        "doing": {"next": STEP},
    });
    for (key, value) in said.as_object().expect("what it says, by key") {
        file[key] = value.clone();
    }
    let p: Presence =
        serde_json::from_value(file).expect("a presence, whatever it says of a person");
    let q = Quiet::from(&p, None, Some("b"), AT_REST, |_| true).expect("one");
    assert_eq!(q.since, Some(NOW - WAKE_AFTER), "idle `WAKE_AFTER` at NOW");
    q
}

#[test]
fn a_session_is_read_for_whether_a_person_wrote_in_it_and_when() {
    // 1_000_000 s is 1970-01-12T13:46:40Z.
    let then = "1970-01-12T13:46:40.000Z";
    for (said, read_as, why) in [
        (json!({}), (None, None), "a presence saying nothing of it"),
        (
            json!({"driven": true, "spoken_at": then}),
            (Some(true), Some(1_000_000)),
            "that a person wrote in it, and when",
        ),
        (
            json!({"driven": false, "spoken_at": then}),
            (Some(false), Some(1_000_000)),
            "that no person wrote in it",
        ),
        (
            json!({"driven": "true", "spoken_at": "an hour ago"}),
            (None, None),
            "a word for a bool and for a time",
        ),
        (
            json!({"driven": null, "spoken_at": 1_000_000}),
            (None, None),
            "nothing for a bool and a number for a time",
        ),
    ] {
        let q = read(&said);
        assert_eq!((q.driven, q.spoke), read_as, "{why} wasn't read so");
    }
}

#[test]
fn a_presence_whose_driven_is_a_word_is_left_as_one_that_says_nothing() {
    assert!(
        asked(&read(&json!({"driven": false})), NOW),
        "the presence these change, saying no person wrote in it, wasn't asked at `WAKE_AFTER`"
    );
    for (said, which) in [
        (json!({"driven": "false"}), "the word false"),
        (json!({"driven": 0}), "a number"),
        (json!({"driven": null}), "null"),
        (json!({}), "not there"),
    ] {
        let s = read(&said);
        assert!(
            !asked(&s, NOW),
            "a presence whose `driven` is {which} was asked at `WAKE_AFTER`"
        );
        assert!(
            !asked(&s, NOW - WAKE_AFTER + UNLED_AFTER - 1),
            "a presence whose `driven` is {which} was asked a second short of `UNLED_AFTER`"
        );
        assert!(
            asked(&s, NOW - WAKE_AFTER + UNLED_AFTER),
            "a presence whose `driven` is {which} wasn't asked at `UNLED_AFTER`"
        );
    }
}
