//! What acts/borne.rs holds: a done no session is known to have taken
//! stands through its to-do said again, by its own session or by the
//! one that says it next, and is sent anew for that saying, its row
//! never back and its record owed while unsent; one its session took, one handed over whose to-do was raised
//! at another time since, and one whose to-do asks otherwise, waits on
//! him again as before.

use super::*;
use crate::acts::turned::Receipt;
use crate::sends::tests::Stood;

/// The acts told the three to-dos as `first` marks them, `stood`
/// sending their dones, and his done given on the far one as told.
fn answered_as(stood: &Stood, first: &Afar) -> Arc<Acts> {
    let acts = Acts::new(None, None, unwoken());
    acts.sending(Arc::clone(&stood.sends));
    tell(&acts, first);
    let shown = first["Q:far"].shown();
    let of = first["Q:far"].of.clone();
    assert_eq!(
        asked(&acts, "done", "Q:far", Some((&of, &shown))),
        (json!(true), Value::Null),
        "his done on the far to-do"
    );
    stood.turned_after(0);
    acts
}

/// The same, the far one as SKIFF's first saying of it.
fn answered_far(stood: &Stood) -> Arc<Acts> {
    answered_as(stood, &afar())
}

/// A tick's round as main.rs makes it: his dones are borne on, the
/// to-dos are told as `afar` marks them, and a turn of the sender
/// `seconds` on gives its lines.
fn ticked(acts: &Acts, stood: &Stood, afar: &Afar, seconds: u64) -> Vec<String> {
    let _ = acts.bear(afar);
    tell(acts, afar);
    stood.turned_after(seconds)
}

/// His word on the far to-do as `afar` marks it.
fn his(acts: &Acts, afar: &Afar) -> Value {
    far(acts, &Settled::default(), afar)["said"].clone()
}

/// The far to-do's record as `acts` tells it under `afar`.
fn record(acts: &Acts, afar: &Afar) -> Value {
    let mut told = vec![told_as(&both()[0])];
    acts.tell(&mut told, afar);
    told.remove(0)
}

/// Each done the hand was given: the address it went to, and the
/// saying it was for.
fn sent(stood: &Stood) -> Vec<(String, u64)> {
    let given = stood.given.lock().expect("the given");
    let sent = |done: &Done| (done.address.clone(), done.raised);
    given.iter().map(sent).collect()
}

/// SKIFF's saying counted `raised` of the far to-do where its item
/// says `more` besides.
fn saying_more(raised: u64, more: &Value) -> Sayer {
    let mut item = both()[0].item.clone();
    for (name, value) in more.as_object().into_iter().flatten() {
        item[name] = value.clone();
    }
    item["said"] = json!(raised);
    sayer(&item)
}

#[test]
fn a_done_no_session_took_stands_through_its_to_do_said_again_and_is_sent_for_that_saying() {
    let reworded = saying_more(2, &json!({"why": "Said for another reason."}));
    let since = json!({"raisedAt": "2026-12-17T19:00:00.000Z"});
    for (handed, first, again) in [
        (false, saying(SKIFF, 1), saying(SKIFF, 2)),
        (true, saying_more(1, &since), saying_more(2, &since)),
        (false, saying(SKIFF, 1), reworded),
    ] {
        let stood = Stood::refusing("harbour is out of reach");
        *stood.hands.lock().expect("the answer") = if handed {
            Ok(())
        } else {
            Err("harbour is out of reach".to_owned())
        };
        let acts = answered_as(&stood, &afar_as(first));
        let first = stood.named.lock().expect("the ids").last().cloned();
        let again = afar_as(again);
        let lines = ticked(&acts, &stood, &again, 0);
        assert_eq!(
            (his(&acts, &again), sent(&stood)),
            (
                json!("done"),
                vec![("SKIFF1".to_owned(), 1), ("SKIFF1".to_owned(), 2)]
            ),
            "handed over: {handed}. No word that its session took his done had come as \
             that session said the to-do again asking the same, so the done stands on \
             the saying said now and is sent for it"
        );
        assert_eq!(
            lines.first().map(String::as_str),
            Some(
                "<6>the done given on \"Q:far\" stands though the session SKIFF1 says that \
                 to-do again: no word that the session took the done had come, so the \
                 done is sent to it again for the saying it says now, and the to-do stays \
                 done for the person"
            ),
            "and the journal is told so, once: {lines:?}"
        );
        assert!(
            !lines.iter().any(|line| line.contains("ended before")),
            "handed over: {handed}. It did not end unsent: {lines:?}"
        );
        let borne = acts.answered();
        assert_eq!(
            borne
                .iter()
                .map(|one| (one.raised, one.borne))
                .collect::<Vec<_>>(),
            [(2, true)],
            "it is kept as his done on the saying said now, borne there: {borne:?}"
        );
        acts.receipt(
            "SKIFF1",
            &first.unwrap_or_default(),
            &Receipt::TurnedBack("it no longer waits as it was said".to_owned()),
        );
        assert_eq!(
            (
                ticked(&acts, &stood, &again, 0),
                his(&acts, &again),
                record(&acts, &again).get("turnedBack").cloned()
            ),
            (Vec::new(), json!("done"), None),
            "handed over: {handed}. The first send turned back for the saying before \
             is no word on the done sent since: nothing is told, and it stands"
        );
    }
}

