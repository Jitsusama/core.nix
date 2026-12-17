//! A session that named what it waits on, on its strip, is left unwoken
//! while that wait holds, and woken and told of as ever once it doesn't.

use super::*;

/// The step a session resting on a merged change names.
const STEP: &str = "read it on his laptop";

/// One an orchestrator leads, idle half an hour with a step of its own,
/// whose strip named a wait at `waits`.
fn stepped(waits: Option<i64>) -> Quiet {
    Quiet {
        next: Some(STEP.into()),
        waits,
        ..quiet(1800)
    }
}

/// Whom a tick at `now` tells of `s` or wakes, nothing said before it,
/// and whether each is a wake.
fn told_at(s: &Quiet, now: i64) -> Vec<(String, bool)> {
    let mut told = Told::default();
    due(std::slice::from_ref(s), &mut told, now, clock)
        .into_iter()
        .map(|tell| (tell.to, tell.wakes))
        .collect()
}

#[test]
fn a_wait_holds_from_a_minute_ahead_until_it_is_two_hours_old() {
    for (named, holds, why) in [
        (None, false, "no wait named"),
        (Some(NOW), true, "a wait named now"),
        (
            Some(NOW - WAIT_HOLDS + 1),
            true,
            "a second short of two hours old",
        ),
        (Some(NOW - WAIT_HOLDS), false, "two hours old"),
        (Some(NOW + WAIT_AHEAD), true, "stamped a minute ahead"),
        (Some(NOW + WAIT_AHEAD + 1), false, "stamped further ahead"),
    ] {
        assert_eq!(wait_holds(named, NOW), holds, "{why}");
    }
}

#[test]
fn a_session_that_named_its_wait_is_woken_only_once_the_wait_no_longer_holds() {
    let itself = vec![("8C7D8C31".to_owned(), true)];
    assert_eq!(
        told_at(&stepped(None), NOW),
        itself,
        "one naming no wait wasn't woken at half an hour, so the rows below show nothing"
    );
    for (named, tells, why) in [
        (
            NOW - 1860,
            vec![],
            "a wait named a minute before its last turn ended",
        ),
        (
            NOW - WAIT_HOLDS + 1,
            vec![],
            "a wait a second short of two hours old",
        ),
        (NOW - WAIT_HOLDS, itself.clone(), "a wait two hours old"),
        (NOW + WAIT_AHEAD, vec![], "a wait stamped a minute ahead"),
        (
            NOW + WAIT_AHEAD + 1,
            itself.clone(),
            "a wait stamped further ahead",
        ),
    ] {
        assert_eq!(told_at(&stepped(Some(named)), NOW), tells, "{why}");
    }
}

#[test]
fn a_session_naming_no_step_is_left_unwoken_while_its_wait_holds() {
    let stepless = |waits: Option<i64>| Quiet {
        stepless: true,
        waits,
        ..quiet(1800)
    };
    assert_eq!(
        told_at(&stepless(None), NOW),
        [("8C7D8C31".to_owned(), true)],
        "one naming no step and no wait wasn't woken to its hypha"
    );
    assert_eq!(
        told_at(&stepless(Some(NOW - 1860)), NOW),
        Vec::<(String, bool)>::new(),
        "one naming no step was woken to its hypha while the wait it named held"
    );
}

#[test]
fn a_wait_that_runs_out_leaves_its_session_woken_then_told_of_as_ever() {
    // Its last turn ended half an hour before NOW, a minute after it
    // named its wait.
    let s = stepped(Some(NOW - 1860));
    let out = NOW - 1860 + WAIT_HOLDS;
    let mut told = Told::default();
    let mut said = |now: i64| -> Vec<(String, bool)> {
        due(std::slice::from_ref(&s), &mut told, now, clock)
            .into_iter()
            .map(|tell| (tell.to, tell.wakes))
            .collect()
    };
    assert_eq!(
        (said(NOW), said(out - 1)),
        (vec![], vec![]),
        "it was woken or told of while its wait held"
    );
    assert_eq!(
        said(out),
        [("8C7D8C31".to_owned(), true)],
        "it wasn't woken to its step at the tick its wait ran out"
    );
    assert_eq!(
        said(out + WAKE_AFTER),
        [("VP50PC".to_owned(), false)],
        "its orchestrator didn't hear of it twenty minutes after the wake, past two hours idle"
    );
}

#[test]
fn a_presences_strip_says_when_its_session_named_a_wait() {
    // 1_000_000 s is 1970-01-12T13:46:40Z.
    let mut p = presence(Some("1970-01-12T13:46:40Z"), 900_000_000);
    let waits = |p: &Presence| {
        Quiet::from(p, None, Some("b"), AT_REST, |_| true)
            .expect("one")
            .waits
    };
    assert_eq!(waits(&p), None, "a presence with no strip named a wait");
    p.strip = serde_json::json!({
        "waitingOn": {"text": "a laptop update", "at": "1970-01-12T13:46:00Z"},
    });
    assert_eq!(
        waits(&p),
        Some(999_960),
        "the moment its strip named a wait wasn't read"
    );
}
