//! What acts/passed.rs holds: a done that rests for a session that has
//! ended is owed the session with its to-do's hypha loaded, stays his
//! word on the ended session's to-do, follows the hypha to the session
//! that has it next, rests again once none has, and leaves a done owed
//! a running session alone; and the hourly count names what rests.

use super::*;
use crate::sends::tests::Stood;

/// The far to-do as its session says it once that session has ended.
fn gone() -> Afar {
    afar_as(Sayer {
        gone: true,
        ..saying(SKIFF, 1)
    })
}

/// The session going by `address` has the hypha Q loaded.
fn held_by(address: &str) -> Holds {
    Holds::from([("Q".to_owned(), address.to_owned())])
}

/// The acts told the three to-dos, `stood` sending their dones, his
/// done given on the far one and its session ended since, so it rests.
fn rested(stood: &Stood) -> Arc<Acts> {
    let acts = Acts::new(None, None, unwoken());
    acts.sending(Arc::clone(&stood.sends));
    tell(&acts, &afar());
    let shown = shown();
    asked(&acts, "done", "Q:far", Some((SKIFF, shown.as_str())));
    stood.turned_after(0);
    tell(&acts, &gone());
    acts
}

/// A tick's round for `acts`: who has each hypha loaded is taken, then
/// the to-dos are told, and a turn of the sender gives its lines.
fn ticked(acts: &Acts, stood: &Stood, holds: &Holds, seconds: u64) -> Vec<String> {
    acts.pass_on(&gone(), holds);
    tell(acts, &gone());
    stood.turned_after(seconds)
}

/// The far to-do's record as `acts` tells it once its session has ended.
fn record(acts: &Acts) -> Value {
    let mut told = vec![told_as(&both()[0])];
    acts.tell(&mut told, &gone());
    told.remove(0)
}

/// Where each done the hand was given went, the first aside.
fn sent_to(stood: &Stood) -> Vec<(String, String, String)> {
    let given = stood.given.lock().expect("the given");
    let sent = |done: &Done| (done.key.clone(), done.of.clone(), done.address.clone());
    given.iter().skip(1).map(sent).collect()
}

#[test]
fn a_done_resting_for_an_ended_session_is_owed_the_session_with_its_hypha_loaded() {
    let stood = Stood::refusing("harbour is out of reach");
    let acts = rested(&stood);
    let his = || far(&acts, &Settled::default(), &gone())["said"].clone();
    assert_eq!(
        (ticked(&acts, &stood, &Holds::new(), 600), sent_to(&stood)),
        (Vec::new(), Vec::new()),
        "while no session has its hypha loaded it rests, sent nowhere"
    );
    let lines = ticked(&acts, &stood, &held_by("TERN22"), 0);
    let passed = Done {
        address: "TERN22".to_owned(),
        ..stood.given.lock().expect("the given")[0].clone()
    };
    assert_eq!(
        (lines.first(), sent_to(&stood), his()),
        (
            Some(&crate::sends::passed_on(&passed, "TERN22")),
            vec![("Q:far".to_owned(), SKIFF.to_owned(), "TERN22".to_owned())],
            json!("done")
        ),
        "a session that has the hypha loaded is sent it at once, as his done on the \
         to-do the ended session said, and the journal is told"
    );
    ticked(&acts, &stood, &held_by("TERN22"), 0);
    assert_eq!(
        sent_to(&stood).len(),
        1,
        "told again with the same session holding the hypha, it is owed that one still \
         and not passed anew"
    );
    ticked(&acts, &stood, &held_by("TERN22"), 60);
    let sends = sent_to(&stood).len();
    assert_eq!(
        (his(), acts.answered()[0].owed),
        (json!("done"), true),
        "a minute unsent it is his word still and owed that session still: no row of \
         his comes back for a to-do whose session has ended"
    );
    *stood.hands.lock().expect("the answer") = Ok(());
    ticked(&acts, &stood, &held_by("TERN22"), 600);
    assert_eq!(
        (
            sent_to(&stood).len() > sends,
            acts.answered()[0].owed,
            his()
        ),
        (true, false, json!("done")),
        "handed to that session's inbox it is owed no more and his word still"
    );
}

/// The marks the far to-do's record bears of where his done stands,
/// `resting` then `owed`, as `acts` tells it once its session has ended.
fn marks(acts: &Acts) -> (Option<Value>, Option<Value>) {
    let record = record(acts);
    (record.get("resting").cloned(), record.get("owed").cloned())
}