#[test]
fn a_done_borne_on_never_comes_back_for_being_untold_and_its_record_says_it_is_owed() {
    let stood = Stood::refusing("harbour is out of reach");
    let acts = answered_far(&stood);
    let again = afar_as(saying(SKIFF, 2));
    ticked(&acts, &stood, &again, 0);
    assert_eq!(
        record(&acts, &again).get("owed"),
        None,
        "a done borne on this moment is not yet a minute unsent, so nothing says it owed"
    );
    ticked(&acts, &stood, &again, 600);
    assert_eq!(
        (
            his(&acts, &again),
            record(&acts, &again)["owed"]["since"].is_string(),
            stood.counted().0 > 2
        ),
        (json!("done"), true, true),
        "ten minutes unsent, a done borne on to a saying he never pressed is his word \
         still, so its row stays away; its record says it is owed, since when, so a done \
         that reached no session is never read as plain done; and it is sent on"
    );
    let kept = acts.answered();
    let started = Stood::refusing("harbour is out of reach");
    let after = Acts::new(None, None, unwoken());
    after.sending(Arc::clone(&started.sends));
    after.restored(&kept, Vec::new());
    ticked(&after, &started, &again, 0);
    ticked(&after, &started, &again, 600);
    assert_eq!(
        (
            his(&after, &again),
            record(&after, &again)["owed"]["since"].is_string(),
            sent(&started).first().cloned()
        ),
        (json!("done"), true, Some(("SKIFF1".to_owned(), 2))),
        "and the same after the daemon starts again, which keeps that it was borne on: \
         {kept:?}"
    );
}

#[test]
fn a_done_its_session_took_waits_again_once_that_session_says_the_to_do_again() {
    let stood = Stood::refusing("harbour is out of reach");
    *stood.hands.lock().expect("the answer") = Ok(());
    let acts = answered_far(&stood);
    let id = stood.named.lock().expect("the ids").last().cloned();
    acts.receipt("SKIFF1", &id.unwrap_or_default(), &Receipt::Taken);
    stood.turned_after(0);
    let again = afar_as(saying(SKIFF, 2));
    assert_eq!(
        (
            ticked(&acts, &stood, &again, 0),
            his(&acts, &again),
            sent(&stood)
        ),
        (Vec::new(), Value::Null, vec![("SKIFF1".to_owned(), 1)]),
        "its session took his done and says the to-do again after: that is a new ask \
         of his, so its row waits on him and nothing is sent"
    );
    let before = Stood::refusing("harbour is out of reach");
    let from_before = Acts::new(None, None, unwoken());
    from_before.sending(Arc::clone(&before.sends));
    let handed = Answered {
        key: "Q:far".to_owned(),
        of: SKIFF.to_owned(),
        raised: 1,
        said: saying(SKIFF, 1).said,
        at: 1_797_000_000_000,
        owed: false,
        rests: false,
        id: None,
        known: None,
        borne: false,
    };
    from_before.restored(&[handed], Vec::new());
    assert_eq!(
        (
            ticked(&from_before, &before, &again, 0),
            his(&from_before, &again),
            sent(&before)
        ),
        (Vec::new(), Value::Null, Vec::new()),
        "one handed over before a send bore a name is taken as reached, and waits \
         again the same"
    );
}

#[test]
fn a_done_handed_over_waits_again_where_its_to_do_was_raised_at_another_time_since() {
    let raised = |count: u64, at: &str| saying_more(count, &json!({"raisedAt": at}));
    let before = "2026-12-17T19:00:00.000Z";
    for (first, again) in [
        (raised(1, before), raised(2, "2026-12-17T20:00:00.000Z")),
        (saying(SKIFF, 1), saying(SKIFF, 2)),
    ] {
        let stood = Stood::refusing("harbour is out of reach");
        *stood.hands.lock().expect("the answer") = Ok(());
        let acts = answered_as(&stood, &afar_as(first));
        let again = afar_as(again);
        assert_eq!(
            (
                ticked(&acts, &stood, &again, 0),
                his(&acts, &again),
                sent(&stood)
            ),
            (Vec::new(), Value::Null, vec![("SKIFF1".to_owned(), 1)]),
            "his done was handed to its session, which has said nothing of it, and the \
             to-do now says {:?} as when it waits since: it left that session's list \
             and was raised again, or says no time, so that session may have taken the \
             done in between and this is a new ask, which waits on him",
            again["Q:far"].since
        );
    }
}

#[test]
fn a_done_no_session_took_waits_again_where_its_to_do_asks_otherwise() {
    let person = || Some("person".to_owned());
    let first = afar_as(Sayer {
        known: person(),
        ..saying(SKIFF, 1)
    });
    let retitled = Sayer {
        known: person(),
        ..saying_more(2, &json!({"title": "Asks something else"}))
    };
    let checked = Sayer {
        known: Some("check".to_owned()),
        ..saying(SKIFF, 2)
    };
    for otherwise in [retitled, checked] {
        let stood = Stood::refusing("harbour is out of reach");
        let acts = answered_as(&stood, &first);
        let otherwise = afar_as(otherwise);
        let lines = ticked(&acts, &stood, &otherwise, 600);
        let unsent = stood.given.lock().expect("the given").first().cloned();
        assert_eq!(
            (his(&acts, &otherwise), sent(&stood), lines),
            (
                Value::Null,
                vec![("SKIFF1".to_owned(), 1)],
                unsent.iter().map(crate::sends::unsent).collect::<Vec<_>>()
            ),
            "said again asking otherwise, as {otherwise:?} does, it is an ask he never \
             answered: its row waits on him, nothing is sent for it, and the journal is \
             told his done ended unsent"
        );
    }
}

#[test]
fn a_done_no_session_took_is_borne_to_the_session_that_says_its_to_do_next() {
    let stood = Stood::refusing("harbour is out of reach");
    let acts = answered_far(&stood);
    let next = afar_as(saying(OTHER, 5));
    let lines = ticked(&acts, &stood, &next, 0);
    let given = stood.given.lock().expect("the given").last().cloned();
    assert_eq!(
        (
            his(&acts, &next),
            given.map(|done| (done.of, done.address, done.raised))
        ),
        (
            json!("done"),
            Some((OTHER.to_owned(), "OTHER1".to_owned(), 5))
        ),
        "another session says the to-do now, asking the same, and no session took his \
         done: it stands on that session's saying and is sent to it"
    );
    assert_eq!(
        lines.first().map(String::as_str),
        Some(
            "<6>the done given on \"Q:far\" for the session SKIFF1 stands though the \
             session OTHER1 says that to-do now: no word that a session took the done had \
             come, so the done is sent to the session OTHER1 for the saying it says now, \
             and the to-do stays done for the person"
        ),
        "and the journal is told so: {lines:?}"
    );
    let unnamed = Sayer {
        named: false,
        ..saying("/s-lost", 5)
    };
    let stood = Stood::refusing("harbour is out of reach");
    let acts = answered_far(&stood);
    let nobody = afar_as(unnamed);
    ticked(&acts, &stood, &nobody, 0);
    assert_eq!(
        (his(&acts, &nobody), sent(&stood).len()),
        (Value::Null, 1),
        "one said next by a session that gives no address could be told to nobody, and \
         waits on him"
    );
    let stood = Stood::refusing("harbour is out of reach");
    let acts = Acts::new(None, None, unwoken());
    acts.sending(Arc::clone(&stood.sends));
    tell(&acts, &next);
    let shown = saying(OTHER, 5).shown();
    asked(&acts, "notNow", "Q:far", Some((OTHER, &shown)));
    tell(&acts, &afar());
    let shown = saying(SKIFF, 1).shown();
    asked(&acts, "done", "Q:far", Some((SKIFF, &shown)));
    stood.turned_after(0);
    ticked(&acts, &stood, &next, 0);
    assert_eq!(
        (his(&acts, &next), sent(&stood)),
        (json!("not now"), vec![("SKIFF1".to_owned(), 1)]),
        "where a word of his already stands on that session's to-do, it is his word \
         there and no done is borne over it"
    );
}