#[test]
fn a_done_for_an_ended_session_says_on_its_record_that_it_rests_or_is_owed_the_holder() {
    let stood = Stood::refusing("harbour is out of reach");
    let acts = rested(&stood);
    let gave = stood.given.lock().expect("the given")[0].at;
    let since = json!({"since": crate::looked::iso(i64::try_from(gave).unwrap_or(0))});
    let his = || far(&acts, &Settled::default(), &gone())["said"].clone();
    assert_eq!(
        (marks(&acts), his()),
        ((Some(since.clone()), None), json!("done")),
        "a done that rests says so on its record, since when he gave it, his word \
         still: a reader told only done would take it as delivered"
    );
    ticked(&acts, &stood, &held_by("TERN22"), 0);
    assert_eq!(
        marks(&acts),
        (None, None),
        "owed the session with its hypha loaded it rests no longer, and is not late yet"
    );
    ticked(&acts, &stood, &held_by("TERN22"), 60);
    assert_eq!(
        (marks(&acts), his()),
        ((None, Some(since.clone())), json!("done")),
        "a minute unsent to that session its record says owed, as one owed a running \
         session does, with no machine, the ended session's not being where it goes, \
         and it is his word still"
    );
    ticked(&acts, &stood, &Holds::new(), 600);
    assert_eq!(
        marks(&acts),
        (Some(since), None),
        "and once no session has the hypha loaded it says it rests again"
    );
    let running = {
        let mut told = vec![told_as(&both()[0])];
        acts.tell(&mut told, &afar());
        told.remove(0)
    };
    assert_eq!(
        running.get("resting"),
        None,
        "told of that session as running again, the record says no rest"
    );
}

#[test]
fn a_done_passed_on_follows_the_hypha_and_rests_again_once_no_session_has_it() {
    let stood = Stood::refusing("harbour is out of reach");
    let acts = rested(&stood);
    ticked(&acts, &stood, &held_by("TERN22"), 0);
    ticked(&acts, &stood, &held_by("OSPREY"), 0);
    assert_eq!(
        sent_to(&stood).last().map(|sent| sent.2.clone()),
        Some("OSPREY".to_owned()),
        "another session with the hypha loaded in its place is owed it instead"
    );
    let before = sent_to(&stood).len();
    assert_eq!(
        (
            ticked(&acts, &stood, &Holds::new(), 600),
            sent_to(&stood).len(),
            acts.answered()[0].rests
        ),
        (Vec::new(), before, true),
        "once no session has the hypha loaded it rests again, sent nowhere and never \
         said late"
    );
    ticked(&acts, &stood, &held_by("TERN22"), 0);
    assert_eq!(
        sent_to(&stood).len(),
        before + 1,
        "and is owed the next session that loads it"
    );
}

#[test]
fn a_done_owed_a_session_that_runs_is_passed_to_no_other() {
    let stood = Stood::refusing("harbour is out of reach");
    let acts = Acts::new(None, None, unwoken());
    acts.sending(Arc::clone(&stood.sends));
    tell(&acts, &afar());
    let shown = shown();
    asked(&acts, "done", "Q:far", Some((SKIFF, shown.as_str())));
    stood.turned_after(0);
    acts.pass_on(&afar(), &held_by("TERN22"));
    tell(&acts, &afar());
    stood.turned_after(5);
    assert_eq!(
        sent_to(&stood),
        [("Q:far".to_owned(), SKIFF.to_owned(), "SKIFF1".to_owned())],
        "its own session runs, so it is sent that session again and no other, though \
         another has the hypha loaded"
    );
}

#[test]
fn the_count_names_each_done_that_rests_with_its_age_and_warns_of_one_not_ended() {
    let stood = Stood::refusing("harbour is out of reach");
    let acts = rested(&stood);
    let gave = stood.given.lock().expect("the given")[0].at;
    let later = gave + (3 * 60 + 12) * 60_000;
    assert_eq!(
        acts.resting(&gone(), later),
        [
            "<6>a done of the person's rests for a session that has ended: 1 (\"Q:far\" for \
             SKIFF1, given 3 h 12 min ago)",
            "<6>a done resting for a session not ended: 0",
        ],
        "one resting for a session that has ended is named with its age"
    );
    assert_eq!(
        acts.resting(&afar(), gave + 59_000),
        [
            "<6>a done of the person's rests for a session that has ended: 0",
            "<4>a done resting for a session not ended: 1 (\"Q:far\" for SKIFF1, given 0 min \
             ago)",
        ],
        "one that rests though its session reads running is told as a warning"
    );
    ticked(&acts, &stood, &held_by("TERN22"), 0);
    assert_eq!(
        acts.resting(&gone(), later),
        [
            "<6>a done of the person's rests for a session that has ended: 0",
            "<6>a done resting for a session not ended: 0",
        ],
        "one owed the session with its hypha loaded rests no longer"
    );
    assert_eq!(
        Acts::new(None, None, unwoken()).resting(&gone(), later),
        Vec::<String>::new(),
        "a daemon that follows no node counts none"
    );
}
